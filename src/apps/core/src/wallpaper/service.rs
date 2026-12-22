use std::fmt;
use std::path::Path;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::backend::{get_string, set_string, SettingsStore};
use crate::error::{LinomeError, Result};

pub const SCHEMA_BACKGROUND: &str = "org.gnome.desktop.background";
pub const KEY_PICTURE_URI: &str = "picture-uri";
pub const KEY_PICTURE_URI_DARK: &str = "picture-uri-dark";
pub const KEY_PICTURE_OPTIONS: &str = "picture-options";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PictureOption {
    None,
    Wallpaper,
    Centered,
    Scaled,
    Stretched,
    Zoom,
    Spanned,
}

impl PictureOption {
    pub const ALL: &'static [PictureOption] = &[
        PictureOption::None,
        PictureOption::Wallpaper,
        PictureOption::Centered,
        PictureOption::Scaled,
        PictureOption::Stretched,
        PictureOption::Zoom,
        PictureOption::Spanned,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            PictureOption::None => "none",
            PictureOption::Wallpaper => "wallpaper",
            PictureOption::Centered => "centered",
            PictureOption::Scaled => "scaled",
            PictureOption::Stretched => "stretched",
            PictureOption::Zoom => "zoom",
            PictureOption::Spanned => "spanned",
        }
    }
}

impl fmt::Display for PictureOption {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for PictureOption {
    type Err = LinomeError;

    fn from_str(s: &str) -> Result<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "none" => Ok(PictureOption::None),
            "wallpaper" => Ok(PictureOption::Wallpaper),
            "centered" => Ok(PictureOption::Centered),
            "scaled" => Ok(PictureOption::Scaled),
            "stretched" => Ok(PictureOption::Stretched),
            "zoom" => Ok(PictureOption::Zoom),
            "spanned" => Ok(PictureOption::Spanned),
            other => Err(LinomeError::InvalidValue {
                key: format!("{SCHEMA_BACKGROUND}.{KEY_PICTURE_OPTIONS}"),
                value: other.to_string(),
            }),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WallpaperConfig {
    pub picture_uri: String,
    pub picture_uri_dark: String,
    pub picture_options: PictureOption,
}

/// Converts a filesystem path or `file://` URI into a `file://` URI string.
pub fn path_to_file_uri(input: &str) -> String {
    let trimmed = input.trim();
    if trimmed.starts_with("file://") {
        return trimmed.to_string();
    }

    let path = Path::new(trimmed);
    let abs = if path.is_absolute() {
        path.to_path_buf()
    } else if let Ok(canon) = std::fs::canonicalize(path) {
        canon
    } else if let Ok(cwd) = std::env::current_dir() {
        cwd.join(path)
    } else {
        path.to_path_buf()
    };

    let raw = abs.to_string_lossy();
    let encoded = percent_encode_path(&raw);
    format!("file://{encoded}")
}

fn percent_encode_path(path: &str) -> String {
    let mut out = String::with_capacity(path.len());
    for byte in path.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b'/' => {
                out.push(byte as char)
            }
            b => {
                out.push('%');
                out.push_str(&format!("{b:02X}"));
            }
        }
    }
    out
}

pub fn get_wallpaper(store: &dyn SettingsStore) -> Result<WallpaperConfig> {
    let picture_uri = get_string(store, SCHEMA_BACKGROUND, KEY_PICTURE_URI)?;
    let picture_uri_dark = get_string(store, SCHEMA_BACKGROUND, KEY_PICTURE_URI_DARK)?;
    let options_raw = get_string(store, SCHEMA_BACKGROUND, KEY_PICTURE_OPTIONS)?;
    let picture_options = PictureOption::from_str(&options_raw)?;

    Ok(WallpaperConfig {
        picture_uri,
        picture_uri_dark,
        picture_options,
    })
}

pub fn set_wallpaper(store: &dyn SettingsStore, config: &WallpaperConfig) -> Result<()> {
    let light_uri = path_to_file_uri(&config.picture_uri);
    let dark_uri = path_to_file_uri(&config.picture_uri_dark);

    set_string(store, SCHEMA_BACKGROUND, KEY_PICTURE_URI, &light_uri)?;
    set_string(store, SCHEMA_BACKGROUND, KEY_PICTURE_URI_DARK, &dark_uri)?;
    set_string(
        store,
        SCHEMA_BACKGROUND,
        KEY_PICTURE_OPTIONS,
        config.picture_options.as_str(),
    )?;
    Ok(())
}
