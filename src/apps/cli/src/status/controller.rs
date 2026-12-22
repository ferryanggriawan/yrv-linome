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
    if let Some(windows) = snapshot.windows {
        println!("Windows:");
        println!("  double-click:    {}", windows.double_click_action);
        println!("  middle-click:    {}", windows.middle_click_action);
        println!("  secondary-click: {}", windows.secondary_click_action);
        println!("  maximize-button: {}", windows.show_maximize_button);
        println!("  minimize-button: {}", windows.show_minimize_button);
        println!("  placement:       {}", windows.button_placement);
        println!("  attach-modals:   {}", windows.attach_modal_dialogs);
        println!("  center-new:      {}", windows.center_new_windows);
        println!("  action-key:      {}", windows.action_key);
        println!(
            "  resize-right:    {}",
            windows.resize_with_secondary_click
        );
        println!("  focus-mode:      {}", windows.focus_mode);
        println!("  auto-raise:      {}", windows.auto_raise);
    }
    Ok(())
}
