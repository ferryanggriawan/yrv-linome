use std::ffi::OsString;
use std::fs;
use std::path::PathBuf;

use tempfile::TempDir;

use super::service::{
    add_custom_startup_app, add_startup_app_by_id, application_dirs_from,
    discover_installed_apps_in, list_startup_apps, parse_desktop_entry, remove_startup_app,
    set_startup_app_enabled, upsert_desktop_entry_key, validate_desktop_id,
};
use super::types::CustomStartupRequest;

#[test]
fn parse_desktop_entry_ignores_localized_keys_and_other_sections() {
    let content = r#"[Desktop Entry]
Type=Application
Name=My App
Name[id]=Aplikasi Saya
Exec=/usr/bin/myapp --flag
Comment=Runs on login
Icon=my-app

[Desktop Action new-window]
Name=New Window
Exec=/usr/bin/myapp --new-window
"#;
    let parsed = parse_desktop_entry(content);
    assert_eq!(parsed.get("Name").map(String::as_str), Some("My App"));
    assert_eq!(
        parsed.get("Exec").map(String::as_str),
        Some("/usr/bin/myapp --flag")
    );
    assert_eq!(
        parsed.get("Comment").map(String::as_str),
        Some("Runs on login")
    );
    assert_eq!(parsed.get("Icon").map(String::as_str), Some("my-app"));
}

#[test]
fn upsert_desktop_entry_key_preserves_other_sections() {
    let content = "[Desktop Entry]\nType=Application\nName=Foo\nExec=foo\n\n[Desktop Action alt]\nName=Alt\n";
    let inserted = upsert_desktop_entry_key(content, "X-GNOME-Autostart-enabled", "false");
    assert!(inserted.contains("X-GNOME-Autostart-enabled=false\n\n[Desktop Action alt]"));
    let updated = upsert_desktop_entry_key(&inserted, "X-GNOME-Autostart-enabled", "true");
    assert!(updated.contains("X-GNOME-Autostart-enabled=true"));
    assert!(!updated.contains("X-GNOME-Autostart-enabled=false"));
}

#[test]
fn discover_filters_hidden_and_nodisplay_and_deduplicates() {
    let tmp = TempDir::new().unwrap();
    let dir1 = tmp.path().join("apps1");
    let dir2 = tmp.path().join("apps2");
    fs::create_dir_all(&dir1).unwrap();
    fs::create_dir_all(&dir2).unwrap();

    fs::write(
        dir1.join("alpha.desktop"),
        "[Desktop Entry]\nType=Application\nName=Alpha One\nExec=alpha1\n",
    )
    .unwrap();
    fs::write(
        dir2.join("alpha.desktop"),
        "[Desktop Entry]\nType=Application\nName=Alpha Two\nExec=alpha2\n",
    )
    .unwrap();
    fs::write(
        dir1.join("hidden.desktop"),
        "[Desktop Entry]\nType=Application\nName=Hidden\nExec=hid\nHidden=true\n",
    )
    .unwrap();
    fs::write(
        dir1.join("nodisplay.desktop"),
        "[Desktop Entry]\nType=Application\nName=NoDisp\nExec=nd\nNoDisplay=true\n",
    )
    .unwrap();

    let found = discover_installed_apps_in(&[dir1, dir2]);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].id, "alpha.desktop");
    assert_eq!(found[0].name, "Alpha One");
}

#[test]
fn add_toggle_and_remove_startup_apps() {
    let tmp = TempDir::new().unwrap();
    let apps_dir = tmp.path().join("applications");
    let autostart_dir = tmp.path().join("autostart");
    fs::create_dir_all(&apps_dir).unwrap();
    fs::write(
        apps_dir.join("demo.desktop"),
        "[Desktop Entry]\nType=Application\nName=Demo App\nExec=demo-bin\nComment=Demo\n",
    )
    .unwrap();

    let added = add_startup_app_by_id(&autostart_dir, &[apps_dir], "demo").unwrap();
    assert_eq!(added.id, "demo.desktop");
    assert!(added.enabled);

    let disabled = set_startup_app_enabled(&autostart_dir, "demo.desktop", false).unwrap();
    assert!(!disabled.enabled);

    // Simulate Hidden=true and verify enabling clears it.
    let raw = fs::read_to_string(&disabled.path).unwrap();
    let with_hidden = upsert_desktop_entry_key(&raw, "Hidden", "true");
    fs::write(&disabled.path, with_hidden).unwrap();

    let reenabled = set_startup_app_enabled(&autostart_dir, "demo", true).unwrap();
    assert!(reenabled.enabled);

    let list = list_startup_apps(&autostart_dir).unwrap();
    assert_eq!(list.len(), 1);
    assert!(list[0].enabled);

    let removed = remove_startup_app(&autostart_dir, "demo").unwrap();
    assert_eq!(removed, "demo.desktop");
    assert!(list_startup_apps(&autostart_dir).unwrap().is_empty());
}

