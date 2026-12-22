use clap::Parser;

use crate::router::{Cli, Commands};

#[test]
fn parse_status_json() {
    let cli = Cli::try_parse_from(["linome", "--json", "status"]).unwrap();
    assert!(cli.json);
    assert!(matches!(cli.command, Commands::Status));
}
