use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::str::FromStr;

use crate::appearance::discovery::{
    find_extension_schemadir, is_extension_installed, resolve_shell_theme_css,
};
use crate::appearance::{ColorScheme, KEY_COLOR_SCHEME, SCHEMA_INTERFACE};
use crate::backend::{
    get_bool_in, get_i32_in, get_string_in, get_strv, set_bool_in, set_f64_in, set_i32_in,
    set_string_in, set_strv, SettingsStore,
};
use crate::error::Result;
use crate::paths;

use super::style_css::{
    load_shell_style_config, managed_shell_theme_css_path, render_shell_css,
    save_shell_style_config, MANAGED_SHELL_THEME_NAME,
};
use super::tray_group::{
    install_tray_group_extension, load_tray_group_config, save_tray_group_config,
    tray_group_config_path_from_style, EXT_LINOME_TRAY_GROUP,
};
use super::types::{
    validate_shell_config, ClockFormat, DockConfig, DockExtension, LauncherConfig, PanelConfig,
    ShellConfig, ShellExtensionsAvailability, ShellLayout, ShellPosition, ShellStyleConfig,
    TaskbarConfig,
};

pub const SCHEMA_SHELL: &str = "org.gnome.shell";
pub const SCHEMA_DASH_TO_DOCK: &str = "org.gnome.shell.extensions.dash-to-dock";
pub const SCHEMA_DASH_TO_PANEL: &str = "org.gnome.shell.extensions.dash-to-panel";
pub const SCHEMA_USER_THEME: &str = "org.gnome.shell.extensions.user-theme";

pub const EXT_DASH_TO_DOCK: &str = "dash-to-dock@micxgx.gmail.com";
pub const EXT_UBUNTU_DOCK: &str = "ubuntu-dock@ubuntu.com";
pub const EXT_DASH_TO_PANEL: &str = "dash-to-panel@jderose9.github.com";
pub const EXT_USER_THEME: &str = "user-theme@gnome-shell-extensions.gcampax.github.com";

// org.gnome.desktop.interface keys
pub const KEY_CLOCK_FORMAT: &str = "clock-format";
pub const KEY_CLOCK_SHOW_DATE: &str = "clock-show-date";
pub const KEY_CLOCK_SHOW_SECONDS: &str = "clock-show-seconds";
pub const KEY_SHOW_BATTERY_PERCENTAGE: &str = "show-battery-percentage";
pub const KEY_ENABLE_HOT_CORNERS: &str = "enable-hot-corners";

// org.gnome.shell keys
pub const KEY_START_IN_OVERVIEW: &str = "start-in-overview";
pub const KEY_ENABLED_EXTENSIONS: &str = "enabled-extensions";
pub const KEY_DISABLED_EXTENSIONS: &str = "disabled-extensions";

// org.gnome.shell.extensions.dash-to-dock keys
pub const KEY_DOCK_POSITION: &str = "dock-position";
pub const KEY_DOCK_ICON_SIZE: &str = "dash-max-icon-size";
pub const KEY_DOCK_FIXED: &str = "dock-fixed";
pub const KEY_DOCK_AUTOHIDE: &str = "autohide";
pub const KEY_DOCK_INTELLIHIDE: &str = "intellihide";
pub const KEY_DOCK_EXTEND_HEIGHT: &str = "extend-height";
pub const KEY_DOCK_TRANSPARENCY_MODE: &str = "transparency-mode";
pub const KEY_DOCK_BACKGROUND_OPACITY: &str = "background-opacity";

// org.gnome.shell.extensions.dash-to-panel keys
pub const KEY_PANEL_POSITION: &str = "panel-position";
pub const KEY_PANEL_POSITIONS: &str = "panel-positions";
pub const KEY_PANEL_SIZE: &str = "panel-size";
pub const KEY_PANEL_SIZES: &str = "panel-sizes";
pub const KEY_PANEL_INTELLIHIDE: &str = "intellihide";
pub const KEY_PANEL_GROUP_APPS: &str = "group-apps";
pub const KEY_PANEL_TRANS_USE_CUSTOM_OPACITY: &str = "trans-use-custom-opacity";
pub const KEY_PANEL_TRANS_PANEL_OPACITY: &str = "trans-panel-opacity";
pub const KEY_PANEL_GLOBAL_BORDER_RADIUS: &str = "global-border-radius";

