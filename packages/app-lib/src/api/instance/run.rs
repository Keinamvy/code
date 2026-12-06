use super::content::get_projects;
use crate::ErrorKind;
use crate::analytics::{self, AppEventType};
use crate::server_address::ServerAddress;
use crate::state::{
    Credentials, InstanceLink, ProcessMetadata, Settings, State,
    game_options_sync_is_enabled, load_game_option_preferences,
};
use crate::util::fetch;
use crate::util::io::IOError;
use anyhow::{Context, bail};
use serde_json::json;
use std::collections::HashMap;
use std::time::Duration;
use tokio::process::Command;
use tracing::{info, warn};

#[derive(Debug, Clone)]
pub enum QuickPlayType {
    None,
    Singleplayer(String),
    Server(ServerAddress),
}

async fn ensure_launch_allowed(
    instance_id: &str,
    state: &State,
) -> crate::Result<()> {
    if crate::state::get_instance(instance_id, &state.pool)
        .await?
        .is_some_and(|metadata| metadata.launch_blocked)
    {
        bail!(ErrorKind::InputError(
            "this instance has been quarantined".to_string(),
        ));
    }

    Ok(())
}

#[tracing::instrument]
pub async fn run(
    instance_id: &str,
    quick_play_type: QuickPlayType,
) -> crate::Result<ProcessMetadata> {
    let state = State::get().await?;
    super::shared::check_shared_instance_availability_before_launch(
        instance_id,
        &state,
    )
    .await?;
    ensure_launch_allowed(instance_id, &state).await?;

    let default_account = Credentials::get_default_credential(&state.pool)
        .await?
        .ok_or(ErrorKind::NotLoggedIn)?;

    run_credentials(instance_id, &default_account, quick_play_type).await
}

