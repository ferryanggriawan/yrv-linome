pub mod service;
pub mod types;

#[cfg(test)]
mod tests;

pub use service::{
    get_windows, reset_windows, set_attach_modal_dialogs, set_auto_raise, set_button_layout,
    set_center_new_windows, set_double_click_action, set_focus_mode, set_middle_click_action,
    set_resize_with_secondary_click, set_secondary_click_action, set_window_action_key,
    set_windows, update_button_layout, KEY_ACTION_DOUBLE_CLICK_TITLEBAR,
    KEY_ACTION_MIDDLE_CLICK_TITLEBAR,
    KEY_ACTION_RIGHT_CLICK_TITLEBAR, KEY_ATTACH_MODAL_DIALOGS, KEY_AUTO_RAISE, KEY_BUTTON_LAYOUT,
    KEY_CENTER_NEW_WINDOWS, KEY_FOCUS_MODE, KEY_MOUSE_BUTTON_MODIFIER,
    KEY_RESIZE_WITH_RIGHT_BUTTON, SCHEMA_MUTTER, SCHEMA_WM_PREFERENCES,
};
pub use types::{
    format_button_layout, parse_button_layout, ButtonPlacement, FocusMode, TitlebarAction,
    WindowActionKey, WindowsConfig,
};
