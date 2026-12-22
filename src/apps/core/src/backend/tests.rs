use super::{quote_gvariant_string, unquote_gvariant_string};

#[test]
fn gvariant_quote_and_unquote_roundtrip() {
    assert_eq!(quote_gvariant_string("Yaru"), "'Yaru'");
    assert_eq!(unquote_gvariant_string("'Yaru'\n"), "Yaru");
    let complex = "it's a \\test\\ path";
    assert_eq!(
        unquote_gvariant_string(&quote_gvariant_string(complex)),
        complex
    );
}
