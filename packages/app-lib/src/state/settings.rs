//! Theseus settings file

use anyhow::bail;
use serde::{Deserialize, Serialize};
use sqlx::{Pool, Row, Sqlite};
use std::collections::HashMap;

// Types
/// Global Theseus settings
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Settings {
    pub max_concurrent_downloads: usize,
    pub max_concurrent_writes: usize,

    pub theme: Theme,
    pub locale: String,
    pub default_page: DefaultPage,
    pub collapsed_navigation: bool,
    pub hide_nametag_skins_page: bool,
    pub advanced_rendering: bool,
    pub native_decorations: bool,
    pub toggle_sidebar: bool,
    pub sync_theme_across_devices: bool,
    pub sync_behavior_across_devices: bool,
    #[serde(default = "default_true")]
    pub sync_features_across_devices: bool,
    #[serde(default = "default_true")]
    pub show_files_tab_in_instances: bool,
    #[serde(default = "default_true")]
    pub show_worlds_tab_in_instances: bool,
    #[serde(default)]
    pub show_screenshots_tab_in_instances: bool,
    #[serde(default = "default_true")]
    pub show_skin_selector_in_sidebar: bool,

    #[serde(default = "default_true")]
    pub show_jump_in: bool,
    #[serde(default)]
    pub always_show_copy_details: bool,
    #[serde(default)]
    pub hide_installed_modpacks: bool,
    #[serde(default = "default_true")]
    pub advanced_filters_collapsed: bool,
    #[serde(default)]
    pub dismissed_photosensitivity_filter_warning: bool,
    #[serde(default)]
    pub friends_active_collapsed: bool,
    #[serde(default)]
    pub friends_online_collapsed: bool,
    #[serde(default = "default_true")]
    pub friends_offline_collapsed: bool,
    #[serde(default = "default_true")]
    pub friends_pending_collapsed: bool,

    pub telemetry: bool,
    pub discord_rpc: bool,
    pub personalized_ads: bool,

    pub extra_launch_args: Vec<String>,
    pub custom_env_vars: Vec<(String, String)>,
    pub memory: MemorySettings,
    pub force_fullscreen: bool,
    pub game_resolution: WindowSize,
    pub hide_on_process_start: bool,
    #[serde(default)]
    pub refocus_on_game_close: bool,
    #[serde(default)]
    pub compact_instance_cards: bool,
    #[serde(default = "default_true")]
    pub show_play_time: bool,
    #[serde(default = "default_true")]
    pub warn_on_unknown_modpacks: bool,
    #[serde(default)]
    pub skip_non_essential_warnings: bool,
    pub hooks: Hooks,
    #[serde(default)]
    pub sandbox: SandboxSettings,
    #[serde(default)]
    pub appearance: AppearanceSettings,

    pub custom_dir: Option<String>,
    pub prev_custom_dir: Option<String>,
    pub migrated: bool,

    pub developer_mode: bool,
    pub feature_flags: HashMap<FeatureFlag, bool>,

    pub skipped_update: Option<String>,
    pub pending_update_toast_for_version: Option<String>,
    pub auto_download_updates: Option<bool>,

    pub version: usize,
}

