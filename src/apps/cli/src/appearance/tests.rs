use clap::Parser;

use crate::appearance::controller::AppearanceAction;
use crate::router::{Cli, Commands};

#[test]
fn parse_appearance_set() {
    let cli = Cli::try_parse_from([
        "linome",
        "appearance",
        "set",
        "--color-scheme",
        "prefer-dark",
        "--accent",
        "purple",
    ])
    .unwrap();
    match cli.command {
        Commands::Appearance {
            action:
                AppearanceAction::Set {
                    color_scheme,
                    accent,
                    ..
                },
        } => {
            assert_eq!(color_scheme.as_deref(), Some("prefer-dark"));
            assert_eq!(accent.as_deref(), Some("purple"));
        }
        _ => panic!("unexpected command"),
    }
}
