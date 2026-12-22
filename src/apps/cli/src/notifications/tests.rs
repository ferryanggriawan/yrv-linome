use clap::Parser;

use crate::notifications::controller::NotificationsAction;
use crate::router::{Cli, Commands};

#[test]
fn parse_notifications_set() {
    let cli = Cli::try_parse_from([
        "linome",
        "notifications",
        "set",
        "--banners",
        "true",
        "--lock-screen",
        "false",
    ])
    .unwrap();
    match cli.command {
        Commands::Notifications {
            action:
                NotificationsAction::Set {
                    banners,
                    lock_screen,
                },
        } => {
            assert_eq!(banners, Some(true));
            assert_eq!(lock_screen, Some(false));
        }
        _ => panic!("unexpected command"),
    }
}
