use tempfile::TempDir;

use super::NotificationsConfig;
use crate::service::LinomeService;
use crate::test_support::seed_store;

#[test]
fn get_and_set_notifications_roundtrip() {
    let tmp = TempDir::new().unwrap();
    let svc = LinomeService::with_dirs(
        seed_store(),
        tmp.path().join("presets"),
        tmp.path().join("backups"),
    );

    let initial = svc.get_notifications().unwrap();
    assert!(initial.show_banners);
    assert!(initial.show_in_lock_screen);

    let updated = NotificationsConfig {
        show_banners: false,
        show_in_lock_screen: false,
    };
    svc.set_notifications(&updated).unwrap();
    assert_eq!(svc.get_notifications().unwrap(), updated);
}
