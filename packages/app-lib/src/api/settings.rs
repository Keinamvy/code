//! Theseus settings management interface

use crate::ErrorKind;
pub use crate::state::content_store::StoreUsage;
use crate::util::io;
pub use crate::{
    State,
    state::{
        AppearanceSettings, DynamicColorMode, Hooks, MemorySettings,
        SandboxMode, SandboxSettings, Settings, WindowSize,
    },
};
use anyhow::bail;
use image::ImageFormat;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

const ALLOWED_BACKGROUND_EXTENSIONS: [&str; 5] =
    ["png", "jpg", "jpeg", "webp", "gif"];
const MAX_BACKGROUND_IMAGE_BYTES: u64 = 50 * 1024 * 1024;

/// Why sandboxing can't be set up on this system, or [`None`] if it's available.
pub async fn sandbox_unavailable_reason() -> crate::Result<Option<String>> {
    Ok(State::get().await?.sandbox_env.as_ref().err().cloned())
}

pub async fn store_usage() -> crate::Result<StoreUsage> {
    let state = State::get().await?;
    state.content_store.usage(&state).await
}

pub async fn store_cleanup() -> crate::Result<u64> {
    let state = State::get().await?;
    state.content_store.cleanup(&state, true).await
}

pub async fn store_set_cache_limit(bytes: u64) -> crate::Result<()> {
    State::get()
        .await?
        .content_store
        .set_cache_limit(bytes)
        .await
}

pub async fn default_app_directory() -> crate::Result<std::path::PathBuf> {
    Ok(State::get().await?.directories.settings_dir.clone())
}

/// Gets entire settings
#[tracing::instrument]
pub async fn get() -> crate::Result<Settings> {
    let state = State::get().await?;
    let _guard = state.synced_options.lock().await;
    let mut settings = Settings::get(&state.pool).await?;
    if crate::state::game_options_sync_is_enabled(&state.pool).await?
        && let Some(fullscreen) =
            crate::api::instance::shared_fullscreen_value(&state).await?
        && settings.force_fullscreen != fullscreen
    {
        settings.force_fullscreen = fullscreen;
        settings.update(&state.pool).await?;
    }
    Ok(settings)
}

/// Sets entire settings
#[tracing::instrument]
pub async fn set(settings: Settings) -> crate::Result<()> {
    let state = State::get().await?;
    let _guard = state.synced_options.lock().await;
    let current_settings = Settings::get(&state.pool).await?;
    let game_options_sync_enabled =
        crate::state::game_options_sync_is_enabled(&state.pool).await?;
    let current_fullscreen = if game_options_sync_enabled {
        crate::api::instance::shared_fullscreen_value(&state)
            .await?
            .unwrap_or(current_settings.force_fullscreen)
    } else {
        current_settings.force_fullscreen
    };
    let fullscreen_changed = current_fullscreen != settings.force_fullscreen;
    let shared_fullscreen_changed =
        if game_options_sync_enabled && fullscreen_changed {
            crate::api::instance::update_shared_fullscreen_from_app(
                &state,
                settings.force_fullscreen,
            )
            .await?
        } else {
            false
        };
    settings.update(&state.pool).await?;

    if !settings.telemetry {
        if let Some(analytics) = &state.analytics {
            analytics.opt_out();
        }
        crate::state::app_analytics::sync_installation_id(&state.pool, false)
            .await?;
    } else if !current_settings.telemetry
        && let Some(installation_id) =
            crate::state::app_analytics::sync_installation_id(&state.pool, true)
                .await?
        && let Some(analytics) = &state.analytics
    {
        analytics.opt_in(installation_id);
    }

    if shared_fullscreen_changed {
        let result =
            crate::api::instance::sync_all_participating_instances(&state)
                .await;
        if result.failed > 0 {
            tracing::warn!(
                "Fullscreen was saved, but {} synced instance(s) could not be updated",
                result.failed
            );
        }
    }

    Ok(())
}

#[tracing::instrument]
pub async fn cancel_directory_change(
    app_identifier: &str,
) -> crate::Result<()> {
    // This is called to handle state initialization errors due to folder migrations
    // failing, so fetching a DB connection pool from `State::get` is not reliable here
    let pool = crate::state::db::connect(app_identifier).await?;
    let mut settings = Settings::get(&pool).await?;
    crate::state::move_app_directory::cancel_move(&pool).await?;

    if let Some(prev_custom_dir) = settings.prev_custom_dir {
        settings.prev_custom_dir = None;
        settings.custom_dir = Some(prev_custom_dir);
    }

    settings.update(&pool).await?;

    Ok(())
}

