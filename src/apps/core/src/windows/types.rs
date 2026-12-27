use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::error::{LinomeError, Result};

/// Titlebar click action (excludes legacy `toggle-shade` which GNOME Tweaks hides).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum TitlebarAction {
    #[default]
    ToggleMaximize,
    ToggleMaximizeHorizontally,
    ToggleMaximizeVertically,
    Minimize,
    None,
    Lower,
    Menu,
    Custom(String),
}

impl TitlebarAction {
    pub const ALL: &'static [TitlebarAction] = &[
        TitlebarAction::ToggleMaximize,
        TitlebarAction::ToggleMaximizeHorizontally,
        TitlebarAction::ToggleMaximizeVertically,
        TitlebarAction::Minimize,
        TitlebarAction::None,
        TitlebarAction::Lower,
        TitlebarAction::Menu,
    ];

    pub fn as_str(&self) -> &str {
        match self {
            TitlebarAction::ToggleMaximize => "toggle-maximize",
            TitlebarAction::ToggleMaximizeHorizontally => "toggle-maximize-horizontally",
            TitlebarAction::ToggleMaximizeVertically => "toggle-maximize-vertically",
            TitlebarAction::Minimize => "minimize",
            TitlebarAction::None => "none",
            TitlebarAction::Lower => "lower",
            TitlebarAction::Menu => "menu",
            TitlebarAction::Custom(s) => s.as_str(),
        }
    }

    pub fn label(&self) -> &str {
        match self {
            TitlebarAction::ToggleMaximize => "Toggle Maximize",
            TitlebarAction::ToggleMaximizeHorizontally => "Toggle Maximize Horizontally",
            TitlebarAction::ToggleMaximizeVertically => "Toggle Maximize Vertically",
            TitlebarAction::Minimize => "Minimize",
            TitlebarAction::None => "Nothing",
            TitlebarAction::Lower => "Lower",
            TitlebarAction::Menu => "Menu",
            TitlebarAction::Custom(s) => s.as_str(),
        }
    }

    /// Parses a GSettings value, preserving unrecognized/legacy values (e.g. `toggle-shade`) as `Custom`.
    pub fn from_gsettings(s: &str) -> Self {
        let trimmed = s.trim();
        if trimmed.is_empty() {
            return TitlebarAction::None;
        }
        trimmed
            .parse()
            .unwrap_or_else(|_| TitlebarAction::Custom(trimmed.to_string()))
    }
}

impl Serialize for TitlebarAction {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for TitlebarAction {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        let raw = String::deserialize(deserializer)?;
        Ok(TitlebarAction::from_gsettings(&raw))
    }
}

impl fmt::Display for TitlebarAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for TitlebarAction {
    type Err = LinomeError;

    fn from_str(s: &str) -> Result<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "toggle-maximize" => Ok(TitlebarAction::ToggleMaximize),
            "toggle-maximize-horizontally" => Ok(TitlebarAction::ToggleMaximizeHorizontally),
            "toggle-maximize-vertically" => Ok(TitlebarAction::ToggleMaximizeVertically),
            "minimize" => Ok(TitlebarAction::Minimize),
            "none" | "nothing" => Ok(TitlebarAction::None),
            "lower" => Ok(TitlebarAction::Lower),
            "menu" => Ok(TitlebarAction::Menu),
            other => Err(LinomeError::InvalidValue {
                key: "windows.titlebar-action".to_string(),
                value: other.to_string(),
            }),
        }
    }
}

/// Side of the window titlebar where window control buttons are placed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum ButtonPlacement {
    Left,
    #[default]
    Right,
}

impl ButtonPlacement {
    pub const ALL: &'static [ButtonPlacement] = &[ButtonPlacement::Left, ButtonPlacement::Right];

    pub fn as_str(self) -> &'static str {
        match self {
            ButtonPlacement::Left => "left",
            ButtonPlacement::Right => "right",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            ButtonPlacement::Left => "Left",
            ButtonPlacement::Right => "Right",
        }
    }
}

impl fmt::Display for ButtonPlacement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for ButtonPlacement {
    type Err = LinomeError;