// org.gnome.shell.extensions.user-theme keys
pub const KEY_USER_THEME_NAME: &str = "name";


pub fn resolve_dock_extension_from(
    enabled: &[String],
    disabled: &[String],
    is_installed: impl Fn(&str) -> bool,
) -> Option<DockExtension> {
    for ext in DockExtension::ALL {
        let uuid = ext.uuid();
        if is_installed(uuid)
            && enabled.iter().any(|e| e == uuid)
            && !disabled.iter().any(|e| e == uuid)
        {
            return Some(*ext);
        }
    }
    for ext in DockExtension::ALL {
        if is_installed(ext.uuid()) {
            return Some(*ext);
        }
    }
    None
}

pub fn resolve_dock_extension(store: &dyn SettingsStore) -> Option<DockExtension> {
    let enabled = get_strv(store, SCHEMA_SHELL, KEY_ENABLED_EXTENSIONS).unwrap_or_default();
    let disabled = get_strv(store, SCHEMA_SHELL, KEY_DISABLED_EXTENSIONS).unwrap_or_default();
    if store.is_system_store() {
        resolve_dock_extension_from(&enabled, &disabled, is_extension_installed)
    } else {
        resolve_dock_extension_from(&enabled, &disabled, |uuid| {
            enabled.iter().any(|e| e == uuid) || disabled.iter().any(|e| e == uuid)
        })
    }
}

pub fn shell_extensions_availability(store: &dyn SettingsStore) -> ShellExtensionsAvailability {
    let dock_extension = resolve_dock_extension(store);
    ShellExtensionsAvailability {
        dock: dock_extension.is_some(),
        dock_extension,
        dash_to_panel: is_extension_installed(EXT_DASH_TO_PANEL),
        user_theme: is_extension_installed(EXT_USER_THEME),
    }
}


pub fn update_json_map_string(raw: &str, value: &str) -> Option<String> {
    let mut parsed: serde_json::Value = serde_json::from_str(raw.trim()).ok()?;
    let map = parsed.as_object_mut()?;
    if map.is_empty() {
        return None;
    }
    for v in map.values_mut() {
        *v = serde_json::Value::String(value.to_string());
    }
    serde_json::to_string(&parsed).ok()
}

/// Updates every existing monitor entry in a JSON object string (e.g. `panel-sizes`)
/// to `value`. Returns `None` if the JSON is empty or not an object with keys.
pub fn update_json_map_u32(raw: &str, value: u32) -> Option<String> {
    let mut parsed: serde_json::Value = serde_json::from_str(raw.trim()).ok()?;
    let map = parsed.as_object_mut()?;
    if map.is_empty() {
        return None;
    }
    for v in map.values_mut() {
        *v = serde_json::Value::Number(serde_json::Number::from(value));
    }
    serde_json::to_string(&parsed).ok()
}


fn is_dark_surface(store: &dyn SettingsStore, base_theme: &str) -> bool {
    if let Ok(raw) = get_string_in(store, None, SCHEMA_INTERFACE, KEY_COLOR_SCHEME) {
        if let Ok(scheme) = ColorScheme::from_str(&raw) {
            if scheme == ColorScheme::PreferDark {
                return true;
            }
            if scheme == ColorScheme::PreferLight {
                return false;
            }
        }
    }
    base_theme.to_ascii_lowercase().contains("dark")
}

