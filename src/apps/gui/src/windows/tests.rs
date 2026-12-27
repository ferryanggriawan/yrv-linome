use linome_core::{FocusMode, TitlebarAction, WindowActionKey};

use super::view::{
    build_action_key_options, build_titlebar_action_options, focus_mode_from_index,
    focus_mode_index,
};

#[test]
fn build_titlebar_action_options_handles_standard_and_custom() {
    for (i, action) in TitlebarAction::ALL.iter().enumerate() {
        let (opts, idx) = build_titlebar_action_options(action);
        assert_eq!(opts, TitlebarAction::ALL);
        assert_eq!(idx, i as u32);
    }

    let custom = TitlebarAction::Custom("toggle-shade".to_string());
    let (opts, idx) = build_titlebar_action_options(&custom);
    assert_eq!(opts.len(), TitlebarAction::ALL.len() + 1);
    assert_eq!(idx as usize, opts.len() - 1);
    assert_eq!(opts[idx as usize], custom);
    assert_eq!(opts[idx as usize].label(), "toggle-shade");
}

#[test]
fn build_action_key_options_handles_standard_and_custom() {
    for (i, key) in WindowActionKey::ALL.iter().enumerate() {
        let (opts, idx) = build_action_key_options(key);
        assert_eq!(opts, WindowActionKey::ALL);
        assert_eq!(idx, i as u32);
    }

    let custom = WindowActionKey::Custom("<Control>".to_string());
    let (opts, idx) = build_action_key_options(&custom);
    assert_eq!(opts.len(), WindowActionKey::ALL.len() + 1);
    assert_eq!(idx as usize, opts.len() - 1);
    assert_eq!(opts[idx as usize], custom);
    assert_eq!(opts[idx as usize].label(), "<Control>");
}

#[test]
fn focus_mode_index_round_trip() {
    for mode in FocusMode::ALL {
        let idx = focus_mode_index(*mode);
        assert_eq!(focus_mode_from_index(idx), *mode);
    }
    assert_eq!(focus_mode_from_index(999), FocusMode::Click);
}
