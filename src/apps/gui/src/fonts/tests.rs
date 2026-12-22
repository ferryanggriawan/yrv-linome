use super::view::parse_font_desc;

#[test]
fn parse_font_desc_handles_empty_and_whitespace() {
    assert!(parse_font_desc("").is_none());
    assert!(parse_font_desc("   \t  ").is_none());
}

#[test]
fn parse_font_desc_roundtrips_valid_pango_strings() {
    let regular = parse_font_desc("Noto Sans 10").unwrap();
    assert_eq!(regular.to_str(), "Noto Sans 10");

    let bold = parse_font_desc("Hack Bold 11").unwrap();
    assert_eq!(bold.to_str(), "Hack Bold 11");
}
