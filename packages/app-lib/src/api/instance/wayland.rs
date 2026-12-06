use std::path::Path;
use tracing::warn;

use crate::state::InstanceLaunchContext;

pub(super) fn apply_launch_env(
    env_args: &mut Vec<(String, String)>,
    context: &InstanceLaunchContext,
    caches_dir: &Path,
) {
    let wayland_available =
        std::env::var_os("WAYLAND_DISPLAY").is_some_and(|v| !v.is_empty());
    let wayland_app_id =
        if wayland_available && !context.launch_overrides.use_xwayland {
            Some(prepare_wayland_instance_desktop_entry(
                &context.instance.id,
                &context.instance.name,
                context.instance.icon_path.as_deref(),
                caches_dir,
            ))
        } else {
            None
        };

    apply_linux_display_backend_env(
        env_args,
        context.launch_overrides.use_xwayland,
        wayland_available,
        wayland_app_id.as_deref(),
        Some(context.instance.name.as_str()),
    );
}

fn apply_linux_display_backend_env(
    env_args: &mut Vec<(String, String)>,
    use_xwayland: bool,
    wayland_available: bool,
    wayland_app_id: Option<&str>,
    app_name: Option<&str>,
) {
    if !wayland_available {
        return;
    }

    let backend = if use_xwayland { "x11" } else { "wayland" };
    for key in ["SDL_VIDEO_DRIVER", "SDL_VIDEODRIVER", "GLFW_PLATFORM"] {
        if !env_args.iter().any(|(existing, _)| existing == key) {
            env_args.push((key.to_string(), backend.to_string()));
        }
    }

    if !use_xwayland {
        for (key, value) in [
            ("SDL_VIDEO_WAYLAND_ALLOW_LIBDECOR", "1"),
            ("GDK_BACKEND", "wayland"),
        ] {
            if !env_args.iter().any(|(existing, _)| existing == key) {
                env_args.push((key.to_string(), value.to_string()));
            }
        }
    }

    if let Some(app_id) = wayland_app_id
        && !env_args
            .iter()
            .any(|(existing, _)| existing == "SDL_APP_ID")
    {
        env_args.push(("SDL_APP_ID".to_string(), app_id.to_string()));
    }

    if let Some(name) = app_name.map(str::trim).filter(|n| !n.is_empty())
        && !env_args
            .iter()
            .any(|(existing, _)| existing == "SDL_APP_NAME")
    {
        env_args.push(("SDL_APP_NAME".to_string(), name.to_string()));
    }
}

fn slugify_wayland_segment(input: &str) -> String {
    let mut out = String::new();
    let mut prev_sep = false;

    for c in input.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
            prev_sep = false;
        } else if !prev_sep && !out.is_empty() {
            out.push('_');
            prev_sep = true;
        }
    }

    let trimmed = out.trim_matches('_');
    if trimmed.is_empty() {
        String::new()
    } else if trimmed.as_bytes()[0].is_ascii_digit() {
        format!("mc_{trimmed}")
    } else {
        trimmed.to_string()
    }
}

fn wayland_instance_app_id(instance_name: &str, instance_id: &str) -> String {
    let slug = slugify_wayland_segment(instance_name);
    let segment = if slug.is_empty() {
        slugify_wayland_segment(instance_id)
    } else {
        slug
    };

    if segment.is_empty() {
        "com.modrinth.minecraft".to_string()
    } else {
        format!("com.modrinth.minecraft.{segment}")
    }
}

fn escape_desktop_entry_value(input: &str) -> String {
    input
        .replace('\\', "\\\\")
        .replace('\n', "\\n")
        .replace('\r', "")
}