async fn validate_background_source(
    source_path: &Path,
) -> crate::Result<String> {
    let ext = source_path
        .extension()
        .and_then(|ext| ext.to_str())
        .map(str::to_ascii_lowercase)
        .filter(|ext| ALLOWED_BACKGROUND_EXTENSIONS.contains(&ext.as_str()))
        .ok_or_else(|| {
            ErrorKind::InputError(
                "background image must have a supported extension (png, jpg, jpeg, webp, or gif)"
                    .to_string(),
            )
        })?;

    let metadata = tokio::fs::metadata(source_path).await.map_err(|err| {
        ErrorKind::InputError(format!(
            "could not access background image {}: {err}",
            source_path.display()
        ))
    })?;

    if !metadata.is_file() {
        bail!(ErrorKind::InputError(format!(
            "background image path is not a regular file: {}",
            source_path.display()
        )));
    }

    if metadata.len() == 0 {
        bail!(ErrorKind::InputError(
            "background image file is empty".to_string(),
        ));
    }

    if metadata.len() > MAX_BACKGROUND_IMAGE_BYTES {
        bail!(ErrorKind::InputError(format!(
            "background image must be at most {} MiB",
            MAX_BACKGROUND_IMAGE_BYTES / (1024 * 1024)
        )));
    }

    let probe_path = source_path.to_path_buf();
    let format = tokio::task::spawn_blocking(
        move || -> crate::Result<Option<ImageFormat>> {
            let file = std::fs::File::open(&probe_path).map_err(|err| {
                ErrorKind::InputError(format!(
                    "could not read background image {}: {err}",
                    probe_path.display()
                ))
            })?;
            let reader = image::ImageReader::new(std::io::BufReader::new(file))
                .with_guessed_format()
                .map_err(|err| {
                    ErrorKind::InputError(format!(
                        "could not read background image {}: {err}",
                        probe_path.display()
                    ))
                })?;
            Ok(reader.format())
        },
    )
    .await
    .map_err(|err| {
        ErrorKind::InputError(format!(
            "failed to inspect background image: {err}"
        ))
    })??;

    if !matches!(
        format,
        Some(
            ImageFormat::Png
                | ImageFormat::Jpeg
                | ImageFormat::WebP
                | ImageFormat::Gif
        )
    ) {
        bail!(ErrorKind::InputError(
            "background image file is not a supported PNG, JPEG, WebP, or GIF image"
                .to_string(),
        ));
    }

    Ok(ext)
}

async fn copy_background_image_to_dir(
    source_path: &Path,
    backgrounds_dir: &Path,
) -> crate::Result<PathBuf> {
    let ext = validate_background_source(source_path).await?;
    io::create_dir_all(backgrounds_dir).await?;

    let dest_path =
        backgrounds_dir.join(format!("bg-{}.{ext}", uuid::Uuid::new_v4()));
    let copy_result = async {
        let src_file = tokio::fs::File::open(source_path).await?;
        let mut limited = src_file.take(MAX_BACKGROUND_IMAGE_BYTES + 1);
        let mut dest_file = tokio::fs::File::create(&dest_path).await?;
        let copied = tokio::io::copy(&mut limited, &mut dest_file).await?;
        if copied > MAX_BACKGROUND_IMAGE_BYTES {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                format!(
                    "background image must be at most {} MiB",
                    MAX_BACKGROUND_IMAGE_BYTES / (1024 * 1024)
                ),
            ));
        }
        dest_file.flush().await?;
        Ok::<(), std::io::Error>(())
    }
    .await;

    if let Err(err) = copy_result {
        let _ = tokio::fs::remove_file(&dest_path).await;
        if err.kind() == std::io::ErrorKind::InvalidInput {
            return Err(ErrorKind::InputError(err.to_string()).into());
        }
        return Err(io::IOError::with_path(err, &dest_path).into());
    }

    match io::canonicalize(&dest_path) {
        Ok(canonical) => Ok(canonical),
        Err(err) => {
            let _ = tokio::fs::remove_file(&dest_path).await;
            Err(err.into())
        }
    }
}

async fn remove_background_files(
    backgrounds_dir: &Path,
    keep_file_name: Option<&OsStr>,
) -> crate::Result<()> {
    if !tokio::fs::try_exists(backgrounds_dir)
        .await
        .map_err(|err| io::IOError::with_path(err, backgrounds_dir))?
    {
        return Ok(());
    }

    let mut entries = io::read_dir(backgrounds_dir).await?;
    while let Some(entry) = entries
        .next_entry()
        .await
        .map_err(|err| io::IOError::with_path(err, backgrounds_dir))?
    {
        if keep_file_name.is_some_and(|keep| entry.file_name() == keep) {
            continue;
        }
        let path = entry.path();
        let file_type = entry
            .file_type()
            .await
            .map_err(|err| io::IOError::with_path(err, &path))?;
        if file_type.is_dir() {
            match tokio::fs::remove_dir_all(&path).await {
                Ok(()) => {}
                Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
                Err(err) => {
                    return Err(io::IOError::with_path(err, &path).into());
                }
            }
        } else {
            match tokio::fs::remove_file(&path).await {
                Ok(()) => {}
                Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
                Err(err) => {
                    return Err(io::IOError::with_path(err, &path).into());
                }
            }
        }
    }

    Ok(())
}