fn default_true() -> bool {
    true
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, Eq, Hash, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum FeatureFlag {
    PagePath,
    ProjectBackground,
    ServerRamAsBytesAlwaysOn,
    AlwaysShowAppControls,
    ShowSyncInstancesUpdateModal,
    PrideFundraiser,
    ServersInApp,
    ServerProjectQa,
    I18nDebug,
    LocalhostSignIn,
}

impl Settings {
    const CURRENT_VERSION: usize = 3;

    pub async fn get(
        exec: impl sqlx::Executor<'_, Database = sqlx::Sqlite>,
    ) -> crate::Result<Self> {
        let res = sqlx::query(
            "
            SELECT
                max_concurrent_writes, max_concurrent_downloads,
                theme, locale, default_page, collapsed_navigation, hide_nametag_skins_page, advanced_rendering, native_decorations,
                discord_rpc, developer_mode, telemetry, personalized_ads,
                json(extra_launch_args) AS extra_launch_args, json(custom_env_vars) AS custom_env_vars,
                mc_memory_max, mc_force_fullscreen, mc_game_resolution_x, mc_game_resolution_y, hide_on_process_start,
                hook_pre_launch, hook_wrapper, hook_post_exit, json(sandbox) AS sandbox, json(appearance) AS appearance,
                custom_dir, prev_custom_dir, migrated, json(feature_flags) AS feature_flags, toggle_sidebar,
                skipped_update, pending_update_toast_for_version, auto_download_updates,
                sync_theme_across_devices, sync_behavior_across_devices, sync_features_across_devices,
                show_files_tab_in_instances, show_worlds_tab_in_instances,
                show_screenshots_tab_in_instances, show_skin_selector_in_sidebar,
                refocus_on_game_close, compact_instance_cards, show_play_time, warn_on_unknown_modpacks, skip_non_essential_warnings,
                show_jump_in,
                always_show_copy_details,
                hide_installed_modpacks,
                advanced_filters_collapsed,
                dismissed_photosensitivity_filter_warning,
                friends_active_collapsed,
                friends_online_collapsed,
                friends_offline_collapsed,
                friends_pending_collapsed,
                version
            FROM settings
            ",
        )
        .fetch_one(exec)
        .await?;

        let mut appearance: AppearanceSettings = res
            .try_get::<Option<String>, _>("appearance")?
            .as_ref()
            .and_then(|x| serde_json::from_str(x).ok())
            .unwrap_or_default();
        appearance.sanitize();

        Ok(Self {
            max_concurrent_downloads: res
                .try_get::<i64, _>("max_concurrent_downloads")?
                as usize,
            max_concurrent_writes: res
                .try_get::<i64, _>("max_concurrent_writes")?
                as usize,
            theme: Theme::from_string(&res.try_get::<String, _>("theme")?),
            locale: res.try_get::<String, _>("locale")?,
            default_page: DefaultPage::from_string(
                &res.try_get::<String, _>("default_page")?,
            ),
            collapsed_navigation: res
                .try_get::<i64, _>("collapsed_navigation")?
                == 1,
            hide_nametag_skins_page: res
                .try_get::<i64, _>("hide_nametag_skins_page")?
                == 1,
            advanced_rendering: res.try_get::<i64, _>("advanced_rendering")?
                == 1,
            native_decorations: res.try_get::<i64, _>("native_decorations")?
                == 1,
            toggle_sidebar: res.try_get::<i64, _>("toggle_sidebar")? == 1,
            show_jump_in: res.try_get::<i64, _>("show_jump_in")? == 1,
            always_show_copy_details: res
                .try_get::<i64, _>("always_show_copy_details")?
                == 1,
            hide_installed_modpacks: res
                .try_get::<i64, _>("hide_installed_modpacks")?
                == 1,
            advanced_filters_collapsed: res
                .try_get::<i64, _>("advanced_filters_collapsed")?
                == 1,
            dismissed_photosensitivity_filter_warning: res.try_get::<i64, _>(
                "dismissed_photosensitivity_filter_warning",
            )? == 1,
            friends_active_collapsed: res
                .try_get::<i64, _>("friends_active_collapsed")?
                == 1,
            friends_online_collapsed: res
                .try_get::<i64, _>("friends_online_collapsed")?
                == 1,
            friends_offline_collapsed: res
                .try_get::<i64, _>("friends_offline_collapsed")?
                == 1,
            friends_pending_collapsed: res
                .try_get::<i64, _>("friends_pending_collapsed")?
                == 1,
            telemetry: res.try_get::<i64, _>("telemetry")? == 1,
            discord_rpc: res.try_get::<i64, _>("discord_rpc")? == 1,
            developer_mode: res.try_get::<i64, _>("developer_mode")? == 1,
            personalized_ads: res.try_get::<i64, _>("personalized_ads")? == 1,
            extra_launch_args: res
                .try_get::<Option<String>, _>("extra_launch_args")?
                .as_ref()
                .and_then(|x| serde_json::from_str(x).ok())
                .unwrap_or_default(),
            custom_env_vars: res
                .try_get::<Option<String>, _>("custom_env_vars")?
                .as_ref()
                .and_then(|x| serde_json::from_str(x).ok())
                .unwrap_or_default(),
            memory: MemorySettings {
                maximum: res.try_get::<i64, _>("mc_memory_max")? as u32,
            },
            force_fullscreen: res.try_get::<i64, _>("mc_force_fullscreen")?
                == 1,
            game_resolution: WindowSize(
                res.try_get::<i64, _>("mc_game_resolution_x")? as u16,
                res.try_get::<i64, _>("mc_game_resolution_y")? as u16,
            ),
            hide_on_process_start: res
                .try_get::<i64, _>("hide_on_process_start")?
                == 1,
            refocus_on_game_close: res
                .try_get::<i64, _>("refocus_on_game_close")?
                == 1,
            compact_instance_cards: res
                .try_get::<i64, _>("compact_instance_cards")?
                == 1,
            show_play_time: res.try_get::<i64, _>("show_play_time")? == 1,
            warn_on_unknown_modpacks: res
                .try_get::<i64, _>("warn_on_unknown_modpacks")?
                == 1,
            skip_non_essential_warnings: res
                .try_get::<i64, _>("skip_non_essential_warnings")?
                == 1,
            hooks: Hooks {
                pre_launch: res
                    .try_get::<Option<String>, _>("hook_pre_launch")?,
                wrapper: res.try_get::<Option<String>, _>("hook_wrapper")?,
                post_exit: res
                    .try_get::<Option<String>, _>("hook_post_exit")?,
            },
            sandbox: res
                .try_get::<Option<String>, _>("sandbox")?
                .as_ref()
                .and_then(|x| serde_json::from_str(x).ok())
                .unwrap_or_default(),
            appearance,
            custom_dir: res.try_get::<Option<String>, _>("custom_dir")?,
            prev_custom_dir: res
                .try_get::<Option<String>, _>("prev_custom_dir")?,
            migrated: res.try_get::<i64, _>("migrated")? == 1,
            feature_flags: res
                .try_get::<Option<String>, _>("feature_flags")?
                .as_ref()
                .and_then(|x| serde_json::from_str(x).ok())
                .unwrap_or_default(),
            skipped_update: res
                .try_get::<Option<String>, _>("skipped_update")?,
            pending_update_toast_for_version: res
                .try_get::<Option<String>, _>(
                    "pending_update_toast_for_version",
                )?,
            auto_download_updates: res
                .try_get::<Option<i64>, _>("auto_download_updates")?
                .map(|x| x == 1),
            sync_theme_across_devices: res
                .try_get::<i64, _>("sync_theme_across_devices")?
                == 1,
            sync_behavior_across_devices: res
                .try_get::<i64, _>("sync_behavior_across_devices")?
                == 1,
            sync_features_across_devices: res
                .try_get::<i64, _>("sync_features_across_devices")?
                == 1,
            show_files_tab_in_instances: res
                .try_get::<i64, _>("show_files_tab_in_instances")?
                == 1,
            show_worlds_tab_in_instances: res
                .try_get::<i64, _>("show_worlds_tab_in_instances")?
                == 1,
            show_screenshots_tab_in_instances: res
                .try_get::<i64, _>("show_screenshots_tab_in_instances")?
                == 1,
            show_skin_selector_in_sidebar: res
                .try_get::<i64, _>("show_skin_selector_in_sidebar")?
                == 1,
            version: res.try_get::<i64, _>("version")? as usize,
        })
    }

    pub async fn update(
        &self,
        exec: impl sqlx::Executor<'_, Database = sqlx::Sqlite>,
    ) -> crate::Result<()> {
        let max_concurrent_writes = self.max_concurrent_writes as i64;
        let max_concurrent_downloads = self.max_concurrent_downloads as i64;
        let theme = self.theme.as_str();
        let default_page = self.default_page.as_str();
        let extra_launch_args = serde_json::to_string(&self.extra_launch_args)?;
        let custom_env_vars = serde_json::to_string(&self.custom_env_vars)?;
        let feature_flags = serde_json::to_string(&self.feature_flags)?;
        let sandbox = serde_json::to_string(&self.sandbox)?;
        let mut sanitized_appearance = self.appearance.clone();
        sanitized_appearance.sanitize();
        let appearance = serde_json::to_string(&sanitized_appearance)?;
        let version = self.version as i64;

        sqlx::query(
            "
            UPDATE settings
            SET
                max_concurrent_writes = $1,
                max_concurrent_downloads = $2,

                theme = $3,
                locale = $4,
                default_page = $5,
                collapsed_navigation = $6,
                advanced_rendering = $7,
                native_decorations = $8,

                discord_rpc = $9,
                developer_mode = $10,
                telemetry = $11,
                personalized_ads = $12,

                extra_launch_args = jsonb($13),
                custom_env_vars = jsonb($14),
                mc_memory_max = $15,
                mc_force_fullscreen = $16,
                mc_game_resolution_x = $17,
                mc_game_resolution_y = $18,
                hide_on_process_start = $19,

                hook_pre_launch = $20,
                hook_wrapper = $21,
                hook_post_exit = $22,

                custom_dir = $23,
                prev_custom_dir = $24,
                migrated = $25,

                toggle_sidebar = $26,
                feature_flags = $27,
                hide_nametag_skins_page = $28,

                skipped_update = $29,
                pending_update_toast_for_version = $30,
                auto_download_updates = $31,

                sync_theme_across_devices = $32,
                sync_behavior_across_devices = $33,
                sync_features_across_devices = $34,
                show_files_tab_in_instances = $35,
                show_worlds_tab_in_instances = $36,
                show_screenshots_tab_in_instances = $37,
                show_skin_selector_in_sidebar = $38,

                version = $39,
                refocus_on_game_close = $40,
                compact_instance_cards = $41,
                show_play_time = $42,
                warn_on_unknown_modpacks = $43,
                skip_non_essential_warnings = $44,
                show_jump_in = $45,
                always_show_copy_details = $46,
                hide_installed_modpacks = $47,
                advanced_filters_collapsed = $48,
                dismissed_photosensitivity_filter_warning = $49,
                friends_active_collapsed = $50,
                friends_online_collapsed = $51,
                friends_offline_collapsed = $52,
                friends_pending_collapsed = $53,
                sandbox = jsonb($54),
                appearance = jsonb($55)
            ",
        )
        .bind(max_concurrent_writes)
        .bind(max_concurrent_downloads)
        .bind(theme)
        .bind(&self.locale)
        .bind(default_page)
        .bind(self.collapsed_navigation)
        .bind(self.advanced_rendering)
        .bind(self.native_decorations)
        .bind(self.discord_rpc)
        .bind(self.developer_mode)
        .bind(self.telemetry)
        .bind(self.personalized_ads)
        .bind(extra_launch_args)
        .bind(custom_env_vars)
        .bind(self.memory.maximum as i64)
        .bind(self.force_fullscreen)
        .bind(self.game_resolution.0 as i64)
        .bind(self.game_resolution.1 as i64)
        .bind(self.hide_on_process_start)
        .bind(&self.hooks.pre_launch)
        .bind(&self.hooks.wrapper)
        .bind(&self.hooks.post_exit)
        .bind(&self.custom_dir)
        .bind(&self.prev_custom_dir)
        .bind(self.migrated)
        .bind(self.toggle_sidebar)
        .bind(feature_flags)
        .bind(self.hide_nametag_skins_page)
        .bind(&self.skipped_update)
        .bind(&self.pending_update_toast_for_version)
        .bind(self.auto_download_updates)
        .bind(self.sync_theme_across_devices)
        .bind(self.sync_behavior_across_devices)
        .bind(self.sync_features_across_devices)
        .bind(self.show_files_tab_in_instances)
        .bind(self.show_worlds_tab_in_instances)
        .bind(self.show_screenshots_tab_in_instances)
        .bind(self.show_skin_selector_in_sidebar)
        .bind(version)
        .bind(self.refocus_on_game_close)
        .bind(self.compact_instance_cards)
        .bind(self.show_play_time)
        .bind(self.warn_on_unknown_modpacks)
        .bind(self.skip_non_essential_warnings)
        .bind(self.show_jump_in)
        .bind(self.always_show_copy_details)
        .bind(self.hide_installed_modpacks)
        .bind(self.advanced_filters_collapsed)
        .bind(self.dismissed_photosensitivity_filter_warning)
        .bind(self.friends_active_collapsed)
        .bind(self.friends_online_collapsed)
        .bind(self.friends_offline_collapsed)
        .bind(self.friends_pending_collapsed)
        .bind(sandbox)
        .bind(appearance)
        .execute(exec)
        .await?;

        Ok(())
    }

    pub async fn migrate(exec: &Pool<Sqlite>) -> crate::Result<()> {
        let mut settings = Self::get(exec).await?;

        if settings.version < Settings::CURRENT_VERSION {
            tracing::info!(
                "Migrating settings version {} to {:?}",
                settings.version,
                Settings::CURRENT_VERSION
            );
        }
        while settings.version < Settings::CURRENT_VERSION {
            if let Err(err) = settings.perform_migration() {
                tracing::error!(
                    "Failed to migrate settings from version {}: {}",
                    settings.version,
                    err
                );
                return Err(err);
            }
        }

        settings.update(exec).await?;

        Ok(())
    }

    pub fn perform_migration(&mut self) -> crate::Result<()> {
        match self.version {
            1 => {
                let quoter = shlex::Quoter::new().allow_nul(true);

                // Previously split by spaces
                if let Some(pre_launch) = self.hooks.pre_launch.as_ref() {
                    self.hooks.pre_launch =
                        Some(quoter.join(pre_launch.split(' ')).unwrap())
                }

                // Previously treated as complete path to command
                if let Some(wrapper) = self.hooks.wrapper.as_ref() {
                    self.hooks.wrapper =
                        Some(quoter.quote(wrapper).unwrap().to_string())
                }

                // Previously split by spaces
                if let Some(post_exit) = self.hooks.post_exit.as_ref() {
                    self.hooks.post_exit =
                        Some(quoter.join(post_exit.split(' ')).unwrap())
                }

                self.version = 2;
            }
            2 => {
                // Update old default memory setting from 2GB to 4GB (depending on system memory)
                const LEGACY_DEFAULT_MEMORY_MB: u32 = 2048;
                if self.memory.maximum == LEGACY_DEFAULT_MEMORY_MB {
                    self.memory.maximum =
                        crate::api::jre::default_memory_max_mb();
                }

                self.version = 3;
            }
            version => bail!("invalid settings version {version}"),
        }

        Ok(())
    }
}

/// Theseus theme
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    Dark,
    Light,
    Oled,
    Retro,
    System,
}

