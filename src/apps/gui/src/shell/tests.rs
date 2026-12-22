use super::view::build_shell_theme_options;

#[test]
fn build_shell_theme_options_selects_existing_theme() {
    let discovered = vec!["Yaru".to_string(), "Yaru-dark".to_string()];
    let (options, idx) = build_shell_theme_options(&discovered, "Yaru-dark");
    assert_eq!(
        options,
        vec![
            "Default (Adwaita)".to_string(),
            "Yaru".to_string(),
            "Yaru-dark".to_string()
        ]
    );
    assert_eq!(idx, 2);
}

#[test]
fn build_shell_theme_options_prepends_missing_current_theme() {
    let discovered = vec!["Yaru".to_string()];
    let (options, idx) = build_shell_theme_options(&discovered, "CustomShell");
    assert_eq!(
        options,
        vec![
            "Default (Adwaita)".to_string(),
            "CustomShell".to_string(),
            "Yaru".to_string()
        ]
    );
    assert_eq!(idx, 1);
}

#[test]
fn build_shell_theme_options_handles_empty_current_theme() {
    let discovered = vec!["Yaru".to_string()];
    let (options, idx) = build_shell_theme_options(&discovered, "");
    assert_eq!(
        options,
        vec!["Default (Adwaita)".to_string(), "Yaru".to_string()]
    );
    assert_eq!(idx, 0);
}
