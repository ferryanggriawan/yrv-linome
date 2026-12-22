use anyhow::Result;
use clap::Subcommand;
use linome_core::{LinomeService, SettingsStore};

use crate::output::print_json;

#[derive(Debug, Subcommand)]
pub enum FontsAction {
    Get,
    Set {
        #[arg(long)]
        interface: Option<String>,
        #[arg(long)]
        document: Option<String>,
        #[arg(long)]
        monospace: Option<String>,
        #[arg(long)]
        scale: Option<f64>,
    },
}

pub fn run<S: SettingsStore>(
    action: FontsAction,
    service: &LinomeService<S>,
    json: bool,
) -> Result<()> {
    match action {
        FontsAction::Get => {
            let fonts = service.get_fonts()?;
            if json {
                return print_json(&fonts);
            }
            println!("interface: {}", fonts.interface_font);
            println!("document:  {}", fonts.document_font);
            println!("monospace: {}", fonts.monospace_font);
            println!("scale:     {}", fonts.text_scaling_factor);
            Ok(())
        }
        FontsAction::Set {
            interface,
            document,
            monospace,
            scale,
        } => {
            let mut fonts = service.get_fonts()?;
            if let Some(value) = interface {
                fonts.interface_font = value;
            }
            if let Some(value) = document {
                fonts.document_font = value;
            }
            if let Some(value) = monospace {
                fonts.monospace_font = value;
            }
            if let Some(value) = scale {
                fonts.text_scaling_factor = value;
            }
            service.set_fonts(&fonts)?;
            if json {
                return print_json(&fonts);
            }
            println!("Updated font settings.");
            Ok(())
        }
    }
}
