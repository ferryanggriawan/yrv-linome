use std::fs;
use std::path::Path;

use tempfile::TempDir;

use super::*;
use crate::appearance::{KEY_COLOR_SCHEME, SCHEMA_INTERFACE};
use crate::backend::{get_string_in, get_strv, MemorySettingsStore};

fn seed_shell_store() -> MemorySettingsStore {
    MemorySettingsStore::with_entries([
        (SCHEMA_INTERFACE, KEY_COLOR_SCHEME, "'prefer-dark'"),
        (SCHEMA_INTERFACE, KEY_CLOCK_FORMAT, "'24h'"),
        (SCHEMA_INTERFACE, KEY_CLOCK_SHOW_DATE, "true"),
        (SCHEMA_INTERFACE, KEY_CLOCK_SHOW_SECONDS, "false"),
        (SCHEMA_INTERFACE, KEY_SHOW_BATTERY_PERCENTAGE, "false"),
        (SCHEMA_INTERFACE, KEY_ENABLE_HOT_CORNERS, "false"),
        (SCHEMA_SHELL, KEY_START_IN_OVERVIEW, "false"),
        (
            SCHEMA_SHELL,
            KEY_ENABLED_EXTENSIONS,
            "['ding@rastersoft.com', 'ubuntu-dock@ubuntu.com']",
        ),
        (
            SCHEMA_SHELL,
            KEY_DISABLED_EXTENSIONS,
            "['dash-to-panel@jderose9.github.com']",
        ),
        (SCHEMA_DASH_TO_DOCK, KEY_DOCK_POSITION, "'BOTTOM'"),
        (SCHEMA_DASH_TO_DOCK, KEY_DOCK_ICON_SIZE, "48"),
        (SCHEMA_DASH_TO_DOCK, KEY_DOCK_AUTOHIDE, "true"),
        (SCHEMA_DASH_TO_DOCK, KEY_DOCK_EXTEND_HEIGHT, "false"),
        (SCHEMA_DASH_TO_PANEL, KEY_PANEL_POSITION, "'BOTTOM'"),
        (
            SCHEMA_DASH_TO_PANEL,
            KEY_PANEL_POSITIONS,
            "'{\"MON-1\":\"BOTTOM\",\"MON-2\":\"TOP\"}'",
        ),
        (SCHEMA_DASH_TO_PANEL, KEY_PANEL_SIZE, "42"),
        (
            SCHEMA_DASH_TO_PANEL,
            KEY_PANEL_SIZES,
            "'{\"MON-1\":42,\"MON-2\":42}'",
        ),
        (SCHEMA_DASH_TO_PANEL, KEY_PANEL_INTELLIHIDE, "false"),
        (SCHEMA_DASH_TO_PANEL, KEY_PANEL_GROUP_APPS, "true"),
        (SCHEMA_USER_THEME, KEY_USER_THEME_NAME, "'Yaru-dark'"),
    ])
}

#[test]
fn shell_css_renders_all_six_targets_for_dark_and_light() {
    let style = ShellStyleConfig {
        enabled: true,
        base_theme: "Yaru-dark".to_string(),
        opacity: 0.72,
        corner_radius: 14,
    };
    let dark_css = render_shell_css(
        &style,
        true,
        Some(Path::new(
            "/usr/share/gnome-shell/theme/Yaru-dark/gnome-shell.css",
        )),
    );
    assert!(dark_css.contains(
        "@import url(\"file:///usr/share/gnome-shell/theme/Yaru-dark/gnome-shell.css\");"
    ));
    assert!(dark_css.contains("#panel {"));
    assert!(dark_css.contains("#panel.dashtopanelMainPanel"));
    assert!(dark_css.contains("#dashtodockContainer #dash .dash-background"));
    assert!(dark_css.contains(".app-folder-dialog"));
    assert!(dark_css.contains(".quick-settings"));
    assert!(dark_css.contains(".notification-banner"));
    assert!(dark_css.contains("rgba(30, 30, 34, 0.72)"));
    assert!(dark_css.contains("border-radius: 14px;"));

    let light_css = render_shell_css(&style, false, None);
    assert!(light_css.contains("resource:///org/gnome/shell/theme/gnome-shell.css"));
    assert!(light_css.contains("rgba(246, 245, 244, 0.72)"));
}

