use std::fs;

use tempfile::TempDir;

use super::discovery::{list_cursor_themes_in, list_icon_themes_in};
use super::theme_files::{sync_appearance_theme_files, sync_cursor_theme_files, upsert_ini_key};
use super::{infer_theme_style, AccentColor, AppearanceConfig, ColorScheme};
use crate::service::LinomeService;
use crate::test_support::seed_store;

#[test]
fn infer_theme_style_maps_known_and_custom_themes() {
    assert_eq!(
        infer_theme_style("Yaru"),
        (Some(ColorScheme::Default), Some(AccentColor::Orange))
    );
    assert_eq!(
        infer_theme_style("Yaru-dark"),
        (Some(ColorScheme::PreferDark), Some(AccentColor::Orange))
    );
    assert_eq!(
        infer_theme_style("Yaru-blue-dark"),
        (Some(ColorScheme::PreferDark), Some(AccentColor::Blue))
    );
    assert_eq!(
        infer_theme_style("Yaru-prussiangreen"),
        (Some(ColorScheme::Default), Some(AccentColor::Teal))
    );
    assert_eq!(
        infer_theme_style("Yaru-magenta-dark"),
        (Some(ColorScheme::PreferDark), Some(AccentColor::Pink))
    );
    assert_eq!(
        infer_theme_style("Yaru-wartybrown"),
        (Some(ColorScheme::Default), Some(AccentColor::Brown))
    );
    assert_eq!(
        infer_theme_style("Adwaita-dark"),
        (Some(ColorScheme::PreferDark), Some(AccentColor::Blue))
    );
    assert_eq!(
        infer_theme_style("Breeze"),
        (Some(ColorScheme::Default), Some(AccentColor::Blue))
    );
    assert_eq!(
        infer_theme_style("Breeze-Dark"),
        (Some(ColorScheme::PreferDark), Some(AccentColor::Blue))
    );
    assert_eq!(infer_theme_style("Emacs"), (None, None));
    assert_eq!(
        infer_theme_style("MyCustom-dark"),
        (Some(ColorScheme::PreferDark), None)
    );
}

#[test]
fn list_cursor_and_icon_themes_filter_default_and_incomplete_cursors() {
    let tmp = TempDir::new().unwrap();
    let icons = tmp.path();

    // Valid cursor + icon theme
    fs::create_dir_all(icons.join("Yaru/cursors")).unwrap();
    fs::write(icons.join("Yaru/index.theme"), "[Icon Theme]\n").unwrap();

    // Legacy cursor dir without index.theme (should be excluded from cursors)
    fs::create_dir_all(icons.join("handhelds/cursors")).unwrap();

    // Fallback default dir with index.theme (should be excluded from both)
    fs::create_dir_all(icons.join("default/cursors")).unwrap();
    fs::write(
        icons.join("default/index.theme"),
        "[Icon Theme]\nInherits=Yaru\n",
    )
    .unwrap();

    // Pure icon theme without cursors/
    fs::create_dir_all(icons.join("Papirus")).unwrap();
    fs::write(icons.join("Papirus/index.theme"), "[Icon Theme]\n").unwrap();

    let dirs = vec![icons.to_path_buf()];
    assert_eq!(list_cursor_themes_in(&dirs), vec!["Yaru".to_string()]);
    assert_eq!(
        list_icon_themes_in(&dirs),
        vec!["Papirus".to_string(), "Yaru".to_string()]
    );
}

#[test]
fn upsert_ini_key_updates_existing_key_and_preserves_others() {
    let input = "\
[Settings]
gtk-theme-name=Breeze
gtk-cursor-theme-name=breeze_cursors
gtk-cursor-theme-size=24
";
    let out = upsert_ini_key(input, "Settings", "gtk-cursor-theme-name", "Yaru");
    assert_eq!(
        out,
        "\
[Settings]
gtk-theme-name=Breeze
gtk-cursor-theme-name=Yaru
gtk-cursor-theme-size=24
"
    );
}