fn update_extension_lists(
    store: &dyn SettingsStore,
    enable: &[&str],
    disable: &[&str],
) -> Result<()> {
    let mut enabled = get_strv(store, SCHEMA_SHELL, KEY_ENABLED_EXTENSIONS).unwrap_or_default();
    let mut disabled = get_strv(store, SCHEMA_SHELL, KEY_DISABLED_EXTENSIONS).unwrap_or_default();

    for uuid in enable {
        if !enabled.iter().any(|x| x == uuid) {
            enabled.push((*uuid).to_string());
        }
        disabled.retain(|x| x != uuid);
    }

    for uuid in disable {
        enabled.retain(|x| x != uuid);
        if !disabled.iter().any(|x| x == uuid) {
            disabled.push((*uuid).to_string());
        }
    }

    set_strv(store, SCHEMA_SHELL, KEY_ENABLED_EXTENSIONS, &enabled)?;
    set_strv(store, SCHEMA_SHELL, KEY_DISABLED_EXTENSIONS, &disabled)?;

    if store.is_system_store() {
        let gnome_ext = paths::resolve_system_binary("gnome-extensions");
        for uuid in enable {
            let _ = Command::new(&gnome_ext)
                .args(["enable", uuid])
                .output();
        }
        for uuid in disable {
            let _ = Command::new(&gnome_ext)
                .args(["disable", uuid])
                .output();
        }
    }

    Ok(())
}

fn dock_schemadir(store: &dyn SettingsStore) -> (bool, Option<PathBuf>) {
    if !store.is_system_store() {
        return (true, None);
    }
    match resolve_dock_extension(store) {
        Some(ext) => (true, find_extension_schemadir(ext.uuid())),
        None => (false, None),
    }
}

fn taskbar_schemadir(store: &dyn SettingsStore) -> (bool, Option<PathBuf>) {
    if !store.is_system_store() {
        return (true, None);
    }
    let dir = find_extension_schemadir(EXT_DASH_TO_PANEL);
    (dir.is_some(), dir)
}

fn user_theme_schemadir(store: &dyn SettingsStore) -> (bool, Option<PathBuf>) {
    if !store.is_system_store() {
        return (true, None);
    }
    let dir = find_extension_schemadir(EXT_USER_THEME);
    (dir.is_some(), dir)
}

