use std::collections::HashSet;
use std::path::PathBuf;

use linome_core::DesktopAppInfo;

use super::view::{app_icon_name, app_subtitle, filter_available_apps};

#[test]
fn subtitle_and_icon_fallbacks() {
    assert_eq!(app_subtitle(Some("  Runs now  "), "app --bg"), "Runs now");
    assert_eq!(app_subtitle(Some("   "), "app --bg"), "app --bg");
    assert_eq!(app_subtitle(None, "app --bg"), "app --bg");

    assert_eq!(app_icon_name(Some("firefox")), "firefox");
    assert_eq!(app_icon_name(None), "application-x-executable-symbolic");
    assert_eq!(app_icon_name(Some(" ")), "application-x-executable-symbolic");
}

#[test]
fn filter_available_excludes_existing_and_matches_query() {
    let apps = vec![
        DesktopAppInfo {
            id: "firefox.desktop".to_string(),
            name: "Firefox".to_string(),
            exec: "firefox".to_string(),
            comment: Some("Web Browser".to_string()),
            icon: None,
            path: PathBuf::from("/usr/share/applications/firefox.desktop"),
        },
        DesktopAppInfo {
            id: "slack.desktop".to_string(),
            name: "Slack".to_string(),
            exec: "slack".to_string(),
            comment: Some("Team Chat".to_string()),
            icon: None,
            path: PathBuf::from("/usr/share/applications/slack.desktop"),
        },
    ];
    let mut existing = HashSet::new();
    existing.insert("slack.desktop".to_string());

    let all = filter_available_apps(&apps, &existing, "");
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].id, "firefox.desktop");

    let by_comment = filter_available_apps(&apps, &existing, "browser");
    assert_eq!(by_comment.len(), 1);
    assert_eq!(by_comment[0].id, "firefox.desktop");

    let none = filter_available_apps(&apps, &existing, "slack");
    assert!(none.is_empty());
}
