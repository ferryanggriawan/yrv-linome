use crate::backend::store::{get_string, SettingsStore};
use crate::snapshot::DesktopSnapshot;
use crate::test_support::seed_store;

use super::service::{
    get_windows, reset_windows, set_windows, KEY_ACTION_DOUBLE_CLICK_TITLEBAR, KEY_BUTTON_LAYOUT,
    KEY_MOUSE_BUTTON_MODIFIER, SCHEMA_MUTTER, SCHEMA_WM_PREFERENCES,
};
use super::types::{
    format_button_layout, parse_button_layout, ButtonPlacement, FocusMode, TitlebarAction,
    WindowActionKey, WindowsConfig,
};

#[test]
fn parse_and_format_button_layout_preserves_icon_token() {
    let raw = "icon:minimize,maximize,close";
    assert_eq!(
        parse_button_layout(raw),
        (true, true, ButtonPlacement::Right)
    );

    let left = format_button_layout(raw, true, true, ButtonPlacement::Left);
    assert_eq!(left, "close,minimize,maximize:icon");

    let back_right = format_button_layout(&left, true, true, ButtonPlacement::Right);
    assert_eq!(back_right, "icon:minimize,maximize,close");

    let no_min = format_button_layout(raw, false, true, ButtonPlacement::Right);
    assert_eq!(no_min, "icon:maximize,close");
}

#[test]
fn parse_and_format_button_layout_preserves_appmenu_token() {
    let raw = "appmenu:minimize,maximize,close";
    assert_eq!(
        parse_button_layout(raw),
        (true, true, ButtonPlacement::Right)
    );
    assert_eq!(
        format_button_layout(raw, false, false, ButtonPlacement::Left),
        "close:appmenu"
    );

    let grouped = ":appmenu,minimize,close";
    assert_eq!(
        format_button_layout(grouped, true, true, ButtonPlacement::Left),
        "close,minimize,maximize,appmenu:"
    );
    assert_eq!(
        format_button_layout("close,minimize,maximize,appmenu:", true, false, ButtonPlacement::Right),
        ":appmenu,minimize,close"
    );
}

#[test]
fn parse_and_format_minimal_and_empty_layouts() {
    assert_eq!(
        parse_button_layout(":close"),
        (false, false, ButtonPlacement::Right)
    );
    assert_eq!(
        parse_button_layout("close:"),
        (false, false, ButtonPlacement::Left)
    );
    assert_eq!(
        parse_button_layout(""),
        (false, false, ButtonPlacement::Right)
    );
    assert_eq!(
        format_button_layout("", true, true, ButtonPlacement::Right),
        ":minimize,maximize,close"
    );
    assert_eq!(
        format_button_layout("", false, false, ButtonPlacement::Left),
        "close:"
    );
}

#[test]
fn enum_conversions_and_legacy_fallbacks() {
    assert_eq!(
        TitlebarAction::from_gsettings("toggle-shade"),
        TitlebarAction::Custom("toggle-shade".to_string())
    );
    assert_eq!(
        TitlebarAction::from_gsettings("shade"),
        TitlebarAction::Custom("shade".to_string())
    );
    assert!("shade".parse::<TitlebarAction>().is_err());
    assert!("toggle-shade".parse::<TitlebarAction>().is_err());
    assert_eq!(
        TitlebarAction::from_gsettings("toggle-maximize"),
        TitlebarAction::ToggleMaximize
    );
    assert_eq!(
        TitlebarAction::from_gsettings(""),
        TitlebarAction::None
    );
    assert_eq!(
        "toggle-maximize-vertically"
            .parse::<TitlebarAction>()
            .unwrap(),
        TitlebarAction::ToggleMaximizeVertically
    );
    assert_eq!(
        WindowActionKey::from_gsettings(""),
        WindowActionKey::Disabled
    );
    assert_eq!(
        WindowActionKey::from_gsettings("disabled"),
        WindowActionKey::Disabled
    );
    assert_eq!(
        WindowActionKey::from_gsettings("<Alt>"),
        WindowActionKey::Alt
    );
    assert_eq!(
        WindowActionKey::from_gsettings("<Super>"),
        WindowActionKey::Super
    );
    assert_eq!(
        WindowActionKey::from_gsettings("alt"),
        WindowActionKey::Alt
    );
    assert_eq!(
        WindowActionKey::from_gsettings("super"),
        WindowActionKey::Super
    );
    assert_eq!(
        WindowActionKey::from_gsettings("<Control>"),
        WindowActionKey::Custom("<Control>".to_string())
    );
    assert_eq!(
        WindowActionKey::from_gsettings("<Meta>"),
        WindowActionKey::Custom("<Meta>".to_string())
    );
    assert!("<Control>".parse::<WindowActionKey>().is_err());
    assert!("bogus".parse::<WindowActionKey>().is_err());
    assert_eq!("alt".parse::<WindowActionKey>().unwrap(), WindowActionKey::Alt);
    assert_eq!(
        "<SUPER>".parse::<WindowActionKey>().unwrap(),
        WindowActionKey::Super
    );
    assert_eq!("sloppy".parse::<FocusMode>().unwrap(), FocusMode::Sloppy);
}

