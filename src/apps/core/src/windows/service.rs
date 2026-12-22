use crate::backend::store::{get_bool, get_string, set_bool, set_string, SettingsStore};
use crate::error::Result;

use super::types::{
    format_button_layout, parse_button_layout, ButtonPlacement, FocusMode, TitlebarAction,
    WindowActionKey, WindowsConfig,
};

pub const SCHEMA_WM_PREFERENCES: &str = "org.gnome.desktop.wm.preferences";
pub const SCHEMA_MUTTER: &str = "org.gnome.mutter";

pub const KEY_ACTION_DOUBLE_CLICK_TITLEBAR: &str = "action-double-click-titlebar";
pub const KEY_ACTION_MIDDLE_CLICK_TITLEBAR: &str = "action-middle-click-titlebar";
pub const KEY_ACTION_RIGHT_CLICK_TITLEBAR: &str = "action-right-click-titlebar";
pub const KEY_BUTTON_LAYOUT: &str = "button-layout";
pub const KEY_MOUSE_BUTTON_MODIFIER: &str = "mouse-button-modifier";
pub const KEY_RESIZE_WITH_RIGHT_BUTTON: &str = "resize-with-right-button";
pub const KEY_FOCUS_MODE: &str = "focus-mode";
pub const KEY_AUTO_RAISE: &str = "auto-raise";

pub const KEY_ATTACH_MODAL_DIALOGS: &str = "attach-modal-dialogs";
pub const KEY_CENTER_NEW_WINDOWS: &str = "center-new-windows";

const ALL_WINDOW_KEYS: &[(&str, &str)] = &[
    (SCHEMA_WM_PREFERENCES, KEY_ACTION_DOUBLE_CLICK_TITLEBAR),
    (SCHEMA_WM_PREFERENCES, KEY_ACTION_MIDDLE_CLICK_TITLEBAR),
    (SCHEMA_WM_PREFERENCES, KEY_ACTION_RIGHT_CLICK_TITLEBAR),
    (SCHEMA_WM_PREFERENCES, KEY_BUTTON_LAYOUT),
    (SCHEMA_WM_PREFERENCES, KEY_MOUSE_BUTTON_MODIFIER),
    (SCHEMA_WM_PREFERENCES, KEY_RESIZE_WITH_RIGHT_BUTTON),
    (SCHEMA_WM_PREFERENCES, KEY_FOCUS_MODE),
    (SCHEMA_WM_PREFERENCES, KEY_AUTO_RAISE),
    (SCHEMA_MUTTER, KEY_ATTACH_MODAL_DIALOGS),
    (SCHEMA_MUTTER, KEY_CENTER_NEW_WINDOWS),
];

pub fn get_windows(store: &dyn SettingsStore) -> Result<WindowsConfig> {
    let double_click_raw = get_string(
        store,
        SCHEMA_WM_PREFERENCES,
        KEY_ACTION_DOUBLE_CLICK_TITLEBAR,
    )?;
    let middle_click_raw = get_string(
        store,
        SCHEMA_WM_PREFERENCES,
        KEY_ACTION_MIDDLE_CLICK_TITLEBAR,
    )?;
    let secondary_click_raw = get_string(
        store,
        SCHEMA_WM_PREFERENCES,
        KEY_ACTION_RIGHT_CLICK_TITLEBAR,
    )?;
    let button_layout_raw = get_string(store, SCHEMA_WM_PREFERENCES, KEY_BUTTON_LAYOUT)?;
    let (show_minimize_button, show_maximize_button, button_placement) =
        parse_button_layout(&button_layout_raw);

    let action_key_raw = get_string(store, SCHEMA_WM_PREFERENCES, KEY_MOUSE_BUTTON_MODIFIER)?;
    let resize_with_secondary_click =
        get_bool(store, SCHEMA_WM_PREFERENCES, KEY_RESIZE_WITH_RIGHT_BUTTON)?;
    let focus_mode_raw = get_string(store, SCHEMA_WM_PREFERENCES, KEY_FOCUS_MODE)?;
    let auto_raise = get_bool(store, SCHEMA_WM_PREFERENCES, KEY_AUTO_RAISE)?;

    let attach_modal_dialogs = get_bool(store, SCHEMA_MUTTER, KEY_ATTACH_MODAL_DIALOGS)?;
    let center_new_windows = get_bool(store, SCHEMA_MUTTER, KEY_CENTER_NEW_WINDOWS)?;

    Ok(WindowsConfig {
        double_click_action: TitlebarAction::from_gsettings(&double_click_raw),
        middle_click_action: TitlebarAction::from_gsettings(&middle_click_raw),
        secondary_click_action: TitlebarAction::from_gsettings(&secondary_click_raw),
        show_maximize_button,
        show_minimize_button,
        button_placement,
        attach_modal_dialogs,
        center_new_windows,
        action_key: WindowActionKey::from_gsettings(&action_key_raw),
        resize_with_secondary_click,
        focus_mode: focus_mode_raw.parse::<FocusMode>()?,
        auto_raise,
    })
}