    fn from_str(s: &str) -> Result<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "left" => Ok(ButtonPlacement::Left),
            "right" => Ok(ButtonPlacement::Right),
            other => Err(LinomeError::InvalidValue {
                key: "windows.button-placement".to_string(),
                value: other.to_string(),
            }),
        }
    }
}

/// Modifier key used to move or resize windows by dragging anywhere inside them.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum WindowActionKey {
    Disabled,
    Alt,
    #[default]
    Super,
    Custom(String),
}

impl WindowActionKey {
    pub const ALL: &'static [WindowActionKey] = &[
        WindowActionKey::Disabled,
        WindowActionKey::Alt,
        WindowActionKey::Super,
    ];

    pub fn as_str(&self) -> &str {
        match self {
            WindowActionKey::Disabled => "disabled",
            WindowActionKey::Alt => "alt",
            WindowActionKey::Super => "super",
            WindowActionKey::Custom(s) => s.as_str(),
        }
    }

    pub fn gsettings_value(&self) -> &str {
        match self {
            WindowActionKey::Disabled => "disabled",
            WindowActionKey::Alt => "<Alt>",
            WindowActionKey::Super => "<Super>",
            WindowActionKey::Custom(s) => s.as_str(),
        }
    }

    /// Parses a GSettings value. Unrecognized modifiers (e.g. `<Control>`) are preserved as `Custom`.
    pub fn from_gsettings(s: &str) -> Self {
        match s.trim() {
            "" | "disabled" => WindowActionKey::Disabled,
            "<Alt>" => WindowActionKey::Alt,
            "<Super>" => WindowActionKey::Super,
            other => other
                .parse()
                .unwrap_or_else(|_| WindowActionKey::Custom(other.to_string())),
        }
    }

    pub fn label(&self) -> &str {
        match self {
            WindowActionKey::Disabled => "Disabled",
            WindowActionKey::Alt => "Alt",
            WindowActionKey::Super => "Super",
            WindowActionKey::Custom(s) => s.as_str(),
        }
    }
}

impl Serialize for WindowActionKey {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for WindowActionKey {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        let raw = String::deserialize(deserializer)?;
        Ok(WindowActionKey::from_gsettings(&raw))
    }
}

impl fmt::Display for WindowActionKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for WindowActionKey {
    type Err = LinomeError;

    fn from_str(s: &str) -> Result<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "disabled" | "none" | "" => Ok(WindowActionKey::Disabled),
            "alt" | "<alt>" => Ok(WindowActionKey::Alt),
            "super" | "<super>" => Ok(WindowActionKey::Super),
            other => Err(LinomeError::InvalidValue {
                key: "windows.action-key".to_string(),
                value: other.to_string(),
            }),
        }
    }
}

/// Window focus mode matching GNOME Tweaks options.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum FocusMode {
    #[default]
    Click,
    Sloppy,
    Mouse,
}

impl FocusMode {
    pub const ALL: &'static [FocusMode] = &[FocusMode::Click, FocusMode::Sloppy, FocusMode::Mouse];

    pub fn as_str(self) -> &'static str {
        match self {
            FocusMode::Click => "click",
            FocusMode::Sloppy => "sloppy",
            FocusMode::Mouse => "mouse",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            FocusMode::Click => "Click to Focus",
            FocusMode::Sloppy => "Focus on Hover",
            FocusMode::Mouse => "Focus Follows Mouse",
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            FocusMode::Click => "Windows are focused when they are clicked.",
            FocusMode::Sloppy => {
                "Window is focused when hovered with the pointer. Windows remain focused when the desktop is hovered."
            }
            FocusMode::Mouse => {
                "Window is focused when hovered with the pointer. Hovering the desktop removes focus from the previous window."
            }
        }
    }
}

impl fmt::Display for FocusMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for FocusMode {
    type Err = LinomeError;

    fn from_str(s: &str) -> Result<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "click" => Ok(FocusMode::Click),
            "sloppy" => Ok(FocusMode::Sloppy),
            "mouse" => Ok(FocusMode::Mouse),
            other => Err(LinomeError::InvalidValue {
                key: "windows.focus-mode".to_string(),
                value: other.to_string(),
            }),
        }
    }
}

