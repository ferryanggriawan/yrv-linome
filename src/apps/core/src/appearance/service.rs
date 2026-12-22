use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::backend::{get_string, set_string, SettingsStore};
use crate::error::{LinomeError, Result};

pub const SCHEMA_INTERFACE: &str = "org.gnome.desktop.interface";
pub const KEY_COLOR_SCHEME: &str = "color-scheme";
pub const KEY_ACCENT_COLOR: &str = "accent-color";
pub const KEY_GTK_THEME: &str = "gtk-theme";
pub const KEY_ICON_THEME: &str = "icon-theme";
pub const KEY_CURSOR_THEME: &str = "cursor-theme";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ColorScheme {
    Default,
    PreferDark,
    PreferLight,
}

impl ColorScheme {
    pub const ALL: &'static [ColorScheme] = &[
        ColorScheme::Default,
        ColorScheme::PreferDark,
        ColorScheme::PreferLight,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            ColorScheme::Default => "default",
            ColorScheme::PreferDark => "prefer-dark",
            ColorScheme::PreferLight => "prefer-light",
        }
    }
}

impl fmt::Display for ColorScheme {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for ColorScheme {
    type Err = LinomeError;

    fn from_str(s: &str) -> Result<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "default" => Ok(ColorScheme::Default),
            "prefer-dark" => Ok(ColorScheme::PreferDark),
            "prefer-light" => Ok(ColorScheme::PreferLight),
            other => Err(LinomeError::InvalidValue {
                key: format!("{SCHEMA_INTERFACE}.{KEY_COLOR_SCHEME}"),
                value: other.to_string(),
            }),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AccentColor {
    Blue,
    Teal,
    Green,
    Yellow,
    Orange,
    Red,
    Pink,
    Purple,
    Slate,
    Brown,
}

impl AccentColor {
    pub const ALL: &'static [AccentColor] = &[
        AccentColor::Blue,
        AccentColor::Teal,
        AccentColor::Green,
        AccentColor::Yellow,
        AccentColor::Orange,
        AccentColor::Red,
        AccentColor::Pink,
        AccentColor::Purple,
        AccentColor::Slate,
        AccentColor::Brown,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            AccentColor::Blue => "blue",
            AccentColor::Teal => "teal",
            AccentColor::Green => "green",
            AccentColor::Yellow => "yellow",
            AccentColor::Orange => "orange",
            AccentColor::Red => "red",
            AccentColor::Pink => "pink",
            AccentColor::Purple => "purple",
            AccentColor::Slate => "slate",
            AccentColor::Brown => "brown",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            AccentColor::Blue => "Blue",
            AccentColor::Teal => "Teal",
            AccentColor::Green => "Green",
            AccentColor::Yellow => "Yellow",
            AccentColor::Orange => "Orange",
            AccentColor::Red => "Red",
            AccentColor::Pink => "Pink",
            AccentColor::Purple => "Purple",
            AccentColor::Slate => "Slate",
            AccentColor::Brown => "Brown",
        }
    }

    pub fn hex(self) -> &'static str {
        match self {
            AccentColor::Blue => "#3584e4",
            AccentColor::Teal => "#2190a4",
            AccentColor::Green => "#3a944a",
            AccentColor::Yellow => "#c88800",
            AccentColor::Orange => "#ed5b00",
            AccentColor::Red => "#e62d42",
            AccentColor::Pink => "#d56199",
            AccentColor::Purple => "#9141ac",
            AccentColor::Slate => "#6f8396",
            AccentColor::Brown => "#986a44",
        }
    }
}

impl fmt::Display for AccentColor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for AccentColor {
    type Err = LinomeError;

