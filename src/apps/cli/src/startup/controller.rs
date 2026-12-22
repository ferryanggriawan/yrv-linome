use std::collections::HashSet;

use anyhow::Result;
use clap::Subcommand;
use linome_core::{CustomStartupRequest, LinomeService, SettingsStore};

use crate::output::print_json;

#[derive(Debug, Subcommand)]
pub enum StartupAction {
    /// List user startup applications (~/.config/autostart)
    List,

    /// List installed applications that can be added to startup
    Available {
        /// Filter applications by name, ID, or comment
        #[arg(long)]
        search: Option<String>,
    },

    /// Add an installed application to startup by desktop ID
    Add {
        /// Desktop entry ID (with or without .desktop suffix)
        id: String,
    },

    /// Add a custom command as a startup application
    AddCustom {
        #[arg(long)]
        name: String,
        #[arg(long)]
        exec: String,
        #[arg(long)]
        comment: Option<String>,
    },

    /// Enable a startup application
    Enable {
        id: String,
    },

    /// Disable a startup application without removing its .desktop file
    Disable {
        id: String,
    },

    /// Remove a startup application from ~/.config/autostart
    Remove {
        id: String,
    },
}

pub fn run<S: SettingsStore>(
    action: StartupAction,
    service: &LinomeService<S>,
    json: bool,
) -> Result<()> {
    match action {
        StartupAction::List => {
            let apps = service.list_startup_apps()?;
            if json {
                return print_json(&apps);
            }
            if apps.is_empty() {
                println!("No startup applications configured.");
                return Ok(());
            }
            for app in apps {
                let state = if app.enabled { "enabled" } else { "disabled" };
                println!("[{state}] {} ({})", app.name, app.id);
            }
            Ok(())
        }
        StartupAction::Available { search } => {
            let existing: HashSet<String> = service
                .list_startup_apps()?
                .into_iter()
                .map(|a| a.id)
                .collect();
            let query = search.as_deref().map(|q| q.trim().to_ascii_lowercase());
            let apps: Vec<_> = service
                .discover_installed_apps()
                .into_iter()
                .filter(|app| !existing.contains(&app.id))
                .filter(|app| match &query {
                    Some(q) if !q.is_empty() => {
                        app.name.to_ascii_lowercase().contains(q)
                            || app.id.to_ascii_lowercase().contains(q)
                            || app
                                .comment
                                .as_deref()
                                .is_some_and(|c| c.to_ascii_lowercase().contains(q))
                    }
                    _ => true,
                })
                .collect();
            if json {
                return print_json(&apps);
            }
            if apps.is_empty() {
                println!("No matching applications available.");
                return Ok(());
            }
            for app in apps {
                println!("{} ({})", app.name, app.id);
            }
            Ok(())
        }
        StartupAction::Add { id } => {
            let app = service.add_startup_app(&id)?;
            if json {
                return print_json(&app);
            }
            println!("Added startup application: {} ({})", app.name, app.id);
            Ok(())
        }
        StartupAction::AddCustom {
            name,
            exec,
            comment,
        } => {
            let app = service.add_custom_startup_app(&CustomStartupRequest {
                name,
                exec,
                comment,
            })?;
            if json {
                return print_json(&app);
            }
            println!("Added custom startup application: {} ({})", app.name, app.id);
            Ok(())
        }
        StartupAction::Enable { id } => {
            let app = service.set_startup_app_enabled(&id, true)?;
            if json {
                return print_json(&app);
            }
            println!("Enabled startup application: {} ({})", app.name, app.id);
            Ok(())
        }
        StartupAction::Disable { id } => {
            let app = service.set_startup_app_enabled(&id, false)?;
            if json {
                return print_json(&app);
            }
            println!("Disabled startup application: {} ({})", app.name, app.id);
            Ok(())
        }
        StartupAction::Remove { id } => {
            let removed = service.remove_startup_app(&id)?;
            if json {
                return print_json(&serde_json::json!({ "removed": removed }));
            }
            println!("Removed startup application: {removed}");
            Ok(())
        }
    }
}