impl Theme {
    pub fn as_str(&self) -> &'static str {
        match self {
            Theme::Dark => "dark",
            Theme::Light => "light",
            Theme::Oled => "oled",
            Theme::Retro => "retro",
            Theme::System => "system",
        }
    }

    pub fn from_string(string: &str) -> Theme {
        match string {
            "dark" => Theme::Dark,
            "light" => Theme::Light,
            "oled" => Theme::Oled,
            "retro" => Theme::Retro,
            "system" => Theme::System,
            _ => Theme::Dark,
        }
    }
}

/// Minecraft memory settings
#[derive(Serialize, Deserialize, Debug, Clone, Copy)]
pub struct MemorySettings {
    pub maximum: u32,
}

/// Game window size
#[derive(Serialize, Deserialize, Debug, Clone, Copy)]
pub struct WindowSize(pub u16, pub u16);

/// Game initialization hooks
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde_with::serde_as]
pub struct Hooks {
    #[serde_as(as = "serde_with::NoneAsEmptyString")]
    pub pre_launch: Option<String>,
    #[serde_as(as = "serde_with::NoneAsEmptyString")]
    pub wrapper: Option<String>,
    #[serde_as(as = "serde_with::NoneAsEmptyString")]
    pub post_exit: Option<String>,
}

