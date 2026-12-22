use anyhow::Result;
use clap::Args;
use linome_core::{ExtensionSetupOutcome, LinomeService, SettingsStore};

use crate::output::print_json;

#[derive(Debug, Args)]
pub struct SetupArgs {
    /// Check installed/enabled status of supported GNOME extensions without making changes
    #[arg(long, conflicts_with = "revert")]
    pub check: bool,

    /// Revert AppIndicator extension back to ubuntu-appindicators if available
    #[arg(long, conflicts_with = "check")]
    pub revert: bool,
}

pub fn run<S: SettingsStore>(
    args: SetupArgs,
    service: &LinomeService<S>,
    json: bool,
) -> Result<()> {
    if args.check {
        let status = service.check_extension_setup();
        if json {
            return print_json(&status);
        }
        if let Some(version) = &status.gnome_shell_version {
            println!("GNOME Shell: {version}");
        } else {
            println!("GNOME Shell: unknown");
        }
        for ext in &status.extensions {
            let installed = if ext.installed {
                "installed"
            } else {
                "missing"
            };
            let enabled = if ext.enabled { "enabled" } else { "disabled" };
            println!("- {} ({}): {}, {}", ext.name, ext.uuid, installed, enabled);
        }
        if !status.all_installed {
            println!(
                "Missing extensions: {}. Run 'linome setup' to install them.",
                status.missing_names().join(", ")
            );
        }
        return Ok(());
    }

    if args.revert {
        let report = service.revert_extension_setup()?;
        if json {
            return print_json(&report);
        }
        println!("{}", report.message);
        return Ok(());
    }

    let report = service.run_extension_setup()?;
    if json {
        return print_json(&report);
    }
    for res in &report.results {
        let outcome = match res.outcome {
            ExtensionSetupOutcome::Installed => "installed",
            ExtensionSetupOutcome::AlreadyInstalled => "already installed",
            ExtensionSetupOutcome::Skipped => "skipped",
            ExtensionSetupOutcome::Failed => "failed",
        };
        let state = if res.enabled { "enabled" } else { "disabled" };
        match &res.message {
            Some(msg) => println!("- {} ({}): {}, {} ({msg})", res.name, res.uuid, outcome, state),
            None => println!("- {} ({}): {}, {}", res.name, res.uuid, outcome, state),
        }
    }
    if report.needs_relogin {
        println!(
            "Note: Log out and back in for newly installed extensions to take effect on Wayland."
        );
    }
    Ok(())
}