#[tracing::instrument(skip(credentials))]
async fn run_credentials(
    instance_id: &str,
    credentials: &Credentials,
    quick_play_type: QuickPlayType,
) -> crate::Result<ProcessMetadata> {
    let state = State::get().await?;
    let settings = Settings::get(&state.pool).await?;
    let context =
        crate::state::instances::commands::get_instance_launch_context(
            instance_id,
            &state.pool,
        )
        .await?
        .context(format!(
            "tried to run a nonexistent instance {instance_id}"
        ))?;
    let instance_sync_preferences =
        crate::state::instances::adapters::sqlite::instance_rows::get_instance_sync_preferences(
            instance_id,
            &state.pool,
        )
        .await?;
    let fullscreen_is_shared = game_options_sync_is_enabled(&state.pool)
        .await?
        && instance_sync_preferences.game_options
        && load_game_option_preferences(&state.pool)
            .await?
            .get("fullscreen")
            .is_some_and(|preference| preference.enabled);
    ensure_launch_allowed(instance_id, &state).await?;

    let pre_launch_hook = context
        .launch_overrides
        .hooks
        .pre_launch
        .as_ref()
        .or(settings.hooks.pre_launch.as_ref())
        .filter(|hook_command| !hook_command.is_empty());

    let java_args = context
        .launch_overrides
        .extra_launch_args
        .clone()
        .unwrap_or(settings.extra_launch_args);

    let wrapper = context
        .launch_overrides
        .hooks
        .wrapper
        .clone()
        .or(settings.hooks.wrapper)
        .filter(|hook_command| !hook_command.is_empty());

    let mut env_args = context
        .launch_overrides
        .custom_env_vars
        .clone()
        .unwrap_or(settings.custom_env_vars);
    #[cfg(target_os = "linux")]
    {
        let wayland_available =
            std::env::var_os("WAYLAND_DISPLAY").is_some_and(|v| !v.is_empty());
        let wayland_app_id =
            if wayland_available && !context.launch_overrides.use_xwayland {
                Some(prepare_wayland_instance_desktop_entry(
                    &context.instance.id,
                    &context.instance.name,
                    context.instance.icon_path.as_deref(),
                    &state.directories.caches_dir(),
                ))
            } else {
                None
            };
        apply_linux_display_backend_env(
            &mut env_args,
            context.launch_overrides.use_xwayland,
            wayland_available,
            wayland_app_id.as_deref(),
            Some(context.instance.name.as_str()),
        );
    }

    let post_exit_hook = context
        .launch_overrides
        .hooks
        .post_exit
        .clone()
        .or(settings.hooks.post_exit)
        .filter(|hook_command| !hook_command.is_empty());

    let sandbox_settings =
        context.launch_overrides.sandbox.apply(settings.sandbox);
    let memory = context.launch_overrides.memory.unwrap_or(settings.memory);
    let resolution = context
        .launch_overrides
        .game_resolution
        .unwrap_or(settings.game_resolution);
    let has_hook_commands = pre_launch_hook.is_some()
        || wrapper.is_some()
        || post_exit_hook.is_some();
    let full_path = if has_hook_commands {
        Some(crate::util::io::canonicalize(
            state
                .directories
                .instances_dir()
                .join(&context.instance.path),
        )?)
    } else {
        None
    };
    let hook_environment = if has_hook_commands {
        let full_path = full_path
            .as_ref()
            .expect("hooked launches always resolve their instance path");
        let java_version =
            crate::launcher::resolve_java_for_launch(&context, &state).await?;

        Some(crate::launcher::hooks::HookEnvironment::from_current_env(
            &env_args,
            crate::launcher::hooks::HookVariables {
                instance_name: context.instance.name.clone(),
                instance_id: context.instance.path.clone(),
                instance_dir: full_path.to_string_lossy().to_string(),
                java_path: java_version.path.clone(),
                java_args: crate::launcher::hooks::build_hook_java_args(
                    &java_args,
                    memory,
                    &java_version,
                ),
            },
        ))
    } else {
        None
    };
    let launch_env_args = hook_environment
        .as_ref()
        .map_or_else(|| env_args.clone(), |env| env.injected_envs());

    if let (Some(hook), Some(hook_environment), Some(full_path)) = (
        pre_launch_hook,
        hook_environment.as_ref(),
        full_path.as_ref(),
    ) {
        let expanded_hook = hook_environment.expand(hook);
        let mut cmd = shlex::split(&expanded_hook)
            .ok_or(ErrorKind::LauncherError(format!(
                "invalid pre-launch command {hook}",
            )))?
            .into_iter();

        if let Some(command) = cmd.next() {
            let result = Command::new(command)
                .args(cmd)
                .envs(launch_env_args.iter().cloned())
                .current_dir(full_path)
                .spawn()
                .map_err(|e| IOError::with_path(e, full_path))?
                .wait()
                .await
                .map_err(IOError::from)?;

            if !result.success() {
                bail!(ErrorKind::LauncherError(format!(
                    "non-zero exit code for pre-launch hook ({})",
                    result.code().unwrap_or(-1)
                )));
            }
        }
    }

    let wrapper = wrapper
        .map(|hook| {
            hook_environment
                .as_ref()
                .map_or(hook.clone(), |env| env.expand(&hook))
        })
        .filter(|hook_command| !hook_command.is_empty());
    let post_exit_hook = post_exit_hook
        .map(|hook| {
            hook_environment
                .as_ref()
                .map_or(hook.clone(), |env| env.expand(&hook))
        })
        .filter(|hook_command| !hook_command.is_empty());

    let mut mc_set_options: Vec<(String, String)> = vec![];
    if let Some(fullscreen) = context.launch_overrides.force_fullscreen {
        mc_set_options.push(("fullscreen".to_string(), fullscreen.to_string()));
    } else if settings.force_fullscreen && !fullscreen_is_shared {
        mc_set_options.push(("fullscreen".to_string(), "true".to_string()));
    }

    if let Some(project_id) = server_play_project_id(&context.link)
        && !project_id.trim().is_empty()
    {
        let server_id = uuid::Uuid::new_v4().to_string();
        let join_result = fetch::INSECURE_REQWEST_CLIENT
			.post("https://sessionserver.mojang.com/session/minecraft/join")
			.json(&json!({
				"accessToken": &credentials.access_token,
				"selectedProfile": credentials.offline_profile.id.simple().to_string(),
				"serverId": &server_id,
			}))
			.timeout(Duration::from_secs(5))
			.send()
			.await;

        match join_result {
            Ok(resp) if resp.status().is_success() => {
                let result = fetch::post_json(
                    concat!(
                        env!("MODRINTH_API_BASE_URL"),
                        "analytics/minecraft-server-play"
                    ),
                    json!({
                        "project_id": project_id,
                        "username": &credentials.offline_profile.name,
                        "server_id": &server_id,
                    }),
                    &state.api_semaphore,
                    &state.pool,
                )
                .await;

                match result {
                    Ok(()) => {
                        info!(
                            "Tracked server play for '{project_id}' in analytics"
                        )
                    }
                    Err(err) => warn!("Failed to report server play: {err:?}"),
                }
            }
            Ok(resp) => warn!(
                "Failed to join Mojang session server: HTTP {}",
                resp.status()
            ),
            Err(err) => warn!("Failed to join Mojang session server: {err:?}"),
        }
    }

    let analytics_source = match quick_play_type {
        QuickPlayType::None => "Instance",
        QuickPlayType::Singleplayer(_) => "QuickPlaySingleplayer",
        QuickPlayType::Server(_) => "QuickPlayServer",
    };

    crate::minecraft_skins::flush_pending_skin_change().await?;
    let process = crate::launcher::launch_minecraft(
        &java_args,
        &launch_env_args,
        &mc_set_options,
        &wrapper,
        &sandbox_settings,
        &memory,
        &resolution,
        credentials,
        post_exit_hook,
        &context,
        quick_play_type,
        &state,
    )
    .await?;

    analytics::add_event(
        analytics_source,
        AppEventType::InstanceStart {
            info: context.applied_content_set.to_analytics_instance_info(),
        },
    );

    Ok(process)
}

