use clap::Parser;

use crate::backup::controller::BackupAction;
use crate::router::{Cli, Commands};

#[test]
fn parse_backup_list_and_restore() {
    let list = Cli::try_parse_from(["linome", "backup", "list"]).unwrap();
    assert!(matches!(
        list.command,
        Commands::Backup {
            action: BackupAction::List
        }
    ));

    let restore = Cli::try_parse_from(["linome", "backup", "restore", "snap-1"]).unwrap();
    assert!(matches!(
        restore.command,
        Commands::Backup {
            action: BackupAction::Restore { id }
        } if id == "snap-1"
    ));
}
