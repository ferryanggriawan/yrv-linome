use clap::Parser;

use crate::list::controller::ListKind;
use crate::router::{Cli, Commands};

#[test]
fn parse_list_themes_and_shell_themes() {
    let themes = Cli::try_parse_from(["linome", "list", "themes"]).unwrap();
    assert!(matches!(
        themes.command,
        Commands::List {
            kind: ListKind::Themes
        }
    ));

    let shell = Cli::try_parse_from(["linome", "list", "shell-themes"]).unwrap();
    assert!(matches!(
        shell.command,
        Commands::List {
            kind: ListKind::ShellThemes
        }
    ));
}