/// Validates and copies a user-selected background image into the app's
/// background cache directory and persists its path in appearance settings.
#[tracing::instrument]
pub async fn set_background_image(
    source_path: std::path::PathBuf,
) -> crate::Result<String> {
    let state = State::get().await?;
    let _guard = state.synced_options.lock().await;
    let backgrounds_dir = state.directories.backgrounds_cache_dir();

    let dest_path =
        copy_background_image_to_dir(&source_path, &backgrounds_dir).await?;
    let dest_str = match dest_path.to_str() {
        Some(path) => path.to_string(),
        None => {
            let _ = tokio::fs::remove_file(&dest_path).await;
            bail!(ErrorKind::UTFError(dest_path));
        }
    };

    let update_result = async {
        let mut settings = Settings::get(&state.pool).await?;
        settings.appearance.background_image_path = Some(dest_str.clone());
        settings.update(&state.pool).await?;
        Ok::<(), crate::Error>(())
    }
    .await;

    if let Err(err) = update_result {
        let _ = tokio::fs::remove_file(&dest_path).await;
        return Err(err);
    }

    if let Err(err) =
        remove_background_files(&backgrounds_dir, dest_path.file_name()).await
    {
        tracing::warn!(
            error = %err,
            "Background image saved, but older cached background files could not be removed"
        );
    }

    Ok(dest_str)
}

/// Removes managed cached background files and clears the saved background
/// image path in appearance settings.
#[tracing::instrument]
pub async fn clear_background_image() -> crate::Result<()> {
    let state = State::get().await?;
    let _guard = state.synced_options.lock().await;
    let backgrounds_dir = state.directories.backgrounds_cache_dir();

    let mut settings = Settings::get(&state.pool).await?;
    settings.appearance.background_image_path = None;
    settings.update(&state.pool).await?;

    if let Err(err) = remove_background_files(&backgrounds_dir, None).await {
        tracing::warn!(
            error = %err,
            "Background image cleared, but cached background files could not be removed"
        );
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{copy_background_image_to_dir, remove_background_files};
    use image::{DynamicImage, ImageFormat};
    use std::io::Cursor;
    use tempfile::tempdir;

    fn encode_test_image(format: ImageFormat) -> Vec<u8> {
        let mut buf = Cursor::new(Vec::new());
        DynamicImage::new_rgba8(1, 1)
            .write_to(&mut buf, format)
            .unwrap();
        buf.into_inner()
    }

    #[tokio::test]
    async fn copy_background_image_validates_extension_and_cleans_older_files()
    {
        let dir = tempdir().unwrap();
        let src_dir = dir.path().join("src");
        let bg_dir = dir.path().join("caches").join("backgrounds");
        tokio::fs::create_dir_all(&src_dir).await.unwrap();

        let first = src_dir.join("wallpaper.PNG");
        tokio::fs::write(&first, encode_test_image(ImageFormat::Png))
            .await
            .unwrap();

        let copied_first =
            copy_background_image_to_dir(&first, &bg_dir).await.unwrap();
        assert!(copied_first.exists());
        assert_eq!(
            copied_first.extension().and_then(|e| e.to_str()),
            Some("png")
        );
        assert!(
            copied_first
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("bg-"))
        );

        let second = src_dir.join("next.JpEg");
        tokio::fs::write(&second, encode_test_image(ImageFormat::Jpeg))
            .await
            .unwrap();
        let copied_second = copy_background_image_to_dir(&second, &bg_dir)
            .await
            .unwrap();
        remove_background_files(&bg_dir, copied_second.file_name())
            .await
            .unwrap();

        assert!(!copied_first.exists());
        assert!(copied_second.exists());
    }

    #[tokio::test]
    async fn copy_background_image_rejects_invalid_inputs() {
        let dir = tempdir().unwrap();
        let bg_dir = dir.path().join("backgrounds");

        let bad_ext = dir.path().join("image.svg");
        tokio::fs::write(&bad_ext, b"<svg/>").await.unwrap();
        assert!(
            copy_background_image_to_dir(&bad_ext, &bg_dir)
                .await
                .is_err()
        );

        let bad_magic = dir.path().join("spoofed.png");
        tokio::fs::write(&bad_magic, b"not really a png")
            .await
            .unwrap();
        assert!(
            copy_background_image_to_dir(&bad_magic, &bg_dir)
                .await
                .is_err()
        );

        let missing = dir.path().join("missing.png");
        assert!(
            copy_background_image_to_dir(&missing, &bg_dir)
                .await
                .is_err()
        );

        let empty = dir.path().join("empty.webp");
        tokio::fs::write(&empty, b"").await.unwrap();
        assert!(copy_background_image_to_dir(&empty, &bg_dir).await.is_err());

        let folder = dir.path().join("folder.png");
        tokio::fs::create_dir_all(&folder).await.unwrap();
        assert!(
            copy_background_image_to_dir(&folder, &bg_dir)
                .await
                .is_err()
        );
    }
}