#[test]
fn upsert_ini_key_inserts_missing_key_inside_section_before_next_section() {
    let input = "\
[Settings]
gtk-theme-name=Breeze

[Other]
foo=bar
";
    let out = upsert_ini_key(input, "Settings", "gtk-cursor-theme-name", "Adwaita");
    assert_eq!(
        out,
        "\
[Settings]
gtk-theme-name=Breeze
gtk-cursor-theme-name=Adwaita

[Other]
foo=bar
"
    );
}

#[test]
fn upsert_ini_key_creates_missing_section() {
    let out = upsert_ini_key("", "Icon Theme", "Inherits", "Yaru");
    assert_eq!(out, "[Icon Theme]\nInherits=Yaru\n");
}

#[test]
fn sync_cursor_and_appearance_theme_files_write_expected_configs() {
    let tmp = TempDir::new().unwrap();
    let home = tmp.path();

    sync_cursor_theme_files(home, "Yaru").unwrap();

    let gtk3 = fs::read_to_string(home.join(".config/gtk-3.0/settings.ini")).unwrap();
    let gtk4 = fs::read_to_string(home.join(".config/gtk-4.0/settings.ini")).unwrap();
    let default_icon = fs::read_to_string(home.join(".icons/default/index.theme")).unwrap();

    assert!(gtk3.contains("[Settings]\ngtk-cursor-theme-name=Yaru\n"));
    assert!(gtk4.contains("[Settings]\ngtk-cursor-theme-name=Yaru\n"));
    assert_eq!(default_icon, "[Icon Theme]\nInherits=Yaru\n");

    let cfg = AppearanceConfig {
        color_scheme: ColorScheme::PreferDark,
        accent_color: AccentColor::Blue,
        gtk_theme: "Adwaita-dark".to_string(),
        icon_theme: "Papirus-Dark".to_string(),
        cursor_theme: "Adwaita".to_string(),
    };
    sync_appearance_theme_files(home, &cfg).unwrap();

    let gtk3 = fs::read_to_string(home.join(".config/gtk-3.0/settings.ini")).unwrap();
    let gtk4 = fs::read_to_string(home.join(".config/gtk-4.0/settings.ini")).unwrap();
    let default_icon = fs::read_to_string(home.join(".icons/default/index.theme")).unwrap();

    assert!(gtk3.contains("gtk-cursor-theme-name=Adwaita\n"));
    assert!(gtk3.contains("gtk-theme-name=Adwaita-dark\n"));
    assert!(gtk3.contains("gtk-icon-theme-name=Papirus-Dark\n"));
    assert!(gtk4.contains("gtk-cursor-theme-name=Adwaita\n"));
    assert!(!gtk4.contains("gtk-theme-name="));
    assert!(gtk4.contains("gtk-icon-theme-name=Papirus-Dark\n"));
    assert_eq!(default_icon, "[Icon Theme]\nInherits=Adwaita\n");
}

#[test]
fn set_accent_color_updates_only_accent_key() {
    let tmp = TempDir::new().unwrap();
    let svc = LinomeService::with_dirs(
        seed_store(),
        tmp.path().join("presets"),
        tmp.path().join("backups"),
    );

    let before = svc.get_appearance().unwrap();
    assert_eq!(before.accent_color, AccentColor::Teal);

    svc.set_accent_color(AccentColor::Orange).unwrap();
    let after = svc.get_appearance().unwrap();
    assert_eq!(after.accent_color, AccentColor::Orange);
    assert_eq!(after.color_scheme, before.color_scheme);
    assert_eq!(after.gtk_theme, before.gtk_theme);
    assert_eq!(after.icon_theme, before.icon_theme);
    assert_eq!(after.cursor_theme, before.cursor_theme);
}

