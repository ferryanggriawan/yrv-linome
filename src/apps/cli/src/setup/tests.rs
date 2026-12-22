use clap::Parser;

use crate::router::{Cli, Commands};

#[test]
fn parses_setup_default() {
    let cli = Cli::try_parse_from(["linome", "setup"]).unwrap();
    assert!(!cli.json);
    match cli.command {
        Commands::Setup(args) => {
            assert!(!args.check);
            assert!(!args.revert);
        }
        other => panic!("expected Setup command, got {other:?}"),
    }
}

#[test]
fn parses_setup_check_json() {
    let cli = Cli::try_parse_from(["linome", "setup", "--check", "--json"]).unwrap();
    assert!(cli.json);
    match cli.command {
        Commands::Setup(args) => {
            assert!(args.check);
            assert!(!args.revert);
        }
        other => panic!("expected Setup command, got {other:?}"),
    }
}

#[test]
fn parses_setup_revert() {
    let cli = Cli::try_parse_from(["linome", "setup", "--revert"]).unwrap();
    match cli.command {
        Commands::Setup(args) => {
            assert!(!args.check);
            assert!(args.revert);
        }
        other => panic!("expected Setup command, got {other:?}"),
    }
}

#[test]
fn rejects_check_and_revert_together() {
    let res = Cli::try_parse_from(["linome", "setup", "--check", "--revert"]);
    assert!(res.is_err());
}
