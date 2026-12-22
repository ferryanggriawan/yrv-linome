use tempfile::TempDir;

use crate::appearance::{AccentColor, ColorScheme};
use crate::service::LinomeService;
use crate::shell::ShellConfig;
use crate::snapshot::{validate_id, DesktopSnapshot};
use crate::test_support::seed_store;

#[test]
fn preset_save_apply_auto_backup_and_restore() {
    let tmp = TempDir::new().unwrap();
    let svc = LinomeService::with_dirs(
        seed_store(),
        tmp.path().join("presets"),
        tmp.path().join("backups"),
    );

    let original = svc.snapshot(None).unwrap();
    svc.save_preset("light-default").unwrap();
    assert_eq!(svc.list_presets().unwrap(), vec!["light-default"]);

    // Change desktop settings to a dark setup
    let mut appearance = svc.get_appearance().unwrap();
    appearance.color_scheme = ColorScheme::PreferDark;
    appearance.accent_color = AccentColor::Purple;
    svc.set_appearance(&appearance).unwrap();

    let mut notifs = svc.get_notifications().unwrap();
    notifs.show_banners = false;
    svc.set_notifications(&notifs).unwrap();

    // Apply saved light preset -> should auto-backup dark setup first
    let backup_id = svc.apply_preset("light-default").unwrap();
    assert_eq!(
        svc.get_appearance().unwrap().color_scheme,
        original.appearance.color_scheme
    );
    assert!(svc.get_notifications().unwrap().show_banners);

    // Restore auto-backup -> should return to dark setup
    svc.restore_backup(&backup_id).unwrap();
    assert_eq!(
        svc.get_appearance().unwrap().color_scheme,
        ColorScheme::PreferDark
    );
    assert_eq!(
        svc.get_appearance().unwrap().accent_color,
        AccentColor::Purple
    );
    assert!(!svc.get_notifications().unwrap().show_banners);

    svc.delete_preset("light-default").unwrap();
    assert!(svc.list_presets().unwrap().is_empty());
}

#[test]
fn validate_id_rejects_path_traversal() {
    assert!(validate_id("my-preset_01").is_ok());
    assert!(validate_id("../evil").is_err());
    assert!(validate_id("a/b").is_err());
    assert!(validate_id("").is_err());
}

#[test]
fn desktop_snapshot_toml_is_backwards_compatible_without_shell() {
    let legacy_toml = r#"
created_at = "2026-01-01T00:00:00Z"

[wallpaper]
picture_uri = "file:///tmp/light.jpg"
picture_uri_dark = "file:///tmp/dark.jpg"
picture_options = "zoom"

[appearance]
color_scheme = "prefer-dark"
accent_color = "teal"
gtk_theme = "Yaru-dark"
icon_theme = "Yaru"
cursor_theme = "Yaru"

[fonts]
interface_font = "Ubuntu 11"
document_font = "Sans 11"
monospace_font = "Ubuntu Mono 13"
text_scaling_factor = 1.0

[notifications]
show_banners = true
show_in_lock_screen = false
"#;
    let parsed = DesktopSnapshot::from_toml(legacy_toml).unwrap();
    assert!(parsed.shell.is_none());

    let with_shell = parsed.clone().with_shell(ShellConfig::default());
    let encoded = with_shell.to_toml().unwrap();
    assert!(encoded.contains("[shell]"));
    let decoded = DesktopSnapshot::from_toml(&encoded).unwrap();
    assert_eq!(decoded.shell, Some(ShellConfig::default()));
}