    fn from_str(s: &str) -> Result<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "blue" => Ok(AccentColor::Blue),
            "teal" => Ok(AccentColor::Teal),
            "green" => Ok(AccentColor::Green),
            "yellow" => Ok(AccentColor::Yellow),
            "orange" => Ok(AccentColor::Orange),
            "red" => Ok(AccentColor::Red),
            "pink" => Ok(AccentColor::Pink),
            "purple" => Ok(AccentColor::Purple),
            "slate" => Ok(AccentColor::Slate),
            "brown" => Ok(AccentColor::Brown),
            other => Err(LinomeError::InvalidValue {
                key: format!("{SCHEMA_INTERFACE}.{KEY_ACCENT_COLOR}"),
                value: other.to_string(),
            }),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppearanceConfig {
    pub color_scheme: ColorScheme,
    pub accent_color: AccentColor,
    pub gtk_theme: String,
    pub icon_theme: String,
    pub cursor_theme: String,
}

pub fn get_appearance(store: &dyn SettingsStore) -> Result<AppearanceConfig> {
    let color_scheme = ColorScheme::from_str(&get_string(store, SCHEMA_INTERFACE, KEY_COLOR_SCHEME)?)?;
    let accent_color = AccentColor::from_str(&get_string(store, SCHEMA_INTERFACE, KEY_ACCENT_COLOR)?)?;
    let gtk_theme = get_string(store, SCHEMA_INTERFACE, KEY_GTK_THEME)?;
    let icon_theme = get_string(store, SCHEMA_INTERFACE, KEY_ICON_THEME)?;
    let cursor_theme = get_string(store, SCHEMA_INTERFACE, KEY_CURSOR_THEME)?;

    Ok(AppearanceConfig {
        color_scheme,
        accent_color,
        gtk_theme,
        icon_theme,
        cursor_theme,
    })
}

pub fn set_appearance(store: &dyn SettingsStore, config: &AppearanceConfig) -> Result<()> {
    set_string(
        store,
        SCHEMA_INTERFACE,
        KEY_COLOR_SCHEME,
        config.color_scheme.as_str(),
    )?;
    set_string(
        store,
        SCHEMA_INTERFACE,
        KEY_ACCENT_COLOR,
        config.accent_color.as_str(),
    )?;
    set_string(store, SCHEMA_INTERFACE, KEY_GTK_THEME, &config.gtk_theme)?;
    set_string(store, SCHEMA_INTERFACE, KEY_ICON_THEME, &config.icon_theme)?;
    set_string(
        store,
        SCHEMA_INTERFACE,
        KEY_CURSOR_THEME,
        &config.cursor_theme,
    )?;
    Ok(())
}

pub fn set_color_scheme(store: &dyn SettingsStore, scheme: ColorScheme) -> Result<()> {
    set_string(store, SCHEMA_INTERFACE, KEY_COLOR_SCHEME, scheme.as_str())
}

pub fn set_accent_color(store: &dyn SettingsStore, accent: AccentColor) -> Result<()> {
    set_string(store, SCHEMA_INTERFACE, KEY_ACCENT_COLOR, accent.as_str())
}

/// Infers matching GNOME color scheme and accent color from a GTK theme name.
pub fn infer_theme_style(gtk_theme: &str) -> (Option<ColorScheme>, Option<AccentColor>) {
    let lower = gtk_theme.trim().to_ascii_lowercase();
    if lower.is_empty() || lower == "emacs" {
        return (None, None);
    }

    let (base, scheme) = if let Some(stripped) = lower.strip_suffix("-dark") {
        (stripped, Some(ColorScheme::PreferDark))
    } else if let Some(stripped) = lower.strip_suffix("_dark") {
        (stripped, Some(ColorScheme::PreferDark))
    } else if lower == "dark" {
        (lower.as_str(), Some(ColorScheme::PreferDark))
    } else {
        (lower.as_str(), Some(ColorScheme::Default))
    };

    let accent = match base {
        "yaru" => Some(AccentColor::Orange),
        "yaru-blue" => Some(AccentColor::Blue),
        "yaru-prussiangreen" => Some(AccentColor::Teal),
        "yaru-sage" | "yaru-olive" => Some(AccentColor::Green),
        "yaru-yellow" => Some(AccentColor::Yellow),
        "yaru-red" => Some(AccentColor::Red),
        "yaru-magenta" => Some(AccentColor::Pink),
        "yaru-purple" => Some(AccentColor::Purple),
        "yaru-wartybrown" => Some(AccentColor::Brown),
        "adwaita" | "breeze" => Some(AccentColor::Blue),
        _ => base
            .split(['-', '_'])
            .find_map(|token| match token {
                "blue" => Some(AccentColor::Blue),
                "teal" => Some(AccentColor::Teal),
                "green" => Some(AccentColor::Green),
                "yellow" => Some(AccentColor::Yellow),
                "orange" => Some(AccentColor::Orange),
                "red" => Some(AccentColor::Red),
                "pink" => Some(AccentColor::Pink),
                "purple" => Some(AccentColor::Purple),
                "slate" => Some(AccentColor::Slate),
                "brown" => Some(AccentColor::Brown),
                _ => None,
            }),
    };

    (scheme, accent)
}

pub fn set_gtk_theme(store: &dyn SettingsStore, theme: &str) -> Result<()> {
    set_string(store, SCHEMA_INTERFACE, KEY_GTK_THEME, theme)
}

pub fn set_icon_theme(store: &dyn SettingsStore, theme: &str) -> Result<()> {
    set_string(store, SCHEMA_INTERFACE, KEY_ICON_THEME, theme)
}

pub fn set_cursor_theme(store: &dyn SettingsStore, theme: &str) -> Result<()> {
    set_string(store, SCHEMA_INTERFACE, KEY_CURSOR_THEME, theme)
}
