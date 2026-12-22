pub mod service;
pub mod style_css;
pub mod tray_group;
pub mod types;
#[cfg(test)]
mod tests;

pub use service::*;
pub use style_css::{
    default_shell_style_config_path, load_shell_style_config, managed_shell_theme_css_path,
    render_shell_css, save_shell_style_config, MANAGED_SHELL_THEME_NAME,
};
pub use tray_group::{
    default_tray_group_config_path, format_pinned_list, install_tray_group_extension,
    is_extension_loaded_by_shell, load_tray_group_config, parse_pinned_list,
    save_tray_group_config, tray_group_needs_relogin, EXT_LINOME_TRAY_GROUP,
};
pub use types::{
    validate_shell_config, ClockFormat, DockConfig, DockExtension, LauncherConfig, PanelConfig,
    ShellConfig, ShellExtensionsAvailability, ShellLayout, ShellPosition, ShellStyleConfig, TaskbarConfig,
    TrayGroupConfig, TrayGroupMode, DEFAULT_TRAY_DRAWER_COLUMNS, DEFAULT_TRAY_DRAWER_PADDING,
    DEFAULT_TRAY_ICON_PADDING, MAX_CORNER_RADIUS, MAX_DOCK_ICON_SIZE, MAX_OPACITY,
    MAX_TASKBAR_SIZE, MAX_TRAY_DRAWER_COLUMNS, MAX_TRAY_DRAWER_PADDING, MAX_TRAY_ICON_PADDING,
    MIN_DOCK_ICON_SIZE, MIN_OPACITY, MIN_TASKBAR_SIZE, MIN_TRAY_DRAWER_COLUMNS,
};