#[test]
fn set_individual_themes_update_only_target_keys() {
    let tmp = TempDir::new().unwrap();
    let svc = LinomeService::with_dirs(
        seed_store(),
        tmp.path().join("presets"),
        tmp.path().join("backups"),
    );

    let before = svc.get_appearance().unwrap();

    svc.set_gtk_theme("Adwaita-dark").unwrap();
    let after_gtk = svc.get_appearance().unwrap();
    assert_eq!(after_gtk.gtk_theme, "Adwaita-dark");
    assert_eq!(after_gtk.color_scheme, before.color_scheme);
    assert_eq!(after_gtk.accent_color, before.accent_color);
    assert_eq!(after_gtk.icon_theme, before.icon_theme);
    assert_eq!(after_gtk.cursor_theme, before.cursor_theme);

    svc.set_icon_theme("Papirus-Dark").unwrap();
    let after_icon = svc.get_appearance().unwrap();
    assert_eq!(after_icon.icon_theme, "Papirus-Dark");
    assert_eq!(after_icon.gtk_theme, "Adwaita-dark");
    assert_eq!(after_icon.color_scheme, before.color_scheme);
    assert_eq!(after_icon.accent_color, before.accent_color);
    assert_eq!(after_icon.cursor_theme, before.cursor_theme);

    svc.set_cursor_theme("Adwaita").unwrap();
    let after_cursor = svc.get_appearance().unwrap();
    assert_eq!(after_cursor.cursor_theme, "Adwaita");
    assert_eq!(after_cursor.gtk_theme, "Adwaita-dark");
    assert_eq!(after_cursor.icon_theme, "Papirus-Dark");
    assert_eq!(after_cursor.color_scheme, before.color_scheme);
    assert_eq!(after_cursor.accent_color, before.accent_color);
}

#[test]
fn set_themes_sync_config_files_when_sync_home_dir_is_set() {
    let tmp = TempDir::new().unwrap();
    let home = tmp.path().join("home");
    let svc = LinomeService::with_dirs(
        seed_store(),
        tmp.path().join("presets"),
        tmp.path().join("backups"),
    )
    .with_sync_home_dir(home.clone());

    svc.set_gtk_theme("Adwaita-dark").unwrap();
    svc.set_icon_theme("Papirus-Dark").unwrap();
    svc.set_cursor_theme("Yaru").unwrap();

    let gtk3 = fs::read_to_string(home.join(".config/gtk-3.0/settings.ini")).unwrap();
    let gtk4 = fs::read_to_string(home.join(".config/gtk-4.0/settings.ini")).unwrap();
    let default_icon = fs::read_to_string(home.join(".icons/default/index.theme")).unwrap();

    assert!(gtk3.contains("gtk-theme-name=Adwaita-dark\n"));
    assert!(gtk3.contains("gtk-icon-theme-name=Papirus-Dark\n"));
    assert!(gtk3.contains("gtk-cursor-theme-name=Yaru\n"));
    assert!(!gtk4.contains("gtk-theme-name="));
    assert!(gtk4.contains("gtk-icon-theme-name=Papirus-Dark\n"));
    assert!(gtk4.contains("gtk-cursor-theme-name=Yaru\n"));
    assert_eq!(default_icon, "[Icon Theme]\nInherits=Yaru\n");
}

#[test]
fn accent_color_metadata_is_valid() {
    for color in AccentColor::ALL {
        let label = color.label();
        assert!(!label.is_empty());
        assert!(label.chars().next().unwrap().is_ascii_uppercase());

        let hex = color.hex();
        assert_eq!(hex.len(), 7);
        assert!(hex.starts_with('#'));
        assert!(hex[1..].chars().all(|c| c.is_ascii_hexdigit()));
    }
}

#[test]
fn theme_name_validation_blocks_traversal_and_ini_injection() {
    use super::discovery::{is_safe_theme_name, resolve_shell_theme_css};
    use super::theme_files::sync_gtk_theme_files;

    assert!(is_safe_theme_name("Yaru-dark"));
    assert!(is_safe_theme_name("Adwaita"));

    for bad in [
        "",
        ".",
        "..",
        "../secret",
        "/etc/passwd",
        "foo\\bar",
        "Adwaita\ngtk-modules=evil",
        "Adwaita\r\n",
        "Adwaita\0",
    ] {
        assert!(!is_safe_theme_name(bad), "expected {bad:?} to be rejected");
        assert!(resolve_shell_theme_css(bad).is_none());
    }

    let tmp = TempDir::new().unwrap();
    assert!(sync_gtk_theme_files(tmp.path(), "Adwaita\ngtk-modules=evil").is_err());
    assert!(sync_gtk_theme_files(tmp.path(), "../evil").is_err());
}