#[test]
fn custom_startup_slug_collision_and_injection_guard() {
    let tmp = TempDir::new().unwrap();
    let autostart_dir = tmp.path().join("autostart");

    let first = add_custom_startup_app(
        &autostart_dir,
        &CustomStartupRequest {
            name: "My Script!".to_string(),
            exec: "/usr/bin/echo hello".to_string(),
            comment: Some("First".to_string()),
        },
    )
    .unwrap();
    assert_eq!(first.id, "my-script.desktop");

    let second = add_custom_startup_app(
        &autostart_dir,
        &CustomStartupRequest {
            name: "My Script!".to_string(),
            exec: "/usr/bin/echo world".to_string(),
            comment: None,
        },
    )
    .unwrap();
    assert_eq!(second.id, "my-script-2.desktop");

    let bad = add_custom_startup_app(
        &autostart_dir,
        &CustomStartupRequest {
            name: "Bad\nExec=evil".to_string(),
            exec: "ok".to_string(),
            comment: None,
        },
    );
    assert!(bad.is_err());

    assert!(validate_desktop_id("../evil.desktop").is_err());
    assert!(validate_desktop_id("sub/dir.desktop").is_err());
    assert!(validate_desktop_id("").is_err());
    assert!(validate_desktop_id(".desktop").is_err());
    assert!(validate_desktop_id(".").is_err());
    assert!(validate_desktop_id(".hidden.desktop").is_err());
}

#[test]
fn application_dirs_fallback_on_empty_or_relative_xdg_vars() {
    let home = Some(PathBuf::from("/home/tester"));

    let empty = application_dirs_from(
        home.clone(),
        Some(OsString::from("")),
        Some(OsString::from("")),
    );
    assert!(empty.contains(&PathBuf::from("/home/tester/.local/share/applications")));
    assert!(empty.contains(&PathBuf::from("/usr/local/share/applications")));
    assert!(empty.contains(&PathBuf::from("/usr/share/applications")));

    let relative = application_dirs_from(
        home,
        Some(OsString::from("relative/data")),
        Some(OsString::from("rel/one:rel/two")),
    );
    assert!(relative.contains(&PathBuf::from("/home/tester/.local/share/applications")));
    assert!(relative.contains(&PathBuf::from("/usr/local/share/applications")));
    assert!(relative.contains(&PathBuf::from("/usr/share/applications")));
}

#[test]
fn application_dirs_ignores_empty_or_relative_home() {
    for bad_home in [PathBuf::from(""), PathBuf::from("relative/home")] {
        let dirs = application_dirs_from(Some(bad_home), None, None);
        assert!(!dirs.is_empty());
        assert!(dirs.iter().all(|d| d.is_absolute()));
        assert!(!dirs.iter().any(|d| d.ends_with(".local/share/applications")));
        assert!(!dirs
            .iter()
            .any(|d| d.ends_with(".local/share/flatpak/exports/share/applications")));
    }
}

#[test]
fn discover_shadowing_hidden_and_nodisplay_overrides_lower_priority() {
    let tmp = TempDir::new().unwrap();
    let dir1 = tmp.path().join("user-apps");
    let dir2 = tmp.path().join("sys-apps");
    fs::create_dir_all(&dir1).unwrap();
    fs::create_dir_all(&dir2).unwrap();

    fs::write(
        dir1.join("hidden-app.desktop"),
        "[Desktop Entry]\nType=Application\nName=Hidden\nExec=h\nHidden=true\n",
    )
    .unwrap();
    fs::write(
        dir2.join("hidden-app.desktop"),
        "[Desktop Entry]\nType=Application\nName=Hidden Visible\nExec=h\n",
    )
    .unwrap();

    fs::write(
        dir1.join("nodisp-app.desktop"),
        "[Desktop Entry]\nType=Application\nName=NoDisp\nExec=n\nNoDisplay=true\n",
    )
    .unwrap();
    fs::write(
        dir2.join("nodisp-app.desktop"),
        "[Desktop Entry]\nType=Application\nName=NoDisp Visible\nExec=n\n",
    )
    .unwrap();

    fs::write(
        dir2.join("visible-app.desktop"),
        "[Desktop Entry]\nType=Application\nName=Visible\nExec=v\n",
    )
    .unwrap();

    let found = discover_installed_apps_in(&[dir1, dir2]);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].id, "visible-app.desktop");
}

