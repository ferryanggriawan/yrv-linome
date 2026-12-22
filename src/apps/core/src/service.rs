use std::path::PathBuf;

use crate::appearance::discovery;
use crate::appearance::{self, AccentColor, AppearanceConfig, ColorScheme};
use crate::backend::{GSettingsCliStore, SettingsStore};
use crate::backup::BackupManager;
use crate::error::{LinomeError, Result};
use crate::fonts::{self, FontsConfig};
use crate::notifications::{self, NotificationsConfig};
use crate::preset::PresetManager;
use crate::setup::{self, RevertReport, SetupReport, SetupStatus};
use crate::shell::{self, ShellConfig, ShellExtensionsAvailability};
use crate::snapshot::DesktopSnapshot;
use crate::startup::{self, CustomStartupRequest, DesktopAppInfo, StartupApp};
use crate::wallpaper::rotate::WallpaperRotateConfig;
use crate::wallpaper::sync::{WallpaperSyncConfig, WallpaperSyncReport};
use crate::wallpaper::{self, PictureOption, WallpaperConfig};
use crate::windows::{
    self, ButtonPlacement, FocusMode, TitlebarAction, WindowActionKey, WindowsConfig,
};

/// High-level service facade shared by both `linome-cli` and `linome-gui`.
pub struct LinomeService<S: SettingsStore> {
    store: S,
    presets: PresetManager,
    backups: BackupManager,
    sync_home_dir: Option<PathBuf>,
}

impl LinomeService<GSettingsCliStore> {
    pub fn system() -> Result<Self> {
        Ok(Self {
            store: GSettingsCliStore::new(),
            presets: PresetManager::new()?,
            backups: BackupManager::new()?,
            sync_home_dir: std::env::var_os("HOME").map(PathBuf::from),
        })
    }
}

impl<S: SettingsStore> LinomeService<S> {
    pub fn new(store: S, presets: PresetManager, backups: BackupManager) -> Self {
        Self {
            store,
            presets,
            backups,
            sync_home_dir: None,
        }
    }

    pub fn with_dirs(store: S, presets_dir: PathBuf, backups_dir: PathBuf) -> Self {
        Self {
            store,
            presets: PresetManager::with_dir(presets_dir),
            backups: BackupManager::with_dir(backups_dir),
            sync_home_dir: None,
        }
    }

    pub fn with_sync_home_dir(mut self, home_dir: PathBuf) -> Self {
        self.sync_home_dir = Some(home_dir);
        self
    }

    pub fn store(&self) -> &S {
        &self.store
    }

    pub fn presets(&self) -> &PresetManager {
        &self.presets
    }

    pub fn backups(&self) -> &BackupManager {
        &self.backups
    }

    pub fn get_wallpaper(&self) -> Result<WallpaperConfig> {
        wallpaper::get_wallpaper(&self.store)
    }

    pub fn set_wallpaper(&self, config: &WallpaperConfig) -> Result<()> {
        wallpaper::set_wallpaper(&self.store, config)
    }

    pub fn get_wallpaper_sync_config(&self) -> Result<WallpaperSyncConfig> {
        let path = wallpaper::sync::default_sync_config_path()?;
        wallpaper::sync::load_sync_config(&path)
    }

    pub fn save_wallpaper_sync_config(&self, cfg: &WallpaperSyncConfig) -> Result<()> {
        let path = wallpaper::sync::default_sync_config_path()?;
        wallpaper::sync::save_sync_config(&path, cfg)?;
        wallpaper::sync::apply_systemd_timer(cfg.enabled)
    }

    pub fn run_wallpaper_sync(&self) -> Result<WallpaperSyncReport> {
        let cfg = self.get_wallpaper_sync_config()?;
        wallpaper::sync::run_sync(&cfg)
    }

    pub fn get_wallpaper_rotate_config(&self) -> Result<WallpaperRotateConfig> {
        let path = wallpaper::rotate::default_rotate_config_path()?;
        wallpaper::rotate::load_rotate_config(&path)
    }

