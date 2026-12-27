use std::path::PathBuf;

use clap::Parser;
use linome_core::windows::{
    KEY_ACTION_DOUBLE_CLICK_TITLEBAR, KEY_ACTION_MIDDLE_CLICK_TITLEBAR,
    KEY_ACTION_RIGHT_CLICK_TITLEBAR, KEY_ATTACH_MODAL_DIALOGS, KEY_AUTO_RAISE, KEY_BUTTON_LAYOUT,
    KEY_CENTER_NEW_WINDOWS, KEY_FOCUS_MODE, KEY_MOUSE_BUTTON_MODIFIER,
    KEY_RESIZE_WITH_RIGHT_BUTTON, SCHEMA_MUTTER, SCHEMA_WM_PREFERENCES,
};
use linome_core::{
    ButtonPlacement, FocusMode, LinomeService, MemorySettingsStore, TitlebarAction,
    WindowActionKey,
};

use crate::router::{Cli, Commands};

use super::controller::{self, WindowsAction};

fn test_service() -> LinomeService<MemorySettingsStore> {
    let store = MemorySettingsStore::with_entries([
        (
            SCHEMA_WM_PREFERENCES,
            KEY_ACTION_DOUBLE_CLICK_TITLEBAR,
            "'toggle-maximize'",
        ),
        (
            SCHEMA_WM_PREFERENCES,
            KEY_ACTION_MIDDLE_CLICK_TITLEBAR,
            "'lower'",
        ),
        (
            SCHEMA_WM_PREFERENCES,
            KEY_ACTION_RIGHT_CLICK_TITLEBAR,
            "'menu'",
        ),
        (
            SCHEMA_WM_PREFERENCES,
            KEY_BUTTON_LAYOUT,
            "'icon:minimize,maximize,close'",
        ),
        (
            SCHEMA_WM_PREFERENCES,
            KEY_MOUSE_BUTTON_MODIFIER,
            "'<Super>'",
        ),
        (SCHEMA_WM_PREFERENCES, KEY_RESIZE_WITH_RIGHT_BUTTON, "false"),
        (SCHEMA_WM_PREFERENCES, KEY_FOCUS_MODE, "'click'"),
        (SCHEMA_WM_PREFERENCES, KEY_AUTO_RAISE, "false"),
        (SCHEMA_MUTTER, KEY_ATTACH_MODAL_DIALOGS, "true"),
        (SCHEMA_MUTTER, KEY_CENTER_NEW_WINDOWS, "false"),
    ]);
    LinomeService::with_dirs(
        store,
        PathBuf::from("/tmp/linome-cli-win-presets"),
        PathBuf::from("/tmp/linome-cli-win-backups"),
    )
}

#[test]
fn windows_get_set_and_reset() {
    let service = test_service();
    controller::run(WindowsAction::Get, &service, false).unwrap();
    controller::run(WindowsAction::Get, &service, true).unwrap();

    controller::run(
        WindowsAction::Set {
            double_click: Some("minimize".to_string()),
            middle_click: None,
            secondary_click: None,
            maximize_button: Some(false),
            minimize_button: Some(true),
            placement: Some("left".to_string()),
            attach_modal_dialogs: Some(false),
            center_new_windows: Some(true),
            action_key: Some("alt".to_string()),
            resize_with_secondary_click: Some(true),
            focus_mode: Some("sloppy".to_string()),
            auto_raise: Some(true),
        },
        &service,
        false,
    )
    .unwrap();

    let updated = service.get_windows().unwrap();
    assert_eq!(updated.double_click_action, TitlebarAction::Minimize);
    assert_eq!(updated.middle_click_action, TitlebarAction::Lower);
    assert!(!updated.show_maximize_button);
    assert!(updated.show_minimize_button);
    assert_eq!(updated.button_placement, ButtonPlacement::Left);
    assert!(!updated.attach_modal_dialogs);
    assert!(updated.center_new_windows);
    assert_eq!(updated.action_key, WindowActionKey::Alt);
    assert!(updated.resize_with_secondary_click);
    assert_eq!(updated.focus_mode, FocusMode::Sloppy);
    assert!(updated.auto_raise);

    controller::run(WindowsAction::Reset, &service, false).unwrap();
    assert!(service
        .store()
        .raw_get(SCHEMA_WM_PREFERENCES, KEY_ACTION_DOUBLE_CLICK_TITLEBAR)
        .is_none());
}

#[test]
fn parse_windows_cli_commands() {
    let get = Cli::try_parse_from(["linome", "windows", "get"]).unwrap();
    assert!(matches!(
        get.command,
        Commands::Windows {
            action: WindowsAction::Get
        }
    ));

    let set = Cli::try_parse_from([
        "linome",
        "windows",
        "set",
        "--placement",
        "left",
        "--minimize-button",
        "true",
        "--center-new-windows",
        "true",
        "--focus-mode",
        "sloppy",
        "--action-key",
        "alt",
    ])
    .unwrap();
    match set.command {
        Commands::Windows {
            action:
                WindowsAction::Set {
                    placement,
                    minimize_button,
                    center_new_windows,
                    focus_mode,
                    action_key,
                    ..
                },
        } => {
            assert_eq!(placement.as_deref(), Some("left"));
            assert_eq!(minimize_button, Some(true));
            assert_eq!(center_new_windows, Some(true));
            assert_eq!(focus_mode.as_deref(), Some("sloppy"));
            assert_eq!(action_key.as_deref(), Some("alt"));
        }
        _ => panic!("unexpected command"),
    }

    let reset = Cli::try_parse_from(["linome", "windows", "reset"]).unwrap();
    assert!(matches!(
        reset.command,
        Commands::Windows {
            action: WindowsAction::Reset
        }
    ));
}