#[test]
fn non_system_service_without_sync_home_dir_is_isolated() {
    let service = crate::LinomeService::with_dirs(
        crate::MemorySettingsStore::new(),
        PathBuf::from("/tmp/linome-test-isolated-presets"),
        PathBuf::from("/tmp/linome-test-isolated-backups"),
    );

    let err = service.list_startup_apps().unwrap_err();
    assert!(matches!(err, crate::LinomeError::Validation(_)));
    assert!(service.discover_installed_apps().is_empty());
}

#[test]
fn add_startup_app_by_id_honors_hidden_shadowing() {
    let tmp = TempDir::new().unwrap();
    let user_apps = tmp.path().join("user-apps");
    let sys_apps = tmp.path().join("sys-apps");
    let autostart = tmp.path().join("autostart");
    fs::create_dir_all(&user_apps).unwrap();
    fs::create_dir_all(&sys_apps).unwrap();

    fs::write(
        user_apps.join("masked.desktop"),
        "[Desktop Entry]\nType=Application\nName=Masked\nExec=masked\nHidden=true\n",
    )
    .unwrap();
    fs::write(
        sys_apps.join("masked.desktop"),
        "[Desktop Entry]\nType=Application\nName=Masked\nExec=masked\n",
    )
    .unwrap();

    let err = add_startup_app_by_id(&autostart, &[user_apps, sys_apps], "masked").unwrap_err();
    assert!(matches!(err, crate::LinomeError::NotFound(_)));
    assert!(!autostart.join("masked.desktop").exists());
}

#[test]
fn add_startup_app_validates_type_exec_and_allows_nodisplay() {
    let tmp = TempDir::new().unwrap();
    let apps = tmp.path().join("applications");
    let autostart = tmp.path().join("autostart");
    fs::create_dir_all(&apps).unwrap();

    fs::write(
        apps.join("link.desktop"),
        "[Desktop Entry]\nType=Link\nName=Web Link\nURL=https://example.com\n",
    )
    .unwrap();
    let err_link = add_startup_app_by_id(&autostart, std::slice::from_ref(&apps), "link.desktop")
        .unwrap_err();
    assert!(matches!(err_link, crate::LinomeError::Validation(_)));

    fs::write(
        apps.join("noexec.desktop"),
        "[Desktop Entry]\nType=Application\nName=No Exec\nExec=   \n",
    )
    .unwrap();
    let err_exec = add_startup_app_by_id(&autostart, std::slice::from_ref(&apps), "noexec.desktop")
        .unwrap_err();
    assert!(matches!(err_exec, crate::LinomeError::Validation(_)));

    fs::write(
        apps.join("nodisp.desktop"),
        "[Desktop Entry]\nType=Application\nName=No Display\nExec=/usr/bin/true\nNoDisplay=true\n",
    )
    .unwrap();
    let added = add_startup_app_by_id(&autostart, &[apps], "nodisp.desktop").unwrap();
    assert_eq!(added.id, "nodisp.desktop");
    assert!(added.enabled);
}

#[test]
fn add_startup_app_rejects_existing_autostart_entry() {
    let tmp = TempDir::new().unwrap();
    let apps = tmp.path().join("applications");
    let autostart = tmp.path().join("autostart");
    fs::create_dir_all(&apps).unwrap();
    fs::create_dir_all(&autostart).unwrap();

    fs::write(
        apps.join("demo.desktop"),
        "[Desktop Entry]\nType=Application\nName=Demo\nExec=/usr/bin/demo\n",
    )
    .unwrap();
    let custom_content =
        "[Desktop Entry]\nType=Application\nName=Demo Custom\nExec=/usr/bin/demo --custom\nX-GNOME-Autostart-enabled=false\n";
    let target = autostart.join("demo.desktop");
    fs::write(&target, custom_content).unwrap();

    let err = add_startup_app_by_id(&autostart, &[apps], "demo").unwrap_err();
    assert!(matches!(err, crate::LinomeError::Validation(_)));
    assert_eq!(fs::read_to_string(&target).unwrap(), custom_content);
}

