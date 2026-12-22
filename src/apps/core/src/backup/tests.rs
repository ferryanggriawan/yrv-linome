use tempfile::TempDir;

use super::DEFAULT_MAX_BACKUPS;
use crate::service::LinomeService;
use crate::test_support::seed_store;

#[test]
fn backup_pruning_keeps_newest_limit() {
    let tmp = TempDir::new().unwrap();
    let svc = LinomeService::with_dirs(
        seed_store(),
        tmp.path().join("presets"),
        tmp.path().join("backups"),
    );

    for _ in 0..23 {
        svc.create_backup().unwrap();
    }
    assert_eq!(svc.list_backups().unwrap().len(), DEFAULT_MAX_BACKUPS);
}