/// When to run instances inside the sandbox
#[derive(
    Serialize, Deserialize, Debug, Clone, Copy, Default, PartialEq, Eq,
)]
#[serde(rename_all = "snake_case")]
pub enum SandboxMode {
    #[default]
    Never,
    Unrecognized,
    Always,
}

/// Sandbox mode and the extra access granted to sandboxed instances
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(default)]
pub struct SandboxSettings {
    pub mode: SandboxMode,
    pub allow_network: bool,
    pub allow_downloads: bool,
    pub allow_documents: bool,
    pub extra_paths: Vec<String>,
}

/// Per-instance sandbox overrides; [`None`] fields use the app defaults
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(default)]
pub struct SandboxOverrides {
    pub mode: Option<SandboxMode>,
    pub allow_network: Option<bool>,
    pub allow_downloads: Option<bool>,
    pub allow_documents: Option<bool>,
    pub extra_paths: Option<Vec<String>>,
}

impl SandboxOverrides {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    pub fn apply(&self, defaults: SandboxSettings) -> SandboxSettings {
        SandboxSettings {
            mode: self.mode.unwrap_or(defaults.mode),
            allow_network: self.allow_network.unwrap_or(defaults.allow_network),
            allow_downloads: self
                .allow_downloads
                .unwrap_or(defaults.allow_downloads),
            allow_documents: self
                .allow_documents
                .unwrap_or(defaults.allow_documents),
            extra_paths: self
                .extra_paths
                .clone()
                .unwrap_or(defaults.extra_paths),
        }
    }
}