#[test]
fn parse_and_upsert_handle_duplicate_keys_glib_style() {
    let content = r#"[Desktop Entry]
Type=Application
Name=Demo
Exec=/usr/bin/demo
Hidden=false
Hidden=true
X-GNOME-Autostart-enabled=true
X-GNOME-Autostart-enabled=false

[Desktop Action alt]
Name=Alt
Hidden=true
"#;
    let parsed = parse_desktop_entry(content);
    assert_eq!(parsed.get("Hidden").map(String::as_str), Some("true"));
    assert_eq!(
        parsed.get("X-GNOME-Autostart-enabled").map(String::as_str),
        Some("false")
    );

    let updated = upsert_desktop_entry_key(content, "X-GNOME-Autostart-enabled", "true");
    let entry_section = updated.split("[Desktop Action alt]").next().unwrap();
    let autostart_lines: Vec<&str> = entry_section
        .lines()
        .filter(|line| line.starts_with("X-GNOME-Autostart-enabled="))
        .collect();
    assert_eq!(autostart_lines, vec!["X-GNOME-Autostart-enabled=true"]);

    // Other sections are preserved untouched.
    assert!(updated.contains("[Desktop Action alt]\nName=Alt\nHidden=true"));
}

#[cfg(unix)]
#[test]
fn symlink_toggle_replaces_symlink_without_mutating_target() {
    use std::os::unix::fs::symlink;

    let tmp = TempDir::new().unwrap();
    let external_dir = tmp.path().join("external");
    let autostart_dir = tmp.path().join("autostart");
    fs::create_dir_all(&external_dir).unwrap();
    fs::create_dir_all(&autostart_dir).unwrap();

    let target_content =
        "[Desktop Entry]\nType=Application\nName=Linked\nExec=/usr/bin/linked\nX-GNOME-Autostart-enabled=true\n";
    let target_file = external_dir.join("linked.desktop");
    fs::write(&target_file, target_content).unwrap();

    let link_path = autostart_dir.join("linked.desktop");
    symlink(&target_file, &link_path).unwrap();

    let updated = set_startup_app_enabled(&autostart_dir, "linked.desktop", false).unwrap();
    assert!(!updated.enabled);
    assert!(!fs::symlink_metadata(&updated.path)
        .unwrap()
        .file_type()
        .is_symlink());
    assert_eq!(fs::read_to_string(&target_file).unwrap(), target_content);
}

#[cfg(unix)]
#[test]
fn broken_symlink_is_rejected_on_add_and_removable() {
    use std::os::unix::fs::symlink;

    let tmp = TempDir::new().unwrap();
    let apps_dir = tmp.path().join("applications");
    let autostart_dir = tmp.path().join("autostart");
    fs::create_dir_all(&apps_dir).unwrap();
    fs::create_dir_all(&autostart_dir).unwrap();

    fs::write(
        apps_dir.join("broken.desktop"),
        "[Desktop Entry]\nType=Application\nName=Broken\nExec=/usr/bin/broken\n",
    )
    .unwrap();

    let link_path = autostart_dir.join("broken.desktop");
    symlink(tmp.path().join("does-not-exist.desktop"), &link_path).unwrap();

    let err = add_startup_app_by_id(&autostart_dir, &[apps_dir], "broken").unwrap_err();
    assert!(matches!(err, crate::LinomeError::Validation(_)));

    let removed = remove_startup_app(&autostart_dir, "broken.desktop").unwrap();
    assert_eq!(removed, "broken.desktop");
    assert!(fs::symlink_metadata(&link_path).is_err());
}

#[test]
fn custom_startup_long_name_caps_slug_length() {
    let tmp = TempDir::new().unwrap();
    let autostart_dir = tmp.path().join("autostart");
    let long_name = "a".repeat(300);

    let app = add_custom_startup_app(
        &autostart_dir,
        &CustomStartupRequest {
            name: long_name,
            exec: "/usr/bin/true".to_string(),
            comment: None,
        },
    )
    .unwrap();
    assert!(app.id.ends_with(".desktop"));
    assert!(app.id.len() <= 64 + ".desktop".len());
}