fn resolve_desktop_icon_value(
    icon_path: Option<&str>,
    app_id: &str,
    caches_dir: &Path,
) -> String {
    let Some(raw_path) = icon_path.filter(|p| !p.trim().is_empty()) else {
        return "ModrinthApp".to_string();
    };
    let source = Path::new(raw_path);
    if !source.is_file() {
        return "ModrinthApp".to_string();
    }

    let ext = source
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase());
    if matches!(ext.as_deref(), Some("png" | "svg")) {
        return source.to_string_lossy().to_string();
    }

    let target_dir = caches_dir.join("icons");
    let target_path = target_dir.join(format!("wayland-{app_id}.png"));
    let convert_result = (|| -> std::io::Result<String> {
        std::fs::create_dir_all(&target_dir)?;
        let decoded = image::ImageReader::open(source)?
            .with_guessed_format()?
            .decode()
            .map_err(std::io::Error::other)?;
        decoded
            .save_with_format(&target_path, image::ImageFormat::Png)
            .map_err(std::io::Error::other)?;
        Ok(target_path.to_string_lossy().to_string())
    })();

    match convert_result {
        Ok(png_path) => png_path,
        Err(err) => {
            warn!(
                icon_path = raw_path,
                error = %err,
                "Failed to convert instance icon to PNG for Wayland desktop entry; falling back to default icon"
            );
            "ModrinthApp".to_string()
        }
    }
}

fn build_wayland_desktop_entry(
    instance_name: &str,
    app_id: &str,
    icon_value: &str,
) -> String {
    format!(
        "[Desktop Entry]\n\
Type=Application\n\
Name={}\n\
Icon={}\n\
NoDisplay=true\n\
StartupWMClass={}\n\
Categories=Game;\n",
        escape_desktop_entry_value(instance_name),
        escape_desktop_entry_value(icon_value),
        escape_desktop_entry_value(app_id),
    )
}

fn prepare_wayland_instance_desktop_entry(
    instance_id: &str,
    instance_name: &str,
    icon_path: Option<&str>,
    caches_dir: &Path,
) -> String {
    let app_id = wayland_instance_app_id(instance_name, instance_id);
    let Some(data_dir) = dirs::data_local_dir() else {
        return app_id;
    };

    let applications_dir = data_dir.join("applications");
    let desktop_path = applications_dir.join(format!("{app_id}.desktop"));
    let icon_value = resolve_desktop_icon_value(icon_path, &app_id, caches_dir);
    let content =
        build_wayland_desktop_entry(instance_name, &app_id, &icon_value);

    if let Err(err) = std::fs::create_dir_all(&applications_dir)
        .and_then(|()| std::fs::write(&desktop_path, content))
    {
        warn!(
            path = %desktop_path.display(),
            error = %err,
            "Failed to write Wayland desktop entry for instance icon"
        );
    }

    app_id
}

#[cfg(test)]
mod tests {
    use super::{
        apply_linux_display_backend_env, build_wayland_desktop_entry,
        resolve_desktop_icon_value, wayland_instance_app_id,
    };

    #[test]
    fn defaults_to_native_wayland_when_wayland_session_is_active() {
        let mut env_args = Vec::new();
        apply_linux_display_backend_env(
            &mut env_args,
            false,
            true,
            Some("com.modrinth.minecraft.fabulously_optimized"),
            Some("Fabulously Optimized"),
        );

        assert_eq!(
            env_args,
            vec![
                ("SDL_VIDEO_DRIVER".to_string(), "wayland".to_string()),
                ("SDL_VIDEODRIVER".to_string(), "wayland".to_string()),
                ("GLFW_PLATFORM".to_string(), "wayland".to_string()),
                (
                    "SDL_VIDEO_WAYLAND_ALLOW_LIBDECOR".to_string(),
                    "1".to_string(),
                ),
                ("GDK_BACKEND".to_string(), "wayland".to_string()),
                (
                    "SDL_APP_ID".to_string(),
                    "com.modrinth.minecraft.fabulously_optimized".to_string(),
                ),
                (
                    "SDL_APP_NAME".to_string(),
                    "Fabulously Optimized".to_string(),
                ),
            ]
        );
    }

