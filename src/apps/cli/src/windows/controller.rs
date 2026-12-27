use anyhow::Result;
use clap::Subcommand;
use linome_core::{
    ButtonPlacement, FocusMode, LinomeService, SettingsStore, TitlebarAction, WindowActionKey,
};

use crate::output::print_json;

#[derive(Debug, Subcommand)]
pub enum WindowsAction {
    /// Show current window management settings
    Get,

    /// Update one or more window management settings
    Set {
        #[arg(long)]
        double_click: Option<String>,
        #[arg(long)]
        middle_click: Option<String>,
        #[arg(long)]
        secondary_click: Option<String>,
        #[arg(long)]
        maximize_button: Option<bool>,
        #[arg(long)]
        minimize_button: Option<bool>,
        #[arg(long)]
        placement: Option<String>,
        #[arg(long)]
        attach_modal_dialogs: Option<bool>,
        #[arg(long)]
        center_new_windows: Option<bool>,
        #[arg(long)]
        action_key: Option<String>,
        #[arg(long)]
        resize_with_secondary_click: Option<bool>,
        #[arg(long)]
        focus_mode: Option<String>,
        #[arg(long)]
        auto_raise: Option<bool>,
    },

    /// Reset all window management settings to GNOME defaults
    Reset,
}

pub fn run<S: SettingsStore>(
    action: WindowsAction,
    service: &LinomeService<S>,
    json: bool,
) -> Result<()> {
    match action {
        WindowsAction::Get => {
            let cfg = service.get_windows()?;
            if json {
                return print_json(&cfg);
            }
            println!("double-click:                {}", cfg.double_click_action);
            println!("middle-click:                {}", cfg.middle_click_action);
            println!("secondary-click:             {}", cfg.secondary_click_action);
            println!("maximize-button:             {}", cfg.show_maximize_button);
            println!("minimize-button:             {}", cfg.show_minimize_button);
            println!("placement:                   {}", cfg.button_placement);
            println!("attach-modal-dialogs:        {}", cfg.attach_modal_dialogs);
            println!("center-new-windows:          {}", cfg.center_new_windows);
            println!("action-key:                  {}", cfg.action_key);
            println!(
                "resize-with-secondary-click: {}",
                cfg.resize_with_secondary_click
            );
            println!("focus-mode:                  {}", cfg.focus_mode);
            println!("auto-raise:                  {}", cfg.auto_raise);
            Ok(())
        }
        WindowsAction::Set {
            double_click,
            middle_click,
            secondary_click,
            maximize_button,
            minimize_button,
            placement,
            attach_modal_dialogs,
            center_new_windows,
            action_key,
            resize_with_secondary_click,
            focus_mode,
            auto_raise,
        } => {
            if double_click.is_none()
                && middle_click.is_none()
                && secondary_click.is_none()
                && maximize_button.is_none()
                && minimize_button.is_none()
                && placement.is_none()
                && attach_modal_dialogs.is_none()
                && center_new_windows.is_none()
                && action_key.is_none()
                && resize_with_secondary_click.is_none()
                && focus_mode.is_none()
                && auto_raise.is_none()
            {
                anyhow::bail!("at least one window setting flag must be specified");
            }
            let parsed_double_click = double_click
                .map(|raw| raw.parse::<TitlebarAction>())
                .transpose()?;
            let parsed_middle_click = middle_click
                .map(|raw| raw.parse::<TitlebarAction>())
                .transpose()?;
            let parsed_secondary_click = secondary_click
                .map(|raw| raw.parse::<TitlebarAction>())
                .transpose()?;
            let parsed_placement = placement
                .map(|raw| raw.parse::<ButtonPlacement>())
                .transpose()?;
            let parsed_action_key = action_key
                .map(|raw| raw.parse::<WindowActionKey>())
                .transpose()?;
            let parsed_focus_mode = focus_mode.map(|raw| raw.parse::<FocusMode>()).transpose()?;

            if let Some(action) = parsed_double_click {
                service.set_window_double_click_action(action)?;
            }
            if let Some(action) = parsed_middle_click {
                service.set_window_middle_click_action(action)?;
            }
            if let Some(action) = parsed_secondary_click {
                service.set_window_secondary_click_action(action)?;
            }
            if minimize_button.is_some() || maximize_button.is_some() || parsed_placement.is_some()
            {
                service.update_window_button_layout(
                    minimize_button,
                    maximize_button,
                    parsed_placement,
                )?;
            }
            if let Some(v) = attach_modal_dialogs {
                service.set_window_attach_modal_dialogs(v)?;
            }
            if let Some(v) = center_new_windows {
                service.set_window_center_new_windows(v)?;
            }
            if let Some(key) = parsed_action_key {
                service.set_window_action_key(key)?;
            }
            if let Some(v) = resize_with_secondary_click {
                service.set_window_resize_with_secondary_click(v)?;
            }
            if let Some(mode) = parsed_focus_mode {
                service.set_window_focus_mode(mode)?;
            }
            if let Some(v) = auto_raise {
                service.set_window_auto_raise(v)?;
            }
            if json {
                if let Ok(cfg) = service.get_windows() {
                    return print_json(&cfg);
                }
                return print_json(&serde_json::json!({ "updated": true }));
            }
            println!("Updated window settings.");
            Ok(())
        }
        WindowsAction::Reset => {
            service.reset_windows()?;
            if json {
                if let Ok(cfg) = service.get_windows() {
                    return print_json(&cfg);
                }
                return print_json(&serde_json::json!({ "reset": true }));
            }
            println!("Reset window settings to GNOME defaults.");
            Ok(())
        }
    }
}