pub fn get_shell(store: &dyn SettingsStore, style_config_path: Option<&Path>) -> Result<ShellConfig> {
    let clock_format = get_string_in(store, None, SCHEMA_INTERFACE, KEY_CLOCK_FORMAT)
        .ok()
        .and_then(|s| ClockFormat::from_str(&s).ok())
        .unwrap_or_default();
    let clock_show_date =
        get_bool_in(store, None, SCHEMA_INTERFACE, KEY_CLOCK_SHOW_DATE).unwrap_or(true);
    let clock_show_seconds =
        get_bool_in(store, None, SCHEMA_INTERFACE, KEY_CLOCK_SHOW_SECONDS).unwrap_or(false);
    let show_battery_percentage =
        get_bool_in(store, None, SCHEMA_INTERFACE, KEY_SHOW_BATTERY_PERCENTAGE).unwrap_or(false);
    let enable_hot_corners =
        get_bool_in(store, None, SCHEMA_INTERFACE, KEY_ENABLE_HOT_CORNERS).unwrap_or(false);
    let start_in_overview =
        get_bool_in(store, None, SCHEMA_SHELL, KEY_START_IN_OVERVIEW).unwrap_or(false);

    let enabled_exts = get_strv(store, SCHEMA_SHELL, KEY_ENABLED_EXTENSIONS).unwrap_or_default();
    let layout = if enabled_exts.iter().any(|e| e == EXT_DASH_TO_PANEL) {
        ShellLayout::Taskbar
    } else {
        ShellLayout::PanelAndDock
    };

    let (dock_available, dock_dir) = dock_schemadir(store);
    let dock = if dock_available {
        let dir = dock_dir.as_deref();
        let position = get_string_in(store, dir, SCHEMA_DASH_TO_DOCK, KEY_DOCK_POSITION)
            .ok()
            .and_then(|s| ShellPosition::from_str(&s).ok())
            .filter(|p| *p != ShellPosition::Top)
            .unwrap_or(ShellPosition::Bottom);
        let icon_size = get_i32_in(store, dir, SCHEMA_DASH_TO_DOCK, KEY_DOCK_ICON_SIZE)
            .map(|v| v.max(1) as u32)
            .unwrap_or(48);
        let autohide =
            get_bool_in(store, dir, SCHEMA_DASH_TO_DOCK, KEY_DOCK_AUTOHIDE).unwrap_or(true);
        let extend_height =
            get_bool_in(store, dir, SCHEMA_DASH_TO_DOCK, KEY_DOCK_EXTEND_HEIGHT).unwrap_or(false);
        DockConfig {
            position,
            icon_size,
            autohide,
            extend_height,
        }
    } else {
        DockConfig::default()
    };

    let (taskbar_available, taskbar_dir) = taskbar_schemadir(store);
    let taskbar = if taskbar_available {
        let dir = taskbar_dir.as_deref();
        let position = get_string_in(store, dir, SCHEMA_DASH_TO_PANEL, KEY_PANEL_POSITION)
            .ok()
            .and_then(|s| ShellPosition::from_str(&s).ok())
            .unwrap_or(ShellPosition::Bottom);
        let panel_size = get_i32_in(store, dir, SCHEMA_DASH_TO_PANEL, KEY_PANEL_SIZE)
            .map(|v| v.max(1) as u32)
            .unwrap_or(42);
        let intellihide =
            get_bool_in(store, dir, SCHEMA_DASH_TO_PANEL, KEY_PANEL_INTELLIHIDE).unwrap_or(false);
        let group_apps =
            get_bool_in(store, dir, SCHEMA_DASH_TO_PANEL, KEY_PANEL_GROUP_APPS).unwrap_or(true);
        TaskbarConfig {
            position,
            panel_size,
            intellihide,
            group_apps,
        }
    } else {
        TaskbarConfig::default()
    };

    let mut style = if let Some(path) = style_config_path {
        if path.is_file() {
            load_shell_style_config(path)?
        } else {
            ShellStyleConfig::default()
        }
    } else {
        ShellStyleConfig::default()
    };

    if style.base_theme.is_empty() {
        let (ut_available, ut_dir) = user_theme_schemadir(store);
        if ut_available {
            if let Ok(current) =
                get_string_in(store, ut_dir.as_deref(), SCHEMA_USER_THEME, KEY_USER_THEME_NAME)
            {
                if current != MANAGED_SHELL_THEME_NAME {
                    style.base_theme = current;
                }
            }
        }
    }

    let disabled_exts = get_strv(store, SCHEMA_SHELL, KEY_DISABLED_EXTENSIONS).unwrap_or_default();
    let tray_enabled = enabled_exts.iter().any(|e| e == EXT_LINOME_TRAY_GROUP)
        && !disabled_exts.iter().any(|e| e == EXT_LINOME_TRAY_GROUP);
    let mut tray_group = tray_group_config_path_from_style(style_config_path)
        .and_then(|tray_path| load_tray_group_config(&tray_path).ok())
        .unwrap_or_default();
    tray_group.enabled = tray_enabled;

    Ok(ShellConfig {
        layout,
        style,
        panel: PanelConfig {
            clock_format,
            clock_show_date,
            clock_show_seconds,
            show_battery_percentage,
        },
        dock,
        taskbar,
        launcher: LauncherConfig {
            start_in_overview,
            enable_hot_corners,
        },
        tray_group,
    })
}

