use anyhow::Result;
use linome_core::{LinomeService, SettingsStore};

use crate::output::print_json;

pub fn run<S: SettingsStore>(service: &LinomeService<S>, json: bool) -> Result<()> {
    let snapshot = service.snapshot(None)?;
    if json {
        return print_json(&snapshot);
    }

    println!("Wallpaper:");
    println!("  light: {}", snapshot.wallpaper.picture_uri);
    println!("  dark:  {}", snapshot.wallpaper.picture_uri_dark);
    println!("  mode:  {}", snapshot.wallpaper.picture_options);
    println!("Appearance:");
    println!("  color-scheme: {}", snapshot.appearance.color_scheme);
    println!("  accent-color: {}", snapshot.appearance.accent_color);
    println!("  gtk-theme:    {}", snapshot.appearance.gtk_theme);
    println!("  icon-theme:   {}", snapshot.appearance.icon_theme);
    println!("  cursor-theme: {}", snapshot.appearance.cursor_theme);
    println!("Fonts:");
    println!("  interface: {}", snapshot.fonts.interface_font);
    println!("  document:  {}", snapshot.fonts.document_font);
    println!("  monospace: {}", snapshot.fonts.monospace_font);
    println!("  scale:     {}", snapshot.fonts.text_scaling_factor);
    println!("Notifications:");
    println!("  banners:     {}", snapshot.notifications.show_banners);
    println!("  lock-screen: {}", snapshot.notifications.show_in_lock_screen);
    if let Some(shell) = snapshot.shell {
        println!("Shell:");
        println!("  layout: {}", shell.layout);
        println!("  style:  {}", shell.style.enabled);
    }
    Ok(())
}