    pub fn save_wallpaper_rotate_config(&self, cfg: &WallpaperRotateConfig) -> Result<()> {
        let path = wallpaper::rotate::default_rotate_config_path()?;
        wallpaper::rotate::save_rotate_config(&path, cfg)?;
        wallpaper::rotate::apply_rotate_systemd_timer(cfg.enabled, cfg.interval_minutes)
    }

    pub fn rotate_wallpaper(&self) -> Result<PathBuf> {
        let path = wallpaper::rotate::default_rotate_config_path()?;
        let mut cfg = wallpaper::rotate::load_rotate_config(&path)?;
        let images = wallpaper::rotate::list_folder_images(&cfg.folder)?;
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0);
        let chosen = wallpaper::rotate::pick_next_image(
            &images,
            cfg.order,
            cfg.last_applied.as_deref(),
            seed,
        )
        .ok_or_else(|| {
            LinomeError::NotFound(format!(
                "no images found in wallpaper folder: {}",
                cfg.folder.display()
            ))
        })?;

        let current_mode = self
            .get_wallpaper()
            .map(|w| w.picture_options)
            .unwrap_or(PictureOption::Zoom);
        let chosen_str = chosen.to_string_lossy().to_string();
        self.set_wallpaper(&WallpaperConfig {
            picture_uri: chosen_str.clone(),
            picture_uri_dark: chosen_str,
            picture_options: current_mode,
        })?;