#[cfg(unix)]
#[test]
fn custom_startup_does_not_overwrite_existing_symlink() {
    use std::os::unix::fs::symlink;

    let tmp = TempDir::new().unwrap();
    let external_dir = tmp.path().join("external");
    let autostart_dir = tmp.path().join("autostart");
    fs::create_dir_all(&external_dir).unwrap();
    fs::create_dir_all(&autostart_dir).unwrap();

    let sentinel =
        "[Desktop Entry]\nType=Application\nName=Existing\nExec=/usr/bin/existing\n";
    let target_file = external_dir.join("target.desktop");
    fs::write(&target_file, sentinel).unwrap();

    let link_path = autostart_dir.join("my-script.desktop");
    symlink(&target_file, &link_path).unwrap();

    let created = add_custom_startup_app(
        &autostart_dir,
        &CustomStartupRequest {
            name: "My Script".to_string(),
            exec: "/usr/bin/true".to_string(),
            comment: None,
        },
    )
    .unwrap();
    assert_eq!(created.id, "my-script-2.desktop");
    assert!(fs::symlink_metadata(&link_path)
        .unwrap()
        .file_type()
        .is_symlink());
    assert_eq!(fs::read_to_string(&target_file).unwrap(), sentinel);
}

#[test]
fn discover_and_add_supports_xdg_vendor_subdirectories() {
    let tmp = TempDir::new().unwrap();
    let dir1 = tmp.path().join("user-apps");
    let dir2 = tmp.path().join("sys-apps");
    let autostart = tmp.path().join("autostart");

    let dir1_nested = dir1.join("vendor/sub");
    let dir2_nested = dir2.join("vendor/sub");
    fs::create_dir_all(&dir1_nested).unwrap();
    fs::create_dir_all(&dir2_nested).unwrap();

    fs::write(
        dir1_nested.join("nested.desktop"),
        "[Desktop Entry]\nType=Application\nName=Nested User\nExec=/usr/bin/nested-user\n",
    )
    .unwrap();
    fs::write(
        dir2_nested.join("nested.desktop"),
        "[Desktop Entry]\nType=Application\nName=Nested Sys\nExec=/usr/bin/nested-sys\n",
    )
    .unwrap();

    let found = discover_installed_apps_in(&[dir1.clone(), dir2.clone()]);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].id, "vendor-sub-nested.desktop");
    assert_eq!(found[0].name, "Nested User");

    let added =
        add_startup_app_by_id(&autostart, &[dir1.clone(), dir2.clone()], "vendor-sub-nested")
            .unwrap();
    assert_eq!(added.id, "vendor-sub-nested.desktop");
    assert_eq!(added.name, "Nested User");
    assert!(autostart.join("vendor-sub-nested.desktop").is_file());

    // Hidden=true in higher-priority dir shadows lower-priority dir.
    fs::write(
        dir1_nested.join("nested.desktop"),
        "[Desktop Entry]\nType=Application\nName=Nested User\nExec=/usr/bin/nested-user\nHidden=true\n",
    )
    .unwrap();
    let found_after_hide = discover_installed_apps_in(&[dir1.clone(), dir2.clone()]);
    assert!(found_after_hide.is_empty());

    let autostart2 = tmp.path().join("autostart2");
    let err = add_startup_app_by_id(&autostart2, &[dir1, dir2], "vendor-sub-nested").unwrap_err();
    assert!(matches!(err, crate::LinomeError::NotFound(_)));
    assert!(!autostart2.join("vendor-sub-nested.desktop").exists());
}

#[cfg(unix)]
#[test]
fn discover_handles_symlink_directory_cycle() {
    use std::os::unix::fs::symlink;

    let tmp = TempDir::new().unwrap();
    let apps_dir = tmp.path().join("apps");
    let sub_dir = apps_dir.join("sub");
    fs::create_dir_all(&sub_dir).unwrap();

    fs::write(
        sub_dir.join("real.desktop"),
        "[Desktop Entry]\nType=Application\nName=Real App\nExec=/usr/bin/real\n",
    )
    .unwrap();
    symlink(&apps_dir, sub_dir.join("loop")).unwrap();

    let found = discover_installed_apps_in(&[apps_dir]);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].id, "sub-real.desktop");
}