#[test]
fn json_map_updaters_update_all_monitors_and_skip_empty() {
    assert_eq!(update_json_map_string("{}", "TOP"), None);
    let updated_pos =
        update_json_map_string(r#"{"MON-1":"BOTTOM","MON-2":"LEFT"}"#, "TOP").unwrap();
    let pos_val: serde_json::Value = serde_json::from_str(&updated_pos).unwrap();
    assert_eq!(pos_val["MON-1"], "TOP");
    assert_eq!(pos_val["MON-2"], "TOP");

    assert_eq!(update_json_map_u32("{}", 48), None);
    let updated_size = update_json_map_u32(r#"{"MON-1":42,"MON-2":36}"#, 48).unwrap();
    let size_val: serde_json::Value = serde_json::from_str(&updated_size).unwrap();
    assert_eq!(size_val["MON-1"], 48);
    assert_eq!(size_val["MON-2"], 48);
}

#[test]
fn shell_validation_rejects_out_of_range_values() {
    let mut cfg = ShellConfig::default();
    cfg.style.opacity = 0.1;
    assert!(validate_shell_config(&cfg).is_err());

    cfg = ShellConfig::default();
    cfg.style.corner_radius = 40;
    assert!(validate_shell_config(&cfg).is_err());

    cfg = ShellConfig::default();
    cfg.dock.position = ShellPosition::Top;
    assert!(validate_shell_config(&cfg).is_err());

    cfg = ShellConfig::default();
    cfg.dock.icon_size = 8;
    assert!(validate_shell_config(&cfg).is_err());

    cfg = ShellConfig::default();
    cfg.taskbar.panel_size = 120;
    assert!(validate_shell_config(&cfg).is_err());

    cfg = ShellConfig::default();
    cfg.tray_group.drawer_padding = MAX_TRAY_DRAWER_PADDING + 1;
    assert!(validate_shell_config(&cfg).is_err());

    cfg = ShellConfig::default();
    cfg.tray_group.icon_padding = MAX_TRAY_ICON_PADDING + 1;
    assert!(validate_shell_config(&cfg).is_err());

    cfg = ShellConfig::default();
    cfg.tray_group.drawer_columns = 0;
    assert!(validate_shell_config(&cfg).is_err());

    cfg = ShellConfig::default();
    cfg.tray_group.drawer_columns = MAX_TRAY_DRAWER_COLUMNS + 1;
    assert!(validate_shell_config(&cfg).is_err());

    cfg = ShellConfig::default();
    assert!(validate_shell_config(&cfg).is_ok());
}

#[test]
fn get_and_set_shell_roundtrip_and_switches_extensions() {
    let store = seed_shell_store();
    let tmp = TempDir::new().unwrap();
    let home = tmp.path().join("home");
    let style_path = tmp.path().join("shell-style.toml");

    let mut cfg = get_shell(&store, Some(&style_path)).unwrap();
    assert_eq!(cfg.layout, ShellLayout::PanelAndDock);
    assert_eq!(cfg.style.base_theme, "Yaru-dark");
    assert_eq!(cfg.dock.position, ShellPosition::Bottom);
    assert_eq!(cfg.taskbar.panel_size, 42);

    cfg.layout = ShellLayout::Taskbar;
    cfg.style.enabled = true;
    cfg.style.opacity = 0.75;
    cfg.style.corner_radius = 15;
    cfg.panel.clock_format = ClockFormat::H12;
    cfg.panel.clock_show_seconds = true;
    cfg.taskbar.position = ShellPosition::Top;
    cfg.taskbar.panel_size = 48;
    cfg.launcher.start_in_overview = true;

    set_shell(&store, &cfg, Some(&home), Some(&style_path)).unwrap();

    let enabled = get_strv(&store, SCHEMA_SHELL, KEY_ENABLED_EXTENSIONS).unwrap();
    let disabled = get_strv(&store, SCHEMA_SHELL, KEY_DISABLED_EXTENSIONS).unwrap();
    assert!(enabled.iter().any(|e| e == EXT_DASH_TO_PANEL));
    assert!(enabled.iter().any(|e| e == EXT_USER_THEME));
    assert!(disabled.iter().any(|e| e == EXT_UBUNTU_DOCK));

    assert_eq!(
        store.raw_get(SCHEMA_USER_THEME, KEY_USER_THEME_NAME).as_deref(),
        Some("'Linome-Shell'")
    );
    assert!(managed_shell_theme_css_path(&home).is_file());

    let reloaded = get_shell(&store, Some(&style_path)).unwrap();
    assert_eq!(reloaded.layout, ShellLayout::Taskbar);
    assert_eq!(reloaded.style, cfg.style);
    assert_eq!(reloaded.panel.clock_format, ClockFormat::H12);
    assert!(reloaded.panel.clock_show_seconds);
    assert_eq!(reloaded.taskbar.position, ShellPosition::Top);
    assert_eq!(reloaded.taskbar.panel_size, 48);
    assert!(reloaded.launcher.start_in_overview);

    let raw_positions =
        get_string_in(&store, None, SCHEMA_DASH_TO_PANEL, KEY_PANEL_POSITIONS).unwrap();
    let pos_val: serde_json::Value = serde_json::from_str(&raw_positions).unwrap();
    assert_eq!(pos_val["MON-1"], "TOP");
    assert_eq!(pos_val["MON-2"], "TOP");
}

#[test]
fn parse_pinned_list_trims_and_deduplicates() {
    assert_eq!(
        parse_pinned_list(" slack, , Claude, SLACK, discord "),
        vec!["slack", "Claude", "discord"]
    );
    assert!(parse_pinned_list("  , , ").is_empty());
}

#[test]
fn install_tray_group_extension_writes_all_files() {
    let tmp = TempDir::new().unwrap();
    let ext_dir = install_tray_group_extension(tmp.path()).unwrap();
    assert!(ext_dir.join("metadata.json").is_file());
    assert!(ext_dir.join("extension.js").is_file());
    assert!(ext_dir.join("stylesheet.css").is_file());
    let meta: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(ext_dir.join("metadata.json")).unwrap()).unwrap();
    assert_eq!(meta["uuid"], EXT_LINOME_TRAY_GROUP);
    let ext_js = fs::read_to_string(ext_dir.join("extension.js")).unwrap();
    assert!(ext_js.contains("linome-tray-drawer-menu"));
    assert!(ext_js.contains("drawer_padding"));
    assert!(ext_js.contains("icon_padding"));
    assert!(ext_js.contains("drawer_columns"));
    assert!(ext_js.contains("_syncDrawerTone"));
    assert!(ext_js.contains("_resolvePanelSurface"));
    assert!(ext_js.contains("linome-tray-dark"));
    assert!(ext_js.contains("linome-tray-light"));
    assert!(ext_js.contains("_isIndicatorVisible"));
    assert!(ext_js.contains("notify::visible"));
    let css = fs::read_to_string(ext_dir.join("stylesheet.css")).unwrap();
    assert!(css.contains(".linome-tray-drawer-menu"));
    assert!(css.contains(".linome-tray-drawer-box .panel-button"));
    assert!(!css.contains("rgba(30, 30, 34"));
    assert!(!css.contains("#f2f2f2"));
    assert!(css.contains(".linome-tray-dark"));
    assert!(css.contains(".linome-tray-light"));
}

#[test]
fn tray_group_roundtrip_enables_and_disables_extension() {
    let store = seed_shell_store();
    let tmp = TempDir::new().unwrap();
    let home = tmp.path().join("home");
    let style_path = tmp.path().join("shell-style.toml");

    let mut cfg = get_shell(&store, Some(&style_path)).unwrap();
    assert!(!cfg.tray_group.enabled);

    cfg.tray_group = TrayGroupConfig {
        enabled: true,
        mode: TrayGroupMode::Inline,
        pinned: vec!["slack".to_string(), "claude".to_string()],
        drawer_padding: 12,
        icon_padding: 10,
        drawer_columns: 4,
    };
    set_shell(&store, &cfg, Some(&home), Some(&style_path)).unwrap();

    let enabled = get_strv(&store, SCHEMA_SHELL, KEY_ENABLED_EXTENSIONS).unwrap();
    assert!(enabled.iter().any(|e| e == EXT_LINOME_TRAY_GROUP));
    assert!(home
        .join(".local/share/gnome-shell/extensions")
        .join(EXT_LINOME_TRAY_GROUP)
        .join("extension.js")
        .is_file());

    let reloaded = get_shell(&store, Some(&style_path)).unwrap();
    assert_eq!(reloaded.tray_group, cfg.tray_group);

    // Legacy JSON missing icon_padding / drawer_columns falls back to defaults.
    let legacy_path = tmp.path().join("legacy-tray-group.json");
    fs::write(
        &legacy_path,
        r#"{"mode":"popup","pinned":["discord"],"drawer_padding":10}"#,
    )
    .unwrap();
    let legacy = load_tray_group_config(&legacy_path).unwrap();
    assert_eq!(legacy.mode, TrayGroupMode::Popup);
    assert_eq!(legacy.pinned, vec!["discord".to_string()]);
    assert_eq!(legacy.drawer_padding, 10);
    assert_eq!(legacy.icon_padding, DEFAULT_TRAY_ICON_PADDING);
    assert_eq!(legacy.drawer_columns, DEFAULT_TRAY_DRAWER_COLUMNS);

    cfg.tray_group.enabled = false;
    set_shell(&store, &cfg, Some(&home), Some(&style_path)).unwrap();
    let disabled = get_strv(&store, SCHEMA_SHELL, KEY_DISABLED_EXTENSIONS).unwrap();
    assert!(disabled.iter().any(|e| e == EXT_LINOME_TRAY_GROUP));
}

#[test]
fn resolve_dock_extension_from_precedence_matrix() {
    let s = |items: &[&str]| items.iter().map(|v| (*v).to_string()).collect::<Vec<_>>();

    // 1. Only dash-to-dock installed
    assert_eq!(
        resolve_dock_extension_from(&[], &[], |u| u == EXT_DASH_TO_DOCK),
        Some(DockExtension::DashToDock)
    );

    // 2. Only ubuntu-dock installed
    assert_eq!(
        resolve_dock_extension_from(&[], &[], |u| u == EXT_UBUNTU_DOCK),
        Some(DockExtension::UbuntuDock)
    );

    // 3. Both installed, ubuntu-dock active
    assert_eq!(
        resolve_dock_extension_from(&s(&[EXT_UBUNTU_DOCK]), &[], |_| true),
        Some(DockExtension::UbuntuDock)
    );

    // 4. Both installed, dash-to-dock active
    assert_eq!(
        resolve_dock_extension_from(&s(&[EXT_DASH_TO_DOCK]), &[], |_| true),
        Some(DockExtension::DashToDock)
    );

    // 5. Both installed, neither active (prefers dash-to-dock)
    assert_eq!(
        resolve_dock_extension_from(&[], &s(&[EXT_DASH_TO_DOCK, EXT_UBUNTU_DOCK]), |_| true),
        Some(DockExtension::DashToDock)
    );

    // 6. Neither installed
    assert_eq!(
        resolve_dock_extension_from(&s(&[EXT_DASH_TO_DOCK, EXT_UBUNTU_DOCK]), &[], |_| false),
        None
    );
}

#[test]
fn set_shell_switches_dash_to_dock_and_handles_both_or_none() {
    // Switching PanelAndDock <-> Taskbar with dash-to-dock@micxgx.gmail.com
    let store = MemorySettingsStore::with_entries([
        (SCHEMA_INTERFACE, KEY_COLOR_SCHEME, "'prefer-dark'"),
        (SCHEMA_INTERFACE, KEY_CLOCK_FORMAT, "'24h'"),
        (
            SCHEMA_SHELL,
            KEY_ENABLED_EXTENSIONS,
            "['dash-to-dock@micxgx.gmail.com']",
        ),
        (
            SCHEMA_SHELL,
            KEY_DISABLED_EXTENSIONS,
            "['dash-to-panel@jderose9.github.com']",
        ),
    ]);

    let mut cfg = get_shell(&store, None).unwrap();
    cfg.layout = ShellLayout::Taskbar;
    set_shell(&store, &cfg, None, None).unwrap();
    let enabled = get_strv(&store, SCHEMA_SHELL, KEY_ENABLED_EXTENSIONS).unwrap();
    let disabled = get_strv(&store, SCHEMA_SHELL, KEY_DISABLED_EXTENSIONS).unwrap();
    assert!(enabled.iter().any(|e| e == EXT_DASH_TO_PANEL));
    assert!(disabled.iter().any(|e| e == EXT_DASH_TO_DOCK));

    cfg.layout = ShellLayout::PanelAndDock;
    set_shell(&store, &cfg, None, None).unwrap();
    let enabled = get_strv(&store, SCHEMA_SHELL, KEY_ENABLED_EXTENSIONS).unwrap();
    let disabled = get_strv(&store, SCHEMA_SHELL, KEY_DISABLED_EXTENSIONS).unwrap();
    assert!(enabled.iter().any(|e| e == EXT_DASH_TO_DOCK));
    assert!(!enabled.iter().any(|e| e == EXT_UBUNTU_DOCK));
    assert!(disabled.iter().any(|e| e == EXT_DASH_TO_PANEL));

    // Switching to Taskbar when both dock extensions are enabled disables both
    let both_store = MemorySettingsStore::with_entries([
        (SCHEMA_INTERFACE, KEY_COLOR_SCHEME, "'prefer-dark'"),
        (SCHEMA_INTERFACE, KEY_CLOCK_FORMAT, "'24h'"),
        (
            SCHEMA_SHELL,
            KEY_ENABLED_EXTENSIONS,
            "['dash-to-dock@micxgx.gmail.com', 'ubuntu-dock@ubuntu.com']",
        ),
        (SCHEMA_SHELL, KEY_DISABLED_EXTENSIONS, "[]"),
    ]);
    let mut both_cfg = get_shell(&both_store, None).unwrap();
    both_cfg.layout = ShellLayout::Taskbar;
    set_shell(&both_store, &both_cfg, None, None).unwrap();
    let enabled = get_strv(&both_store, SCHEMA_SHELL, KEY_ENABLED_EXTENSIONS).unwrap();
    let disabled = get_strv(&both_store, SCHEMA_SHELL, KEY_DISABLED_EXTENSIONS).unwrap();
    assert!(enabled.iter().any(|e| e == EXT_DASH_TO_PANEL));
    assert!(disabled.iter().any(|e| e == EXT_DASH_TO_DOCK));
    assert!(disabled.iter().any(|e| e == EXT_UBUNTU_DOCK));

    // Switching to PanelAndDock when no dock extension is present only disables dash-to-panel
    let none_store = MemorySettingsStore::with_entries([
        (SCHEMA_INTERFACE, KEY_COLOR_SCHEME, "'prefer-dark'"),
        (SCHEMA_INTERFACE, KEY_CLOCK_FORMAT, "'24h'"),
        (
            SCHEMA_SHELL,
            KEY_ENABLED_EXTENSIONS,
            "['dash-to-panel@jderose9.github.com']",
        ),
        (SCHEMA_SHELL, KEY_DISABLED_EXTENSIONS, "[]"),
    ]);
    let mut none_cfg = get_shell(&none_store, None).unwrap();
    none_cfg.layout = ShellLayout::PanelAndDock;
    set_shell(&none_store, &none_cfg, None, None).unwrap();
    let enabled = get_strv(&none_store, SCHEMA_SHELL, KEY_ENABLED_EXTENSIONS).unwrap();
    let disabled = get_strv(&none_store, SCHEMA_SHELL, KEY_DISABLED_EXTENSIONS).unwrap();
    assert!(disabled.iter().any(|e| e == EXT_DASH_TO_PANEL));
    assert!(!enabled.iter().any(|e| e == EXT_DASH_TO_DOCK));
    assert!(!enabled.iter().any(|e| e == EXT_UBUNTU_DOCK));
}

#[test]
fn shell_css_encodes_special_url_chars_and_validates_base_theme() {
    let style = ShellStyleConfig {
        enabled: true,
        base_theme: "Yaru-dark".to_string(),
        opacity: 0.85,
        corner_radius: 12,
    };
    let css = render_shell_css(
        &style,
        true,
        Some(Path::new("/tmp/my \"theme\")\n/gnome-shell.css")),
    );
    assert!(css.contains(
        "@import url(\"file:///tmp/my%20%22theme%22%29%0A/gnome-shell.css\");"
    ));

    let mut bad_cfg = ShellConfig::default();
    bad_cfg.style.base_theme = "../evil".to_string();
    assert!(validate_shell_config(&bad_cfg).is_err());

    bad_cfg.style.base_theme = "Yaru\nmalicious".to_string();
    assert!(validate_shell_config(&bad_cfg).is_err());
}
