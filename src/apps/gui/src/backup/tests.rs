use super::view::format_backups_subtitle;

#[test]
fn format_backups_subtitle_handles_empty_and_non_empty() {
    assert_eq!(format_backups_subtitle(&[]), "No backups available.");
    assert_eq!(
        format_backups_subtitle(&["20261223_010000_000".to_string(), "20261222_010000_000".to_string()]),
        "2 snapshot(s) — latest: 20261223_010000_000"
    );
}
