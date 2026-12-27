mod appearance;
mod backup;
mod fonts;
mod list;
mod notifications;
mod output;
mod preset;
mod router;
mod setup;
mod shell;
mod startup;
mod status;
mod wallpaper;
mod windows;

use anyhow::Result;
use clap::Parser;
use linome_core::LinomeService;

fn main() -> Result<()> {
    let cli = router::Cli::parse();
    let service = LinomeService::system()?;
    router::execute(cli, &service)
}
