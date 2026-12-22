use anyhow::Result;
use clap::Subcommand;
use linome_core::{LinomeService, SettingsStore};

use crate::output::print_json;

#[derive(Debug, Subcommand)]
pub enum NotificationsAction {
    Get,
    Set {
        #[arg(long)]
        banners: Option<bool>,
        #[arg(long)]
        lock_screen: Option<bool>,
    },
}

pub fn run<S: SettingsStore>(
    action: NotificationsAction,
    service: &LinomeService<S>,
    json: bool,
) -> Result<()> {
    match action {
        NotificationsAction::Get => {
            let cfg = service.get_notifications()?;
            if json {
                return print_json(&cfg);
            }
            println!("banners:     {}", cfg.show_banners);
            println!("lock-screen: {}", cfg.show_in_lock_screen);
            Ok(())
        }
        NotificationsAction::Set {
            banners,
            lock_screen,
        } => {
            let mut cfg = service.get_notifications()?;
            if let Some(value) = banners {
                cfg.show_banners = value;
            }
            if let Some(value) = lock_screen {
                cfg.show_in_lock_screen = value;
            }
            service.set_notifications(&cfg)?;
            if json {
                return print_json(&cfg);
            }
            println!("Updated notification settings.");
            Ok(())
        }
    }
}