impl Default for SandboxSettings {
    fn default() -> Self {
        Self {
            mode: SandboxMode::default(),
            allow_network: true,
            allow_downloads: true,
            allow_documents: false,
            extra_paths: Vec::new(),
        }
    }
}

/// How the app derives its dynamic Material You accent palette
#[derive(
    Serialize, Deserialize, Debug, Clone, Copy, Default, PartialEq, Eq,
)]
#[serde(rename_all = "snake_case")]
pub enum DynamicColorMode {
    #[default]
    Auto,
    Custom,
    Brand,
}

/// Appearance settings for custom backgrounds, frosted glass, and dynamic color
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(default)]
pub struct AppearanceSettings {
    pub background_image_path: Option<String>,
    pub background_blur: f32,
    pub glass_opacity: f32,
    pub background_dim: f32,
    pub dynamic_color_mode: DynamicColorMode,
    pub custom_accent_color: Option<String>,
}

impl AppearanceSettings {
    /// Clamps background/glass numeric settings and replaces non-finite values with defaults.
    pub fn sanitize(&mut self) {
        let defaults = Self::default();
        self.background_blur = if self.background_blur.is_finite() {
            self.background_blur.clamp(0.0, 40.0)
        } else {
            defaults.background_blur
        };
        self.glass_opacity = if self.glass_opacity.is_finite() {
            self.glass_opacity.clamp(0.40, 0.95)
        } else {
            defaults.glass_opacity
        };
        self.background_dim = if self.background_dim.is_finite() {
            self.background_dim.clamp(0.0, 0.80)
        } else {
            defaults.background_dim
        };
    }
}