        cfg.last_applied = Some(chosen.clone());
        wallpaper::rotate::save_rotate_config(&path, &cfg)?;
        Ok(chosen)
    }

    pub fn get_appearance(&self) -> Result<AppearanceConfig> {
        appearance::get_appearance(&self.store)
    }

    pub fn set_appearance(&self, config: &AppearanceConfig) -> Result<()> {
        appearance::set_appearance(&self.store, config)?;
        if let Some(home) = &self.sync_home_dir {
            appearance::sync_appearance_theme_files(home, config)?;
        }
        Ok(())
    }

    pub fn set_color_scheme(&self, scheme: ColorScheme) -> Result<()> {
        appearance::set_color_scheme(&self.store, scheme)
    }

    pub fn set_accent_color(&self, accent: AccentColor) -> Result<()> {
        appearance::set_accent_color(&self.store, accent)
    }

    pub fn set_gtk_theme(&self, theme: &str) -> Result<()> {
        appearance::set_gtk_theme(&self.store, theme)?;
        if let Some(home) = &self.sync_home_dir {
            appearance::sync_gtk_theme_files(home, theme)?;
        }
        Ok(())
    }

    pub fn set_icon_theme(&self, theme: &str) -> Result<()> {
        appearance::set_icon_theme(&self.store, theme)?;
        if let Some(home) = &self.sync_home_dir {
            appearance::sync_icon_theme_files(home, theme)?;
        }
        Ok(())
    }

    pub fn set_cursor_theme(&self, theme: &str) -> Result<()> {
        appearance::set_cursor_theme(&self.store, theme)?;
        if let Some(home) = &self.sync_home_dir {
            appearance::sync_cursor_theme_files(home, theme)?;
        }
        Ok(())
    }

    pub fn get_fonts(&self) -> Result<FontsConfig> {
        fonts::get_fonts(&self.store)
    }

    pub fn set_fonts(&self, config: &FontsConfig) -> Result<()> {
        fonts::set_fonts(&self.store, config)
    }

    pub fn set_interface_font(&self, font: &str) -> Result<()> {
        fonts::set_interface_font(&self.store, font)
    }

    pub fn set_document_font(&self, font: &str) -> Result<()> {
        fonts::set_document_font(&self.store, font)
    }

    pub fn set_monospace_font(&self, font: &str) -> Result<()> {
        fonts::set_monospace_font(&self.store, font)
    }

    pub fn set_text_scaling_factor(&self, scale: f64) -> Result<()> {
        fonts::set_text_scaling_factor(&self.store, scale)
    }

    pub fn get_notifications(&self) -> Result<NotificationsConfig> {
        notifications::get_notifications(&self.store)
    }

    pub fn set_notifications(&self, config: &NotificationsConfig) -> Result<()> {
        notifications::set_notifications(&self.store, config)
    }

    pub fn get_windows(&self) -> Result<WindowsConfig> {
        windows::get_windows(&self.store)
    }

    pub fn set_windows(&self, config: &WindowsConfig) -> Result<()> {
        windows::set_windows(&self.store, config)
    }

    pub fn set_window_double_click_action(&self, action: TitlebarAction) -> Result<()> {
        windows::set_double_click_action(&self.store, action)
    }

    pub fn set_window_middle_click_action(&self, action: TitlebarAction) -> Result<()> {
        windows::set_middle_click_action(&self.store, action)
    }

    pub fn set_window_secondary_click_action(&self, action: TitlebarAction) -> Result<()> {
        windows::set_secondary_click_action(&self.store, action)
    }

    pub fn set_window_button_layout(
        &self,
        show_minimize: bool,
        show_maximize: bool,
        placement: ButtonPlacement,
    ) -> Result<()> {
        windows::set_button_layout(&self.store, show_minimize, show_maximize, placement)
    }

    pub fn update_window_button_layout(
        &self,
        show_minimize: Option<bool>,
        show_maximize: Option<bool>,
        placement: Option<ButtonPlacement>,
    ) -> Result<()> {
        windows::update_button_layout(&self.store, show_minimize, show_maximize, placement)
    }

    pub fn set_window_attach_modal_dialogs(&self, enabled: bool) -> Result<()> {
        windows::set_attach_modal_dialogs(&self.store, enabled)
    }

    pub fn set_window_center_new_windows(&self, enabled: bool) -> Result<()> {
        windows::set_center_new_windows(&self.store, enabled)
    }

    pub fn set_window_action_key(&self, key: WindowActionKey) -> Result<()> {
        windows::set_window_action_key(&self.store, key)
    }

    pub fn set_window_resize_with_secondary_click(&self, enabled: bool) -> Result<()> {
        windows::set_resize_with_secondary_click(&self.store, enabled)
    }

    pub fn set_window_focus_mode(&self, mode: FocusMode) -> Result<()> {
        windows::set_focus_mode(&self.store, mode)
    }

    pub fn set_window_auto_raise(&self, enabled: bool) -> Result<()> {
        windows::set_auto_raise(&self.store, enabled)
    }

    pub fn reset_windows(&self) -> Result<()> {
        windows::reset_windows(&self.store)
    }

    fn shell_style_config_path(&self) -> Option<PathBuf> {
        if self.store.is_system_store() {
            shell::default_shell_style_config_path().ok()
        } else {
            self.sync_home_dir
                .as_ref()
                .map(|home| home.join(".config/linome/shell-style.toml"))
        }
    }

    pub fn get_shell(&self) -> Result<ShellConfig> {
        let style_path = self.shell_style_config_path();
        shell::get_shell(&self.store, style_path.as_deref())
    }

    pub fn set_shell(&self, config: &ShellConfig) -> Result<()> {
        let style_path = self.shell_style_config_path();
        shell::set_shell(
            &self.store,
            config,
            self.sync_home_dir.as_deref(),
            style_path.as_deref(),
        )
    }

    pub fn shell_extensions_availability(&self) -> ShellExtensionsAvailability {
        shell::shell_extensions_availability(&self.store)
    }

    pub fn tray_group_needs_relogin(&self, config: &ShellConfig) -> bool {
        shell::tray_group_needs_relogin(&self.store, config)
    }

    pub fn snapshot(&self, name: Option<String>) -> Result<DesktopSnapshot> {
        let snap = DesktopSnapshot::new(
            name,
            self.get_wallpaper()?,
            self.get_appearance()?,
            self.get_fonts()?,
            self.get_notifications()?,
        );
        let snap = match self.get_shell() {
            Ok(shell) => snap.with_shell(shell),
            Err(_) => snap,
        };
        Ok(match self.get_windows() {
            Ok(windows) => snap.with_windows(windows),
            Err(_) => snap,
        })
    }

    pub fn apply_snapshot(&self, snapshot: &DesktopSnapshot) -> Result<()> {
        self.set_wallpaper(&snapshot.wallpaper)?;
        self.set_appearance(&snapshot.appearance)?;
        self.set_fonts(&snapshot.fonts)?;
        self.set_notifications(&snapshot.notifications)?;
        if let Some(shell) = &snapshot.shell {
            self.set_shell(shell)?;
        }
        if let Some(windows) = &snapshot.windows {
            self.set_windows(windows)?;
        }
        Ok(())
    }

    pub fn list_presets(&self) -> Result<Vec<String>> {
        self.presets.list_presets()
    }

    pub fn save_preset(&self, name: &str) -> Result<PathBuf> {
        let snap = self.snapshot(Some(name.to_string()))?;
        self.presets.save_preset(name, &snap)
    }

    /// Creates an automatic backup of the current state, then applies the named preset.
    /// Returns the created backup ID.
    pub fn apply_preset(&self, name: &str) -> Result<String> {
        let target = self.presets.load_preset(name)?;
        let current = self.snapshot(Some(format!("pre-{name}")))?;
        let backup_id = self.backups.save_backup(&current)?;
        self.apply_snapshot(&target)?;
        Ok(backup_id)
    }

    pub fn delete_preset(&self, name: &str) -> Result<()> {
        self.presets.delete_preset(name)
    }

    pub fn list_backups(&self) -> Result<Vec<String>> {
        self.backups.list_backups()
    }

    pub fn create_backup(&self) -> Result<String> {
        let snap = self.snapshot(None)?;
        self.backups.save_backup(&snap)
    }

    pub fn restore_backup(&self, id: &str) -> Result<DesktopSnapshot> {
        let snap = self.backups.load_backup(id)?;
        self.apply_snapshot(&snap)?;
        Ok(snap)
    }

    pub fn list_gtk_themes(&self) -> Vec<String> {
        discovery::list_gtk_themes()
    }

    pub fn list_icon_themes(&self) -> Vec<String> {
        discovery::list_icon_themes()
    }

    pub fn list_cursor_themes(&self) -> Vec<String> {
        discovery::list_cursor_themes()
    }

    pub fn list_shell_themes(&self) -> Vec<String> {
        discovery::list_shell_themes()
    }

    pub fn check_extension_setup(&self) -> SetupStatus {
        setup::check_extension_setup()
    }

    pub fn run_extension_setup(&self) -> Result<SetupReport> {
        setup::run_extension_setup()
    }

    pub fn revert_extension_setup(&self) -> Result<RevertReport> {
        setup::revert_extension_setup()
    }

    fn autostart_dir(&self) -> Result<PathBuf> {
        if self.store.is_system_store() {
            startup::default_autostart_dir()
        } else if let Some(home) = &self.sync_home_dir {
            Ok(home.join(".config/autostart"))
        } else {
            Err(LinomeError::Validation(
                "sync_home_dir must be set when using a non-system store for startup operations"
                    .to_string(),
            ))
        }
    }

    fn application_dirs(&self) -> Vec<PathBuf> {
        if self.store.is_system_store() {
            startup::default_application_dirs()
        } else if let Some(home) = &self.sync_home_dir {
            vec![home.join(".local/share/applications")]
        } else {
            Vec::new()
        }
    }

    pub fn list_startup_apps(&self) -> Result<Vec<StartupApp>> {
        startup::list_startup_apps(&self.autostart_dir()?)
    }

    pub fn discover_installed_apps(&self) -> Vec<DesktopAppInfo> {
        startup::discover_installed_apps_in(&self.application_dirs())
    }

    pub fn add_startup_app(&self, app_id: &str) -> Result<StartupApp> {
        startup::add_startup_app_by_id(&self.autostart_dir()?, &self.application_dirs(), app_id)
    }

    pub fn add_custom_startup_app(&self, req: &CustomStartupRequest) -> Result<StartupApp> {
        startup::add_custom_startup_app(&self.autostart_dir()?, req)
    }

    pub fn set_startup_app_enabled(&self, id: &str, enabled: bool) -> Result<StartupApp> {
        startup::set_startup_app_enabled(&self.autostart_dir()?, id, enabled)
    }

    pub fn remove_startup_app(&self, id: &str) -> Result<String> {
        startup::remove_startup_app(&self.autostart_dir()?, id)
    }
}