#[test]
fn get_set_reset_windows_on_memory_store() {
    let store = seed_store();
    let initial = get_windows(&store).unwrap();
    assert_eq!(initial.double_click_action, TitlebarAction::ToggleMaximize);
    assert_eq!(initial.middle_click_action, TitlebarAction::Lower);
    assert_eq!(initial.secondary_click_action, TitlebarAction::Menu);
    assert!(initial.show_minimize_button);
    assert!(initial.show_maximize_button);
    assert_eq!(initial.button_placement, ButtonPlacement::Right);
    assert!(initial.attach_modal_dialogs);
    assert!(!initial.center_new_windows);
    assert_eq!(initial.action_key, WindowActionKey::Super);
    assert!(!initial.resize_with_secondary_click);
    assert_eq!(initial.focus_mode, FocusMode::Click);
    assert!(!initial.auto_raise);

    let updated = WindowsConfig {
        double_click_action: TitlebarAction::Minimize,
        middle_click_action: TitlebarAction::None,
        secondary_click_action: TitlebarAction::Lower,
        show_maximize_button: true,
        show_minimize_button: false,
        button_placement: ButtonPlacement::Left,
        attach_modal_dialogs: false,
        center_new_windows: true,
        action_key: WindowActionKey::Alt,
        resize_with_secondary_click: true,
        focus_mode: FocusMode::Sloppy,
        auto_raise: true,
    };

    set_windows(&store, &updated).unwrap();
    assert_eq!(
        get_string(&store, SCHEMA_WM_PREFERENCES, KEY_BUTTON_LAYOUT).unwrap(),
        "close,maximize:icon"
    );
    assert_eq!(
        get_string(&store, SCHEMA_WM_PREFERENCES, KEY_MOUSE_BUTTON_MODIFIER).unwrap(),
        "<Alt>"
    );
    assert_eq!(get_windows(&store).unwrap(), updated);

    reset_windows(&store).unwrap();
    assert!(store
        .raw_get(SCHEMA_WM_PREFERENCES, KEY_ACTION_DOUBLE_CLICK_TITLEBAR)
        .is_none());
    assert!(store.raw_get(SCHEMA_MUTTER, "center-new-windows").is_none());
}

#[test]
fn snapshot_toml_round_trip_and_backward_compatibility() {
    let store = seed_store();
    let service = crate::LinomeService::with_dirs(
        store,
        std::path::PathBuf::from("/tmp/linome-test-presets-unused"),
        std::path::PathBuf::from("/tmp/linome-test-backups-unused"),
    );

    let snap = service.snapshot(Some("win-test".to_string())).unwrap();
    assert!(snap.windows.is_some());

    let toml_str = snap.to_toml().unwrap();
    assert!(toml_str.contains("[windows]"));

    let parsed = DesktopSnapshot::from_toml(&toml_str).unwrap();
    assert_eq!(parsed.windows, snap.windows);

    // Backward compatibility: snapshot TOML without [windows] parses cleanly.
    let without_windows = toml_str
        .split("[windows]")
        .next()
        .unwrap()
        .to_string();
    let legacy = DesktopSnapshot::from_toml(&without_windows).unwrap();
    assert_eq!(legacy.windows, None);
}

