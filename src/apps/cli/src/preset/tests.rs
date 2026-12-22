use clap::Parser;

use crate::preset::controller::PresetAction;
use crate::router::{Cli, Commands};

#[test]
fn parse_preset_apply_and_save() {
    let apply = Cli::try_parse_from(["linome", "preset", "apply", "dark"]).unwrap();
    assert!(matches!(
        apply.command,
        Commands::Preset {
            action: PresetAction::Apply { name }
        } if name == "dark"
    ));

    let save = Cli::try_parse_from(["linome", "preset", "save", "my-setup"]).unwrap();
    assert!(matches!(
        save.command,
        Commands::Preset {
            action: PresetAction::Save { name }
        } if name == "my-setup"
    ));
}