pub fn set_shell(
    store: &dyn SettingsStore,
    config: &ShellConfig,
    home_dir: Option<&Path>,
    style_config_path: Option<&Path>,
) -> Result<()> {
    validate_shell_config(config)?;

    // 1. Panel
    set_string_in(
        store,
        None,
        SCHEMA_INTERFACE,
        KEY_CLOCK_FORMAT,
        config.panel.clock_format.as_str(),
    )?;
    set_bool_in(
        store,
        None,
        SCHEMA_INTERFACE,
        KEY_CLOCK_SHOW_DATE,
        config.panel.clock_show_date,
    )?;
    set_bool_in(
        store,
        None,
        SCHEMA_INTERFACE,
        KEY_CLOCK_SHOW_SECONDS,
        config.panel.clock_show_seconds,
    )?;
    set_bool_in(
        store,
        None,
        SCHEMA_INTERFACE,
        KEY_SHOW_BATTERY_PERCENTAGE,
        config.panel.show_battery_percentage,
    )?;

    // 2. App Launcher & Overview
    set_bool_in(
        store,
        None,
        SCHEMA_SHELL,
        KEY_START_IN_OVERVIEW,
        config.launcher.start_in_overview,
    )?;
    set_bool_in(
        store,
        None,
        SCHEMA_INTERFACE,
        KEY_ENABLE_HOT_CORNERS,
        config.launcher.enable_hot_corners,
    )?;

    // 3. Layout Switcher (Panel + Dock vs Taskbar)
    let enabled_exts = get_strv(store, SCHEMA_SHELL, KEY_ENABLED_EXTENSIONS).unwrap_or_default();
    match config.layout {
        ShellLayout::PanelAndDock => {
            let mut enable = Vec::new();
            let mut disable = vec![EXT_DASH_TO_PANEL];
            if let Some(ext) = resolve_dock_extension(store) {
                enable.push(ext.uuid());
                for other in DockExtension::ALL {
                    if *other != ext && enabled_exts.iter().any(|e| e == other.uuid()) {
                        disable.push(other.uuid());
                    }
                }
            }
            update_extension_lists(store, &enable, &disable)?;
        }
        ShellLayout::Taskbar => {
            let disable: Vec<&str> = DockExtension::ALL
                .iter()
                .filter(|ext| {
                    (store.is_system_store() && is_extension_installed(ext.uuid()))
                        || enabled_exts.iter().any(|e| e == ext.uuid())
                })
                .map(|ext| ext.uuid())
                .collect();
            update_extension_lists(store, &[EXT_DASH_TO_PANEL], &disable)?;
        }
    }

    // 4. Dock
    let (dock_available, dock_dir) = dock_schemadir(store);
    if dock_available {
        let dir = dock_dir.as_deref();
        set_string_in(
            store,
            dir,
            SCHEMA_DASH_TO_DOCK,
            KEY_DOCK_POSITION,
            config.dock.position.as_str(),
        )?;
        set_i32_in(
            store,
            dir,
            SCHEMA_DASH_TO_DOCK,
            KEY_DOCK_ICON_SIZE,
            config.dock.icon_size as i32,
        )?;
        set_bool_in(
            store,
            dir,
            SCHEMA_DASH_TO_DOCK,
            KEY_DOCK_AUTOHIDE,
            config.dock.autohide,
        )?;
        set_bool_in(
            store,
            dir,
            SCHEMA_DASH_TO_DOCK,
            KEY_DOCK_INTELLIHIDE,
            config.dock.autohide,
        )?;
        set_bool_in(
            store,
            dir,
            SCHEMA_DASH_TO_DOCK,
            KEY_DOCK_FIXED,
            !config.dock.autohide,
        )?;
        set_bool_in(
            store,
            dir,
            SCHEMA_DASH_TO_DOCK,
            KEY_DOCK_EXTEND_HEIGHT,
            config.dock.extend_height,
        )?;
        if config.style.enabled {
            set_string_in(
                store,
                dir,
                SCHEMA_DASH_TO_DOCK,
                KEY_DOCK_TRANSPARENCY_MODE,
                "FIXED",
            )?;
            set_f64_in(
                store,
                dir,
                SCHEMA_DASH_TO_DOCK,
                KEY_DOCK_BACKGROUND_OPACITY,
                config.style.opacity,
            )?;
        }
    }

    // 5. Taskbar (Dash-to-Panel)
    let (taskbar_available, taskbar_dir) = taskbar_schemadir(store);
    if taskbar_available {
        let dir = taskbar_dir.as_deref();
        set_string_in(
            store,
            dir,
            SCHEMA_DASH_TO_PANEL,
            KEY_PANEL_POSITION,
            config.taskbar.position.as_str(),
        )?;
        if let Ok(raw_positions) =
            get_string_in(store, dir, SCHEMA_DASH_TO_PANEL, KEY_PANEL_POSITIONS)
        {
            if let Some(updated) =
                update_json_map_string(&raw_positions, config.taskbar.position.as_str())
            {
                let _ = set_string_in(
                    store,
                    dir,
                    SCHEMA_DASH_TO_PANEL,
                    KEY_PANEL_POSITIONS,
                    &updated,
                );
            }
        }
        set_i32_in(
            store,
            dir,
            SCHEMA_DASH_TO_PANEL,
            KEY_PANEL_SIZE,
            config.taskbar.panel_size as i32,
        )?;
        if let Ok(raw_sizes) = get_string_in(store, dir, SCHEMA_DASH_TO_PANEL, KEY_PANEL_SIZES) {
            if let Some(updated) = update_json_map_u32(&raw_sizes, config.taskbar.panel_size) {
                let _ =
                    set_string_in(store, dir, SCHEMA_DASH_TO_PANEL, KEY_PANEL_SIZES, &updated);
            }
        }
        set_bool_in(
            store,
            dir,
            SCHEMA_DASH_TO_PANEL,
            KEY_PANEL_INTELLIHIDE,
            config.taskbar.intellihide,
        )?;
        set_bool_in(
            store,
            dir,
            SCHEMA_DASH_TO_PANEL,
            KEY_PANEL_GROUP_APPS,
            config.taskbar.group_apps,
        )?;
        if config.style.enabled {
            set_bool_in(
                store,
                dir,
                SCHEMA_DASH_TO_PANEL,
                KEY_PANEL_TRANS_USE_CUSTOM_OPACITY,
                true,
            )?;
            set_f64_in(
                store,
                dir,
                SCHEMA_DASH_TO_PANEL,
                KEY_PANEL_TRANS_PANEL_OPACITY,
                config.style.opacity,
            )?;
            let dtp_radius = (config.style.corner_radius / 5).min(5) as i32;
            set_i32_in(
                store,
                dir,
                SCHEMA_DASH_TO_PANEL,
                KEY_PANEL_GLOBAL_BORDER_RADIUS,
                dtp_radius,
            )?;
        }
    }

    // 6. System Tray Group (bundled extension + live JSON config)
    if let Some(tray_path) = tray_group_config_path_from_style(style_config_path) {
        save_tray_group_config(&tray_path, &config.tray_group)?;
    }
    if config.tray_group.enabled {
        if let Some(home) = home_dir {
            install_tray_group_extension(home)?;
        }
        update_extension_lists(store, &[EXT_LINOME_TRAY_GROUP], &[])?;
    } else {
        update_extension_lists(store, &[], &[EXT_LINOME_TRAY_GROUP])?;
    }

    // 7. Global Shell Visual Style (managed CSS overlay via user-theme)
    if let Some(path) = style_config_path {
        save_shell_style_config(path, &config.style)?;
    }

    let (ut_available, ut_dir) = user_theme_schemadir(store);
    if config.style.enabled {
        if let Some(home) = home_dir {
            let base_css = resolve_shell_theme_css(&config.style.base_theme);
            let dark = is_dark_surface(store, &config.style.base_theme);
            let css = render_shell_css(&config.style, dark, base_css.as_deref());
            let css_path = managed_shell_theme_css_path(home);
            if let Some(parent) = css_path.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(css_path, css)?;
        }

        if ut_available {
            update_extension_lists(store, &[EXT_USER_THEME], &[])?;
            let dir = ut_dir.as_deref();
            let current = get_string_in(store, dir, SCHEMA_USER_THEME, KEY_USER_THEME_NAME)
                .unwrap_or_default();
            if current == MANAGED_SHELL_THEME_NAME {
                let _ = set_string_in(store, dir, SCHEMA_USER_THEME, KEY_USER_THEME_NAME, "");
            }
            set_string_in(
                store,
                dir,
                SCHEMA_USER_THEME,
                KEY_USER_THEME_NAME,
                MANAGED_SHELL_THEME_NAME,
            )?;
        }
    } else if ut_available {
        let dir = ut_dir.as_deref();
        set_string_in(
            store,
            dir,
            SCHEMA_USER_THEME,
            KEY_USER_THEME_NAME,
            &config.style.base_theme,
        )?;
    }

    Ok(())
}
