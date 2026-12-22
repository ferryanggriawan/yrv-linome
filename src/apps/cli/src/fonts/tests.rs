use clap::Parser;

use crate::fonts::controller::FontsAction;
use crate::router::{Cli, Commands};

#[test]
fn parse_fonts_set() {
    let cli = Cli::try_parse_from([
        "linome",
        "fonts",
        "set",
        "--interface",
        "Inter 11",
        "--scale",
        "1.1",
    ])
    .unwrap();
    match cli.command {
        Commands::Fonts {
            action:
                FontsAction::Set {
                    interface,
                    document,
                    monospace,
                    scale,
                },
        } => {
            assert_eq!(interface.as_deref(), Some("Inter 11"));
            assert_eq!(document, None);
            assert_eq!(monospace, None);
            assert_eq!(scale, Some(1.1));
        }
        _ => panic!("unexpected command"),
    }
}
