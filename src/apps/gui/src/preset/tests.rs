use super::view::format_presets_subtitle;

#[test]
fn format_presets_subtitle_handles_empty_and_non_empty() {
    assert_eq!(format_presets_subtitle(&[]), "No presets saved yet.");
    assert_eq!(
        format_presets_subtitle(&["dark".to_string(), "light".to_string()]),
        "dark, light"
    );
}