fn server_play_project_id(link: &InstanceLink) -> Option<&String> {
    match link {
        InstanceLink::ServerProject { project_id }
        | InstanceLink::ServerProjectModpack {
            server_project_id: project_id,
            ..
        } => Some(project_id),
        InstanceLink::Unmanaged
        | InstanceLink::ModrinthModpack { .. }
        | InstanceLink::ModrinthHosting { .. }
        | InstanceLink::ImportedModpack { .. }
        | InstanceLink::SharedInstance { .. } => None,
    }
}

pub async fn kill(instance_id: &str) -> crate::Result<()> {
    let state = State::get().await?;
    let processes =
        crate::api::process::get_by_instance_id(instance_id).await?;

    for process in processes {
        state.process_manager.kill(process.uuid).await?;
    }

    Ok(())
}

#[tracing::instrument]
pub async fn try_update_playtime_by_instance_id(
    instance_id: &str,
) -> crate::Result<()> {
    let state = State::get().await?;
    let context =
        crate::state::instances::commands::get_instance_launch_context(
            instance_id,
            &state.pool,
        )
        .await?
        .context(format!(
            "tried to update playtime for nonexistent instance {instance_id}"
        ))?;
    let updated_recent_playtime = context.instance.recent_time_played;
    let res = if updated_recent_playtime > 0 {
        let modrinth_pack_version_id = match &context.link {
            InstanceLink::ModrinthModpack { version_id, .. }
            | InstanceLink::ServerProjectModpack {
                content_version_id: version_id,
                ..
            }
            | InstanceLink::ImportedModpack {
                version_id: Some(version_id),
                ..
            } => Some(version_id.clone()),
            InstanceLink::Unmanaged
            | InstanceLink::ServerProject { .. }
            | InstanceLink::ModrinthHosting { .. }
            | InstanceLink::ImportedModpack { .. }
            | InstanceLink::SharedInstance { .. } => None,
        };
        let playtime_update_json = json!({
            "seconds": updated_recent_playtime,
            "loader": context.applied_content_set.loader.as_str(),
            "game_version": &context.applied_content_set.game_version,
            "parent": modrinth_pack_version_id,
        });
        let mut hashmap: HashMap<String, serde_json::Value> = HashMap::new();

        for (_, project) in get_projects(instance_id, None).await? {
            if let Some(metadata) = project.metadata {
                hashmap
                    .insert(metadata.version_id, playtime_update_json.clone());
            }
        }

        fetch::post_json(
            concat!(env!("MODRINTH_API_BASE_URL"), "analytics/playtime"),
            serde_json::to_value(hashmap)?,
            &state.api_semaphore,
            &state.pool,
        )
        .await
    } else {
        Ok(())
    };

    if res.is_ok() {
        crate::state::instances::commands::mark_instance_playtime_submitted(
            &context.instance.id,
            updated_recent_playtime,
            &state.pool,
        )
        .await?;
    }

    res
}

#[cfg(any(target_os = "linux", test))]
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

#[cfg(any(target_os = "linux", test))]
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

#[cfg(any(target_os = "linux", test))]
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

#[cfg(any(target_os = "linux", test))]
fn escape_desktop_entry_value(input: &str) -> String {
    input
        .replace('\\', "\\\\")
        .replace('\n', "\\n")
        .replace('\r', "")
}

#[cfg(any(target_os = "linux", test))]
fn resolve_desktop_icon_value(
    icon_path: Option<&str>,
    app_id: &str,
    caches_dir: &std::path::Path,
) -> String {
    let Some(raw_path) = icon_path.filter(|p| !p.trim().is_empty()) else {
        return "ModrinthApp".to_string();
    };
    let source = std::path::Path::new(raw_path);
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

#[cfg(any(target_os = "linux", test))]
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

#[cfg(target_os = "linux")]
fn prepare_wayland_instance_desktop_entry(
    instance_id: &str,
    instance_name: &str,
    icon_path: Option<&str>,
    caches_dir: &std::path::Path,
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