pub fn set_double_click_action(store: &dyn SettingsStore, action: TitlebarAction) -> Result<()> {
    set_string(
        store,
        SCHEMA_WM_PREFERENCES,
        KEY_ACTION_DOUBLE_CLICK_TITLEBAR,
        action.as_str(),
    )
}

pub fn set_middle_click_action(store: &dyn SettingsStore, action: TitlebarAction) -> Result<()> {
    set_string(
        store,
        SCHEMA_WM_PREFERENCES,
        KEY_ACTION_MIDDLE_CLICK_TITLEBAR,
        action.as_str(),
    )
}

pub fn set_secondary_click_action(
    store: &dyn SettingsStore,
    action: TitlebarAction,
) -> Result<()> {
    set_string(
        store,
        SCHEMA_WM_PREFERENCES,
        KEY_ACTION_RIGHT_CLICK_TITLEBAR,
        action.as_str(),
    )
}

pub fn update_button_layout(
    store: &dyn SettingsStore,
    show_minimize: Option<bool>,
    show_maximize: Option<bool>,
    placement: Option<ButtonPlacement>,
) -> Result<()> {
    let current_layout = get_string(store, SCHEMA_WM_PREFERENCES, KEY_BUTTON_LAYOUT)?;
    let (cur_min, cur_max, cur_placement) = parse_button_layout(&current_layout);
    let next_layout = format_button_layout(
        &current_layout,
        show_minimize.unwrap_or(cur_min),
        show_maximize.unwrap_or(cur_max),
        placement.unwrap_or(cur_placement),
    );
    set_string(store, SCHEMA_WM_PREFERENCES, KEY_BUTTON_LAYOUT, &next_layout)
}

pub fn set_button_layout(
    store: &dyn SettingsStore,
    show_minimize: bool,
    show_maximize: bool,
    placement: ButtonPlacement,
) -> Result<()> {
    update_button_layout(store, Some(show_minimize), Some(show_maximize), Some(placement))
}

pub fn set_attach_modal_dialogs(store: &dyn SettingsStore, enabled: bool) -> Result<()> {
    set_bool(store, SCHEMA_MUTTER, KEY_ATTACH_MODAL_DIALOGS, enabled)
}

pub fn set_center_new_windows(store: &dyn SettingsStore, enabled: bool) -> Result<()> {
    set_bool(store, SCHEMA_MUTTER, KEY_CENTER_NEW_WINDOWS, enabled)
}

pub fn set_window_action_key(store: &dyn SettingsStore, key: WindowActionKey) -> Result<()> {
    set_string(
        store,
        SCHEMA_WM_PREFERENCES,
        KEY_MOUSE_BUTTON_MODIFIER,
        key.gsettings_value(),
    )
}

pub fn set_resize_with_secondary_click(store: &dyn SettingsStore, enabled: bool) -> Result<()> {
    set_bool(
        store,
        SCHEMA_WM_PREFERENCES,
        KEY_RESIZE_WITH_RIGHT_BUTTON,
        enabled,
    )
}

pub fn set_focus_mode(store: &dyn SettingsStore, mode: FocusMode) -> Result<()> {
    set_string(store, SCHEMA_WM_PREFERENCES, KEY_FOCUS_MODE, mode.as_str())
}

pub fn set_auto_raise(store: &dyn SettingsStore, enabled: bool) -> Result<()> {
    set_bool(store, SCHEMA_WM_PREFERENCES, KEY_AUTO_RAISE, enabled)
}

pub fn set_windows(store: &dyn SettingsStore, config: &WindowsConfig) -> Result<()> {
    set_double_click_action(store, config.double_click_action.clone())?;
    set_middle_click_action(store, config.middle_click_action.clone())?;
    set_secondary_click_action(store, config.secondary_click_action.clone())?;
    set_button_layout(
        store,
        config.show_minimize_button,
        config.show_maximize_button,
        config.button_placement,
    )?;
    set_window_action_key(store, config.action_key.clone())?;
    set_resize_with_secondary_click(store, config.resize_with_secondary_click)?;
    set_focus_mode(store, config.focus_mode)?;
    set_auto_raise(store, config.auto_raise)?;
    set_attach_modal_dialogs(store, config.attach_modal_dialogs)?;
    set_center_new_windows(store, config.center_new_windows)?;

    Ok(())
}

pub fn reset_windows(store: &dyn SettingsStore) -> Result<()> {
    for (schema, key) in ALL_WINDOW_KEYS {
        store.reset(schema, key)?;
    }
    Ok(())
}
