use anyhow::Result;
use clap::{Parser, Subcommand};
use linome_core::{LinomeService, SettingsStore};

use crate::appearance::controller::{self as appearance, AppearanceAction};
use crate::backup::controller::{self as backup, BackupAction};
use crate::fonts::controller::{self as fonts, FontsAction};
use crate::list::controller::{self as list, ListKind};
use crate::notifications::controller::{self as notifications, NotificationsAction};
use crate::preset::controller::{self as preset, PresetAction};
use crate::setup::controller::{self as setup, SetupArgs};
use crate::shell::controller::{self as shell, ShellAction};
use crate::startup::controller::{self as startup, StartupAction};
use crate::status::controller as status;
use crate::wallpaper::controller::{self as wallpaper, WallpaperAction};
use crate::windows::controller::{self as windows, WindowsAction};

#[derive(Debug, Parser)]
#[command(name = "linome", version, about = "GNOME desktop appearance customizer CLI")]
pub struct Cli {
    /// Emit JSON output
    #[arg(long, global = true)]
    pub json: bool,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Debug, Subcommand)]
pub enum Commands {
    /// Show the current desktop appearance snapshot
    Status,

    /// Manage desktop wallpaper settings
    Wallpaper {
        #[command(subcommand)]
        action: WallpaperAction,
    },

    /// Manage color scheme, accent color, GTK/icon/cursor themes
    Appearance {
        #[command(subcommand)]
        action: AppearanceAction,
    },

    /// Manage desktop fonts and text scaling
    Fonts {
        #[command(subcommand)]
        action: FontsAction,
    },

    /// Manage notification display settings
    Notifications {
        #[command(subcommand)]
        action: NotificationsAction,
    },

    /// Manage shell layout, global style, panel, dock, taskbar, and app launcher
    Shell {
        #[command(subcommand)]
        action: ShellAction,
    },

    /// Manage window management settings (GNOME Tweaks parity)
    Windows {
        #[command(subcommand)]
        action: WindowsAction,
    },

    /// Manage user startup applications (~/.config/autostart)
    Startup {
        #[command(subcommand)]
        action: StartupAction,
    },

    /// List installed themes, icons, cursors, or shell themes
    List {
        #[arg(value_enum)]
        kind: ListKind,
    },

    /// Manage saved TOML presets
    Preset {
        #[command(subcommand)]
        action: PresetAction,
    },

    /// Manage desktop state backups
    Backup {
        #[command(subcommand)]
        action: BackupAction,
    },

    /// Install or check required GNOME Shell extensions
    Setup(SetupArgs),
}

pub fn execute<S: SettingsStore>(cli: Cli, service: &LinomeService<S>) -> Result<()> {
    match cli.command {
        Commands::Status => status::run(service, cli.json),
        Commands::Wallpaper { action } => wallpaper::run(action, service, cli.json),
        Commands::Appearance { action } => appearance::run(action, service, cli.json),
        Commands::Fonts { action } => fonts::run(action, service, cli.json),
        Commands::Notifications { action } => notifications::run(action, service, cli.json),
        Commands::Shell { action } => shell::run(action, service, cli.json),
        Commands::Windows { action } => windows::run(action, service, cli.json),
        Commands::Startup { action } => startup::run(action, service, cli.json),
        Commands::List { kind } => list::run(kind, service, cli.json),
        Commands::Preset { action } => preset::run(action, service, cli.json),
        Commands::Backup { action } => backup::run(action, service, cli.json),
        Commands::Setup(args) => setup::run(args, service, cli.json),
    }
}
