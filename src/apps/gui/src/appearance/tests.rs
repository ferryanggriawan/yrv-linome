use super::view::build_theme_options;

#[test]
fn build_theme_options_selects_existing_theme() {
    let discovered = vec![
        "Adwaita".to_string(),
        "Papirus".to_string(),
        "Yaru".to_string(),
    ];
    let (options, idx) = build_theme_options(&discovered, "Papirus");
    assert_eq!(options, discovered);
    assert_eq!(idx, 1);
}

#[test]
fn build_theme_options_prepends_missing_current_theme() {
    let discovered = vec!["Adwaita".to_string(), "Yaru".to_string()];
    let (options, idx) = build_theme_options(&discovered, "CustomTheme");
    assert_eq!(
        options,
        vec![
            "CustomTheme".to_string(),
            "Adwaita".to_string(),
            "Yaru".to_string()
        ]
    );
    assert_eq!(idx, 0);
}

#[test]
fn build_theme_options_handles_empty_current_theme() {
    let discovered = vec!["Adwaita".to_string(), "Yaru".to_string()];
    let (options, idx) = build_theme_options(&discovered, "");
    assert_eq!(options, discovered);
    assert_eq!(idx, gtk4::INVALID_LIST_POSITION);
}
