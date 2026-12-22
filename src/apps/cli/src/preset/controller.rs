use anyhow::Result;
use clap::Subcommand;
use linome_core::{LinomeService, SettingsStore};

use crate::output::print_json;

#[derive(Debug, Subcommand)]
pub enum PresetAction {
    List,
    Save { name: String },
    Apply { name: String },
    Delete { name: String },
}

pub fn run<S: SettingsStore>(
    action: PresetAction,
    service: &LinomeService<S>,
    json: bool,
) -> Result<()> {
    match action {
        PresetAction::List => {
            let presets = service.list_presets()?;
            if json {
                return print_json(&presets);
            }
            for preset in presets {
                println!("{preset}");
            }
            Ok(())
        }
        PresetAction::Save { name } => {
            let path = service.save_preset(&name)?;
            if json {
                return print_json(&serde_json::json!({
                    "name": name,
                    "path": path.to_string_lossy(),
                }));
            }
            println!("Saved preset '{name}' to {}", path.display());
            Ok(())
        }
        PresetAction::Apply { name } => {
            let backup_id = service.apply_preset(&name)?;
            if json {
                return print_json(&serde_json::json!({
                    "applied": name,
                    "backup_id": backup_id,
                }));
            }
            println!("Applied preset '{name}' (backup: {backup_id})");
            Ok(())
        }
        PresetAction::Delete { name } => {
            service.delete_preset(&name)?;
            if json {
                return print_json(&serde_json::json!({ "deleted": name }));
            }
            println!("Deleted preset '{name}'");
            Ok(())
        }
    }
}