impl Default for AppearanceSettings {
    fn default() -> Self {
        Self {
            background_image_path: None,
            background_blur: 20.0,
            glass_opacity: 0.72,
            background_dim: 0.45,
            dynamic_color_mode: DynamicColorMode::Auto,
            custom_accent_color: None,
        }
    }
}

/// Opening window to start with
#[derive(Serialize, Deserialize, Debug, Clone, Copy)]
pub enum DefaultPage {
    Home,
    Library,
}

impl DefaultPage {
    pub fn as_str(&self) -> &'static str {
        match self {
            DefaultPage::Home => "home",
            DefaultPage::Library => "library",
        }
    }

    pub fn from_string(string: &str) -> Self {
        match string {
            "home" => Self::Home,
            "library" => Self::Library,
            _ => Self::Home,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{AppearanceSettings, DynamicColorMode, Settings};
    use sqlx::sqlite::SqlitePoolOptions;

    #[test]
    fn appearance_settings_defaults_match_spec() {
        let appearance = AppearanceSettings::default();
        assert_eq!(appearance.background_image_path, None);
        assert!((appearance.background_blur - 20.0).abs() < f32::EPSILON);
        assert!((appearance.glass_opacity - 0.72).abs() < f32::EPSILON);
        assert!((appearance.background_dim - 0.45).abs() < f32::EPSILON);
        assert_eq!(appearance.dynamic_color_mode, DynamicColorMode::Auto);
        assert_eq!(appearance.custom_accent_color, None);
    }

    #[test]
    fn appearance_settings_deserialize_with_defaults() {
        let from_empty: AppearanceSettings =
            serde_json::from_str("{}").unwrap();
        assert_eq!(from_empty, AppearanceSettings::default());

        let partial: AppearanceSettings = serde_json::from_str(
            r##"{"dynamic_color_mode":"custom","custom_accent_color":"#1bd96a"}"##,
        )
        .unwrap();
        assert_eq!(partial.dynamic_color_mode, DynamicColorMode::Custom);
        assert_eq!(partial.custom_accent_color.as_deref(), Some("#1bd96a"));
        assert!((partial.background_blur - 20.0).abs() < f32::EPSILON);
        assert!((partial.glass_opacity - 0.72).abs() < f32::EPSILON);
        assert!((partial.background_dim - 0.45).abs() < f32::EPSILON);
    }

    #[tokio::test]
    async fn settings_get_and_update_persist_appearance() {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .unwrap();
        sqlx::migrate!().run(&pool).await.unwrap();

        let mut settings = Settings::get(&pool).await.unwrap();
        assert_eq!(settings.appearance, AppearanceSettings::default());

        settings.appearance = AppearanceSettings {
            background_image_path: Some("/tmp/bg.png".to_string()),
            background_blur: 32.0,
            glass_opacity: 0.65,
            background_dim: 0.5,
            dynamic_color_mode: DynamicColorMode::Brand,
            custom_accent_color: Some("#ff8800".to_string()),
        };
        settings.update(&pool).await.unwrap();

        let reloaded = Settings::get(&pool).await.unwrap();
        assert_eq!(reloaded.appearance, settings.appearance);
    }

    #[tokio::test]
    async fn appearance_settings_sanitize_clamps_and_recovers_non_finite() {
        let mut dirty = AppearanceSettings {
            background_image_path: Some("/tmp/bg.png".to_string()),
            background_blur: 999.0,
            glass_opacity: 0.1,
            background_dim: -2.0,
            dynamic_color_mode: DynamicColorMode::Custom,
            custom_accent_color: Some("#112233".to_string()),
        };
        dirty.sanitize();
        assert!((dirty.background_blur - 40.0).abs() < f32::EPSILON);
        assert!((dirty.glass_opacity - 0.40).abs() < f32::EPSILON);
        assert!((dirty.background_dim - 0.0).abs() < f32::EPSILON);

        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .unwrap();
        sqlx::migrate!().run(&pool).await.unwrap();

        let mut settings = Settings::get(&pool).await.unwrap();
        settings.appearance = AppearanceSettings {
            background_image_path: None,
            background_blur: f32::NAN,
            glass_opacity: f32::INFINITY,
            background_dim: f32::NEG_INFINITY,
            dynamic_color_mode: DynamicColorMode::Auto,
            custom_accent_color: None,
        };
        settings.update(&pool).await.unwrap();

        let reloaded = Settings::get(&pool).await.unwrap();
        let defaults = AppearanceSettings::default();
        assert!(
            (reloaded.appearance.background_blur - defaults.background_blur)
                .abs()
                < f32::EPSILON
        );
        assert!(
            (reloaded.appearance.glass_opacity - defaults.glass_opacity).abs()
                < f32::EPSILON
        );
        assert!(
            (reloaded.appearance.background_dim - defaults.background_dim)
                .abs()
                < f32::EPSILON
        );
    }
}
