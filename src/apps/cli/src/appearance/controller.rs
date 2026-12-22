use anyhow::Result;
use clap::Subcommand;
use linome_core::{AccentColor, ColorScheme, LinomeService, SettingsStore};

use crate::output::print_json;

#[derive(Debug, Subcommand)]
pub enum AppearanceAction {
    Get,
    Set {
        #[arg(long)]
        color_scheme: Option<String>,
        #[arg(long)]
        accent: Option<String>,
        #[arg(long)]
        gtk_theme: Option<String>,
        #[arg(long)]
        icon_theme: Option<String>,
        #[arg(long)]
        cursor_theme: Option<String>,
    },
}

pub fn run<S: SettingsStore>(
    action: AppearanceAction,
    service: &LinomeService<S>,
    json: bool,
) -> Result<()> {
    match action {
        AppearanceAction::Get => {
            let appearance = service.get_appearance()?;
            if json {
                return print_json(&appearance);
            }
            println!("color-scheme: {}", appearance.color_scheme);
            println!("accent-color: {}", appearance.accent_color);
            println!("gtk-theme:    {}", appearance.gtk_theme);
            println!("icon-theme:   {}", appearance.icon_theme);
            println!("cursor-theme: {}", appearance.cursor_theme);
            Ok(())
        }
        AppearanceAction::Set {
            color_scheme,
            accent,
            gtk_theme,
            icon_theme,
            cursor_theme,
        } => {
            let mut appearance = service.get_appearance()?;
            if let Some(raw) = color_scheme {
                appearance.color_scheme = raw.parse::<ColorScheme>()?;
            }
            if let Some(raw) = accent {
                appearance.accent_color = raw.parse::<AccentColor>()?;
            }
            if let Some(value) = gtk_theme {
                appearance.gtk_theme = value;
            }
            if let Some(value) = icon_theme {
                appearance.icon_theme = value;
            }
            if let Some(value) = cursor_theme {
                appearance.cursor_theme = value;
            }
            service.set_appearance(&appearance)?;
            if json {
                return print_json(&appearance);
            }
            println!("Updated appearance settings.");
            Ok(())
        }
    }
}