/// Combined window management settings matching GNOME Tweaks' Windows page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WindowsConfig {
    pub double_click_action: TitlebarAction,
    pub middle_click_action: TitlebarAction,
    pub secondary_click_action: TitlebarAction,
    pub show_maximize_button: bool,
    pub show_minimize_button: bool,
    pub button_placement: ButtonPlacement,
    pub attach_modal_dialogs: bool,
    pub center_new_windows: bool,
    pub action_key: WindowActionKey,
    pub resize_with_secondary_click: bool,
    pub focus_mode: FocusMode,
    pub auto_raise: bool,
}

impl Default for WindowsConfig {
    fn default() -> Self {
        Self {
            double_click_action: TitlebarAction::ToggleMaximize,
            middle_click_action: TitlebarAction::Lower,
            secondary_click_action: TitlebarAction::Menu,
            show_maximize_button: false,
            show_minimize_button: false,
            button_placement: ButtonPlacement::Right,
            attach_modal_dialogs: true,
            center_new_windows: false,
            action_key: WindowActionKey::Super,
            resize_with_secondary_click: false,
            focus_mode: FocusMode::Click,
            auto_raise: false,
        }
    }
}

fn split_tokens(side: &str) -> Vec<&str> {
    side.split(',')
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .collect()
}

/// Parses a `org.gnome.desktop.wm.preferences button-layout` string into
/// `(show_minimize, show_maximize, placement)`.
pub fn parse_button_layout(raw: &str) -> (bool, bool, ButtonPlacement) {
    let (left, right) = raw.split_once(':').unwrap_or((raw, ""));
    let left_tokens = split_tokens(left);
    let right_tokens = split_tokens(right);

    let show_minimize = left_tokens.contains(&"minimize") || right_tokens.contains(&"minimize");
    let show_maximize = left_tokens.contains(&"maximize") || right_tokens.contains(&"maximize");

    let placement = if left_tokens.contains(&"close") {
        ButtonPlacement::Left
    } else {
        ButtonPlacement::Right
    };

    (show_minimize, show_maximize, placement)
}

/// Updates a `button-layout` string with the requested minimize/maximize toggles
/// and placement, always keeping `close` and preserving external tokens such as
/// `icon` and `appmenu`.
pub fn format_button_layout(
    current: &str,
    minimize: bool,
    maximize: bool,
    placement: ButtonPlacement,
) -> String {
    let (left, right) = current.split_once(':').unwrap_or((current, ""));
    let left_tokens = split_tokens(left);
    let right_tokens = split_tokens(right);

    let (group_tokens, other_tokens) = if left_tokens.contains(&"close") {
        (left_tokens, right_tokens)
    } else if right_tokens.contains(&"close") {
        (right_tokens, left_tokens)
    } else {
        // Fallback when `close` is absent: keep non-window-button tokens on the opposite side.
        let others: Vec<&str> = left_tokens
            .into_iter()
            .chain(right_tokens)
            .filter(|t| !matches!(*t, "minimize" | "maximize" | "close"))
            .collect();
        (Vec::new(), others)
    };

    let has_appmenu_in_group = group_tokens.contains(&"appmenu");
    let mut extras: Vec<&str> = other_tokens
        .into_iter()
        .filter(|t| !matches!(*t, "minimize" | "maximize" | "close"))
        .collect();
    for token in group_tokens {
        if !matches!(token, "appmenu" | "minimize" | "maximize" | "close")
            && !extras.contains(&token)
        {
            extras.push(token);
        }
    }

    let mut buttons = Vec::with_capacity(4);
    match placement {
        ButtonPlacement::Right => {
            if has_appmenu_in_group {
                buttons.push("appmenu");
            }
            if minimize {
                buttons.push("minimize");
            }
            if maximize {
                buttons.push("maximize");
            }
            buttons.push("close");
            format!("{}:{}", extras.join(","), buttons.join(","))
        }
        ButtonPlacement::Left => {
            buttons.push("close");
            if minimize {
                buttons.push("minimize");
            }
            if maximize {
                buttons.push("maximize");
            }
            if has_appmenu_in_group {
                buttons.push("appmenu");
            }
            format!("{}:{}", buttons.join(","), extras.join(","))
        }
    }
}
