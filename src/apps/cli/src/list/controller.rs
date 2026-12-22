use anyhow::Result;
use clap::ValueEnum;
use linome_core::{LinomeService, SettingsStore};

use crate::output::print_json;

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum ListKind {
    Themes,
    Icons,
    Cursors,
    ShellThemes,
}

pub fn run<S: SettingsStore>(
    kind: ListKind,
    service: &LinomeService<S>,
    json: bool,
) -> Result<()> {
    let items = match kind {
        ListKind::Themes => service.list_gtk_themes(),
        ListKind::Icons => service.list_icon_themes(),
        ListKind::Cursors => service.list_cursor_themes(),
        ListKind::ShellThemes => service.list_shell_themes(),
    };
    if json {
        return print_json(&items);
    }
    for item in items {
        println!("{item}");
    }
    Ok(())
}
