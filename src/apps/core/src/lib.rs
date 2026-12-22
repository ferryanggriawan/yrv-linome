pub mod appearance;
pub mod backend;
pub mod backup;
pub mod error;
pub mod fonts;
pub mod notifications;
pub mod paths;
pub mod preset;
pub mod service;
pub mod setup;
pub mod shell;
pub mod snapshot;
pub mod wallpaper;

pub use appearance::discovery::{list_cursor_themes, list_gtk_themes, list_icon_themes};
pub use appearance::{infer_theme_style, AccentColor, AppearanceConfig, ColorScheme};
pub use backend::{GSettingsCliStore, MemorySettingsStore, SettingsStore};
pub use backup::{BackupManager, DEFAULT_MAX_BACKUPS};
pub use error::{LinomeError, Result};
pub use fonts::FontsConfig;
pub use notifications::NotificationsConfig;
pub use preset::{DesktopSnapshot, PresetManager};
pub use service::LinomeService;
pub use setup::{
    ExtensionActionOutcome, ExtensionSetupOutcome, ExtensionState, RevertReport, SetupReport,
    SetupStatus, EXT_APPINDICATOR, EXT_UBUNTU_APPINDICATORS,
};
pub use shell::{
    format_pinned_list, parse_pinned_list, ClockFormat, DockConfig, DockExtension, LauncherConfig,
    PanelConfig, ShellConfig, ShellExtensionsAvailability, ShellLayout, ShellPosition,
    ShellStyleConfig, TaskbarConfig, TrayGroupConfig, TrayGroupMode, DEFAULT_TRAY_DRAWER_COLUMNS,
    DEFAULT_TRAY_DRAWER_PADDING, DEFAULT_TRAY_ICON_PADDING, MAX_TRAY_DRAWER_COLUMNS,
    MAX_TRAY_DRAWER_PADDING, MAX_TRAY_ICON_PADDING, MIN_TRAY_DRAWER_COLUMNS,
};
pub use wallpaper::rotate::{RotationOrder, WallpaperRotateConfig};
pub use wallpaper::sync::{
    SyncedFile, WallhavenCategory, WallhavenMinResolution, WallhavenSorting, WallpaperSyncConfig,
    WallpaperSyncReport, WallpaperSyncSource,
};
pub use wallpaper::{PictureOption, WallpaperConfig};

#[cfg(test)]
pub(crate) mod test_support {
    use crate::appearance::{
        KEY_ACCENT_COLOR, KEY_COLOR_SCHEME, KEY_CURSOR_THEME, KEY_GTK_THEME, KEY_ICON_THEME,
        SCHEMA_INTERFACE,
    };
    use crate::backend::MemorySettingsStore;
    use crate::fonts::{
        KEY_DOCUMENT_FONT_NAME, KEY_FONT_NAME, KEY_MONOSPACE_FONT_NAME, KEY_TEXT_SCALING_FACTOR,
    };
    use crate::notifications::{KEY_SHOW_BANNERS, KEY_SHOW_IN_LOCK_SCREEN, SCHEMA_NOTIFICATIONS};
    use crate::wallpaper::{
        KEY_PICTURE_OPTIONS, KEY_PICTURE_URI, KEY_PICTURE_URI_DARK, SCHEMA_BACKGROUND,
    };

    pub(crate) fn seed_store() -> MemorySettingsStore {
        MemorySettingsStore::with_entries([
            (
                SCHEMA_BACKGROUND,
                KEY_PICTURE_URI,
                "'file:///home/user/light.jpg'",
            ),
            (
                SCHEMA_BACKGROUND,
                KEY_PICTURE_URI_DARK,
                "'file:///home/user/dark.jpg'",
            ),
            (SCHEMA_BACKGROUND, KEY_PICTURE_OPTIONS, "'zoom'"),
            (SCHEMA_INTERFACE, KEY_COLOR_SCHEME, "'prefer-light'"),
            (SCHEMA_INTERFACE, KEY_ACCENT_COLOR, "'teal'"),
            (SCHEMA_INTERFACE, KEY_GTK_THEME, "'Yaru'"),
            (SCHEMA_INTERFACE, KEY_ICON_THEME, "'Yaru'"),
            (SCHEMA_INTERFACE, KEY_CURSOR_THEME, "'breeze_cursors'"),
            (SCHEMA_INTERFACE, KEY_FONT_NAME, "'Noto Sans 10'"),
            (SCHEMA_INTERFACE, KEY_DOCUMENT_FONT_NAME, "'Noto Sans 10'"),
            (SCHEMA_INTERFACE, KEY_MONOSPACE_FONT_NAME, "'Hack 10'"),
            (SCHEMA_INTERFACE, KEY_TEXT_SCALING_FACTOR, "1.0"),
            (SCHEMA_NOTIFICATIONS, KEY_SHOW_BANNERS, "true"),
            (SCHEMA_NOTIFICATIONS, KEY_SHOW_IN_LOCK_SCREEN, "true"),
        ])
    }
}