    #[test]
    fn uses_x11_when_xwayland_fallback_is_enabled() {
        let mut env_args = Vec::new();
        apply_linux_display_backend_env(
            &mut env_args,
            true,
            true,
            None,
            Some("Legacy Pack"),
        );

        assert_eq!(
            env_args,
            vec![
                ("SDL_VIDEO_DRIVER".to_string(), "x11".to_string()),
                ("SDL_VIDEODRIVER".to_string(), "x11".to_string()),
                ("GLFW_PLATFORM".to_string(), "x11".to_string()),
                ("SDL_APP_NAME".to_string(), "Legacy Pack".to_string()),
            ]
        );
    }

    #[test]
    fn skips_injection_outside_wayland_sessions() {
        let mut env_args = vec![("FOO".to_string(), "bar".to_string())];
        apply_linux_display_backend_env(
            &mut env_args,
            false,
            false,
            Some("com.modrinth.minecraft.pack_1"),
            Some("Pack 1"),
        );

        assert_eq!(env_args, vec![("FOO".to_string(), "bar".to_string())]);
    }

    #[test]
    fn preserves_user_defined_display_env_vars() {
        let mut env_args = vec![
            ("SDL_VIDEO_DRIVER".to_string(), "x11".to_string()),
            ("SDL_APP_ID".to_string(), "custom.app.id".to_string()),
            ("SDL_APP_NAME".to_string(), "Custom Name".to_string()),
        ];
        apply_linux_display_backend_env(
            &mut env_args,
            false,
            true,
            Some("com.modrinth.minecraft.pack_1"),
            Some("Pack 1"),
        );

        assert_eq!(
            env_args,
            vec![
                ("SDL_VIDEO_DRIVER".to_string(), "x11".to_string()),
                ("SDL_APP_ID".to_string(), "custom.app.id".to_string()),
                ("SDL_APP_NAME".to_string(), "Custom Name".to_string()),
                ("SDL_VIDEODRIVER".to_string(), "wayland".to_string()),
                ("GLFW_PLATFORM".to_string(), "wayland".to_string()),
                (
                    "SDL_VIDEO_WAYLAND_ALLOW_LIBDECOR".to_string(),
                    "1".to_string(),
                ),
                ("GDK_BACKEND".to_string(), "wayland".to_string()),
            ]
        );
    }

    #[test]
    fn sanitizes_wayland_app_id_and_formats_desktop_entry() {
        let app_id = wayland_instance_app_id("My Pack / 26.3!", "uuid-123");
        assert_eq!(app_id, "com.modrinth.minecraft.my_pack_26_3");
        assert_eq!(
            wayland_instance_app_id("26.3 Vanilla", "uuid-123"),
            "com.modrinth.minecraft.mc_26_3_vanilla"
        );

        let entry = build_wayland_desktop_entry(
            "My Pack\n26.3",
            &app_id,
            "/tmp/pack.png",
        );
        assert!(entry.contains("Name=My Pack\\n26.3\n"));
        assert!(entry.contains("Icon=/tmp/pack.png\n"));
        assert!(entry.contains("NoDisplay=true\n"));
        assert!(entry.contains(&format!("StartupWMClass={app_id}\n")));
    }

    #[test]
    fn converts_non_png_pack_icon_to_png_for_desktop_entry() {
        let temp_dir = tempfile::tempdir().expect("tempdir");
        let jpg_path = temp_dir.path().join("pack.jpg");
        let img = image::RgbImage::from_pixel(2, 2, image::Rgb([30, 200, 90]));
        img.save_with_format(&jpg_path, image::ImageFormat::Jpeg)
            .expect("save jpeg");

        let resolved = resolve_desktop_icon_value(
            Some(jpg_path.to_str().unwrap()),
            "com.modrinth.minecraft.test",
            temp_dir.path(),
        );
        assert!(resolved.ends_with("wayland-com.modrinth.minecraft.test.png"));
        assert!(std::path::Path::new(&resolved).is_file());

        let fallback = resolve_desktop_icon_value(
            None,
            "com.modrinth.minecraft.test",
            temp_dir.path(),
        );
        assert_eq!(fallback, "ModrinthApp");
    }
}
