use anyhow::Result;
use clap::{Args, Subcommand};
use linome_core::{
    format_pinned_list, parse_pinned_list, ClockFormat, LinomeService, SettingsStore, ShellLayout,
    ShellPosition, TrayGroupMode,
};

use crate::output::print_json;

#[derive(Debug, Args)]
pub struct ShellSetArgs {
    /// Shell layout: panel-and-dock or taskbar
    #[arg(long)]
    pub layout: Option<String>,
    /// Enable managed Linome-Shell CSS theme styling
    #[arg(long)]
    pub style_enable: Option<bool>,
    /// Base GNOME Shell theme name for managed styling
    #[arg(long)]
    pub shell_theme: Option<String>,
    /// Surface opacity (0.2 to 1.0)
    #[arg(long)]
    pub opacity: Option<f64>,
    /// Surface corner radius in pixels (0 to 28)
    #[arg(long)]
    pub corner_radius: Option<u32>,
    /// Top bar clock format: 24h or 12h
    #[arg(long)]
    pub clock_format: Option<String>,
    #[arg(long)]
    pub clock_show_date: Option<bool>,
    #[arg(long)]
    pub clock_show_seconds: Option<bool>,
    #[arg(long)]
    pub show_battery_percentage: Option<bool>,
    /// Dock position: left, right, top, or bottom
    #[arg(long)]
    pub dock_position: Option<String>,
    #[arg(long)]
    pub dock_icon_size: Option<u32>,
    #[arg(long)]
    pub dock_autohide: Option<bool>,
    #[arg(long)]
    pub dock_extend_height: Option<bool>,
    /// Taskbar position: left, right, top, or bottom
    #[arg(long)]
    pub taskbar_position: Option<String>,
    #[arg(long)]
    pub taskbar_size: Option<u32>,
    #[arg(long)]
    pub taskbar_intellihide: Option<bool>,
    #[arg(long)]
    pub taskbar_group_apps: Option<bool>,
    #[arg(long)]
    pub start_in_overview: Option<bool>,
    #[arg(long)]
    pub hot_corners: Option<bool>,
    /// Enable bundled linome-tray-group@yrv extension
    #[arg(long)]
    pub tray_group: Option<bool>,
    /// Tray group mode: popup or inline
    #[arg(long)]
    pub tray_group_mode: Option<String>,
    /// Comma-separated icon keywords to keep visible outside the tray group
    #[arg(long)]
    pub tray_pinned: Option<String>,
    #[arg(long)]
    pub tray_drawer_padding: Option<u32>,
    #[arg(long)]
    pub tray_icon_padding: Option<u32>,
    #[arg(long)]
    pub tray_drawer_columns: Option<u32>,
}

#[derive(Debug, Subcommand)]
pub enum ShellAction {
    Get,
    Set(Box<ShellSetArgs>),
}

pub fn run<S: SettingsStore>(
    action: ShellAction,
    service: &LinomeService<S>,
    json: bool,
) -> Result<()> {
    match action {
        ShellAction::Get => {
            let shell = service.get_shell()?;
            if json {
                return print_json(&shell);
            }
            println!("layout:            {}", shell.layout);
            println!("style-enable:      {}", shell.style.enabled);
            println!("shell-theme:       {}", shell.style.base_theme);
            println!("opacity:           {}", shell.style.opacity);
            println!("corner-radius:     {}", shell.style.corner_radius);
            println!("clock-format:      {}", shell.panel.clock_format);
            println!("dock-position:     {}", shell.dock.position);
            println!("dock-icon-size:    {}", shell.dock.icon_size);
            println!("taskbar-position:  {}", shell.taskbar.position);
            println!("taskbar-size:      {}", shell.taskbar.panel_size);
            println!("tray-group:        {}", shell.tray_group.enabled);
            println!("tray-group-mode:   {}", shell.tray_group.mode);
            println!(
                "tray-pinned:       {}",
                format_pinned_list(&shell.tray_group.pinned)
            );
            println!("tray-drawer-pad:   {}", shell.tray_group.drawer_padding);
            println!("tray-icon-pad:     {}", shell.tray_group.icon_padding);
            println!("tray-drawer-cols:  {}", shell.tray_group.drawer_columns);
            Ok(())
        }
        ShellAction::Set(args) => {
            let mut shell = service.get_shell()?;
            if let Some(raw) = args.layout {
                shell.layout = raw.parse::<ShellLayout>()?;
            }
            if let Some(v) = args.style_enable {
                shell.style.enabled = v;
            }
            if let Some(v) = args.shell_theme {
                shell.style.base_theme = v;
            }
            if let Some(v) = args.opacity {
                shell.style.opacity = v;
            }
            if let Some(v) = args.corner_radius {
                shell.style.corner_radius = v;
            }
            if let Some(raw) = args.clock_format {
                shell.panel.clock_format = raw.parse::<ClockFormat>()?;
            }
            if let Some(v) = args.clock_show_date {
                shell.panel.clock_show_date = v;
            }
            if let Some(v) = args.clock_show_seconds {
                shell.panel.clock_show_seconds = v;
            }
            if let Some(v) = args.show_battery_percentage {
                shell.panel.show_battery_percentage = v;
            }
            if let Some(raw) = args.dock_position {
                shell.dock.position = raw.parse::<ShellPosition>()?;
            }
            if let Some(v) = args.dock_icon_size {
                shell.dock.icon_size = v;
            }
            if let Some(v) = args.dock_autohide {
                shell.dock.autohide = v;
            }
            if let Some(v) = args.dock_extend_height {
                shell.dock.extend_height = v;
            }
            if let Some(raw) = args.taskbar_position {
                shell.taskbar.position = raw.parse::<ShellPosition>()?;
            }
            if let Some(v) = args.taskbar_size {
                shell.taskbar.panel_size = v;
            }
            if let Some(v) = args.taskbar_intellihide {
                shell.taskbar.intellihide = v;
            }
            if let Some(v) = args.taskbar_group_apps {
                shell.taskbar.group_apps = v;
            }
            if let Some(v) = args.start_in_overview {
                shell.launcher.start_in_overview = v;
            }
            if let Some(v) = args.hot_corners {
                shell.launcher.enable_hot_corners = v;
            }
            if let Some(v) = args.tray_group {
                shell.tray_group.enabled = v;
            }
            if let Some(raw) = args.tray_group_mode {
                shell.tray_group.mode = raw.parse::<TrayGroupMode>()?;
            }
            if let Some(raw) = args.tray_pinned {
                shell.tray_group.pinned = parse_pinned_list(&raw);
            }
            if let Some(v) = args.tray_drawer_padding {
                shell.tray_group.drawer_padding = v;
            }
            if let Some(v) = args.tray_icon_padding {
                shell.tray_group.icon_padding = v;
            }
            if let Some(v) = args.tray_drawer_columns {
                shell.tray_group.drawer_columns = v;
            }
            service.set_shell(&shell)?;
            if json {
                return print_json(&shell);
            }
            println!("Updated shell settings.");
            Ok(())
        }
    }
}