#[test]
fn windows_set_rejects_invalid_enum_values() {
    let service = test_service();
    let bad_placement = controller::run(
        WindowsAction::Set {
            double_click: None,
            middle_click: None,
            secondary_click: None,
            maximize_button: None,
            minimize_button: None,
            placement: Some("center".to_string()),
            attach_modal_dialogs: None,
            center_new_windows: None,
            action_key: None,
            resize_with_secondary_click: None,
            focus_mode: None,
            auto_raise: None,
        },
        &service,
        false,
    );
    assert!(bad_placement.is_err());

    let bad_focus = controller::run(
        WindowsAction::Set {
            double_click: None,
            middle_click: None,
            secondary_click: None,
            maximize_button: None,
            minimize_button: None,
            placement: None,
            attach_modal_dialogs: None,
            center_new_windows: None,
            action_key: None,
            resize_with_secondary_click: None,
            focus_mode: Some("invalid".to_string()),
            auto_raise: None,
        },
        &service,
        false,
    );
    assert!(bad_focus.is_err());

    let bad_action_key = controller::run(
        WindowsAction::Set {
            double_click: None,
            middle_click: None,
            secondary_click: None,
            maximize_button: None,
            minimize_button: None,
            placement: None,
            attach_modal_dialogs: None,
            center_new_windows: None,
            action_key: Some("ctrl".to_string()),
            resize_with_secondary_click: None,
            focus_mode: None,
            auto_raise: None,
        },
        &service,
        false,
    );
    assert!(bad_action_key.is_err());
}

#[test]
fn windows_set_partial_preserves_custom_action_key() {
    use linome_core::SettingsStore;

    let service = test_service();
    service
        .store()
        .set(
            SCHEMA_WM_PREFERENCES,
            KEY_MOUSE_BUTTON_MODIFIER,
            "'<Control>'",
        )
        .unwrap();

    controller::run(
        WindowsAction::Set {
            double_click: None,
            middle_click: None,
            secondary_click: None,
            maximize_button: None,
            minimize_button: None,
            placement: None,
            attach_modal_dialogs: None,
            center_new_windows: Some(true),
            action_key: None,
            resize_with_secondary_click: None,
            focus_mode: None,
            auto_raise: None,
        },
        &service,
        false,
    )
    .unwrap();

    assert_eq!(
        service
            .store()
            .raw_get(SCHEMA_MUTTER, KEY_CENTER_NEW_WINDOWS)
            .as_deref(),
        Some("true")
    );
    assert_eq!(
        service
            .store()
            .raw_get(SCHEMA_WM_PREFERENCES, KEY_MOUSE_BUTTON_MODIFIER)
            .as_deref(),
        Some("'<Control>'")
    );
}

#[test]
fn windows_set_button_layout_partial_without_other_keys() {
    let store = MemorySettingsStore::with_entries([(
        SCHEMA_WM_PREFERENCES,
        KEY_BUTTON_LAYOUT,
        "'icon:minimize,maximize,close'",
    )]);
    let service = LinomeService::with_dirs(
        store,
        PathBuf::from("/tmp/linome-cli-win-presets"),
        PathBuf::from("/tmp/linome-cli-win-backups"),
    );

    controller::run(
        WindowsAction::Set {
            double_click: None,
            middle_click: None,
            secondary_click: None,
            maximize_button: None,
            minimize_button: None,
            placement: Some("left".to_string()),
            attach_modal_dialogs: None,
            center_new_windows: None,
            action_key: None,
            resize_with_secondary_click: None,
            focus_mode: None,
            auto_raise: None,
        },
        &service,
        false,
    )
    .unwrap();

    assert_eq!(
        service
            .store()
            .raw_get(SCHEMA_WM_PREFERENCES, KEY_BUTTON_LAYOUT)
            .as_deref(),
        Some("'close,minimize,maximize:icon'")
    );

    // JSON mode falls back cleanly when unrelated window keys are missing.
    controller::run(
        WindowsAction::Set {
            double_click: None,
            middle_click: None,
            secondary_click: None,
            maximize_button: None,
            minimize_button: None,
            placement: Some("right".to_string()),
            attach_modal_dialogs: None,
            center_new_windows: None,
            action_key: None,
            resize_with_secondary_click: None,
            focus_mode: None,
            auto_raise: None,
        },
        &service,
        true,
    )
    .unwrap();

    assert_eq!(
        service
            .store()
            .raw_get(SCHEMA_WM_PREFERENCES, KEY_BUTTON_LAYOUT)
            .as_deref(),
        Some("'icon:minimize,maximize,close'")
    );
}

#[test]
fn windows_set_rejects_empty_flags() {
    let service = test_service();
    let err = controller::run(
        WindowsAction::Set {
            double_click: None,
            middle_click: None,
            secondary_click: None,
            maximize_button: None,
            minimize_button: None,
            placement: None,
            attach_modal_dialogs: None,
            center_new_windows: None,
            action_key: None,
            resize_with_secondary_click: None,
            focus_mode: None,
            auto_raise: None,
        },
        &service,
        false,
    );
    assert!(err.is_err());
}
