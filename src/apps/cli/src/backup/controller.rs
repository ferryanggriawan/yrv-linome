use anyhow::Result;
use clap::Subcommand;
use linome_core::{LinomeService, SettingsStore};

use crate::output::print_json;

#[derive(Debug, Subcommand)]
pub enum BackupAction {
    List,
    Create,
    Restore { id: String },
}

pub fn run<S: SettingsStore>(
    action: BackupAction,
    service: &LinomeService<S>,
    json: bool,
) -> Result<()> {
    match action {
        BackupAction::List => {
            let backups = service.list_backups()?;
            if json {
                return print_json(&backups);
            }
            for id in backups {
                println!("{id}");
            }
            Ok(())
        }
        BackupAction::Create => {
            let id = service.create_backup()?;
            if json {
                return print_json(&serde_json::json!({ "backup_id": id }));
            }
            println!("Created backup '{id}'");
            Ok(())
        }
        BackupAction::Restore { id } => {
            let snapshot = service.restore_backup(&id)?;
            if json {
                return print_json(&snapshot);
            }
            println!("Restored backup '{id}'");
            Ok(())
        }
    }
}