#[test]
fn per_key_setters_do_not_clobber_unrelated_or_custom_keys() {
    let store = seed_store();
    store
        .set(
            SCHEMA_WM_PREFERENCES,
            KEY_MOUSE_BUTTON_MODIFIER,
            "'<Control>'",
        )
        .unwrap();
    store
        .set(
            SCHEMA_WM_PREFERENCES,
            KEY_ACTION_DOUBLE_CLICK_TITLEBAR,
            "'toggle-shade'",
        )
        .unwrap();

    super::service::set_center_new_windows(&store, true).unwrap();

    assert_eq!(
        store.raw_get(SCHEMA_MUTTER, "center-new-windows").as_deref(),
        Some("true")
    );
    assert_eq!(
        store
            .raw_get(SCHEMA_WM_PREFERENCES, KEY_MOUSE_BUTTON_MODIFIER)
            .as_deref(),
        Some("'<Control>'")
    );
    assert_eq!(
        store
            .raw_get(SCHEMA_WM_PREFERENCES, KEY_ACTION_DOUBLE_CLICK_TITLEBAR)
            .as_deref(),
        Some("'toggle-shade'")
    );
}

#[test]
fn update_button_layout_only_reads_button_layout_key() {
    let store = crate::MemorySettingsStore::with_entries([(
        SCHEMA_WM_PREFERENCES,
        KEY_BUTTON_LAYOUT,
        "'icon:minimize,maximize,close'",
    )]);

    super::service::update_button_layout(&store, None, None, Some(ButtonPlacement::Left)).unwrap();
    assert_eq!(
        get_string(&store, SCHEMA_WM_PREFERENCES, KEY_BUTTON_LAYOUT).unwrap(),
        "close,minimize,maximize:icon"
    );

    super::service::update_button_layout(&store, Some(false), None, None).unwrap();
    assert_eq!(
        get_string(&store, SCHEMA_WM_PREFERENCES, KEY_BUTTON_LAYOUT).unwrap(),
        "close,maximize:icon"
    );
}

#[test]
fn update_button_layout_propagates_read_error() {
    let store = crate::MemorySettingsStore::new();
    let err = super::service::update_button_layout(&store, Some(true), None, None);
    assert!(err.is_err());
    assert!(store
        .raw_get(SCHEMA_WM_PREFERENCES, KEY_BUTTON_LAYOUT)
        .is_none());
}

#[test]
fn snapshot_round_trip_preserves_custom_action_key_and_titlebar_action() {
    let store = seed_store();
    store
        .set(
            SCHEMA_WM_PREFERENCES,
            KEY_MOUSE_BUTTON_MODIFIER,
            "'<Control>'",
        )
        .unwrap();
    store
        .set(
            SCHEMA_WM_PREFERENCES,
            KEY_ACTION_DOUBLE_CLICK_TITLEBAR,
            "'toggle-shade'",
        )
        .unwrap();

    let service = crate::LinomeService::with_dirs(
        store,
        std::path::PathBuf::from("/tmp/linome-test-custom-win-presets"),
        std::path::PathBuf::from("/tmp/linome-test-custom-win-backups"),
    );

    let snap = service.snapshot(Some("custom-win".to_string())).unwrap();
    let toml_str = snap.to_toml().unwrap();
    assert!(toml_str.contains("action_key = \"<Control>\""));
    assert!(toml_str.contains("double_click_action = \"toggle-shade\""));

    let parsed = DesktopSnapshot::from_toml(&toml_str).unwrap();
    let parsed_win = parsed.windows.as_ref().unwrap();
    assert_eq!(
        parsed_win.action_key,
        WindowActionKey::Custom("<Control>".to_string())
    );
    assert_eq!(
        parsed_win.double_click_action,
        TitlebarAction::Custom("toggle-shade".to_string())
    );

    service
        .set_window_action_key(WindowActionKey::Alt)
        .unwrap();
    service
        .set_window_double_click_action(TitlebarAction::Minimize)
        .unwrap();

    service.apply_snapshot(&parsed).unwrap();

    assert_eq!(
        service
            .store()
            .raw_get(SCHEMA_WM_PREFERENCES, KEY_MOUSE_BUTTON_MODIFIER)
            .as_deref(),
        Some("'<Control>'")
    );
    assert_eq!(
        service
            .store()
            .raw_get(SCHEMA_WM_PREFERENCES, KEY_ACTION_DOUBLE_CLICK_TITLEBAR)
            .as_deref(),
        Some("'toggle-shade'")
    );
}
