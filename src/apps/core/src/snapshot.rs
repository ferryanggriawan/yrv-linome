use std::fs;
use std::path::Path;

use chrono::Utc;
use serde::{Deserialize, Serialize};

use crate::appearance::AppearanceConfig;
use crate::error::{LinomeError, Result};
use crate::fonts::FontsConfig;
use crate::notifications::NotificationsConfig;
use crate::shell::ShellConfig;
use crate::wallpaper::WallpaperConfig;
use crate::windows::WindowsConfig;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DesktopSnapshot {
    pub name: Option<String>,
    pub created_at: String,
    pub wallpaper: WallpaperConfig,
    pub appearance: AppearanceConfig,
    pub fonts: FontsConfig,
    pub notifications: NotificationsConfig,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shell: Option<ShellConfig>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub windows: Option<WindowsConfig>,
}

impl DesktopSnapshot {
    pub fn new(
        name: Option<String>,
        wallpaper: WallpaperConfig,
        appearance: AppearanceConfig,
        fonts: FontsConfig,
        notifications: NotificationsConfig,
    ) -> Self {
        Self {
            name,
            created_at: Utc::now().to_rfc3339(),
            wallpaper,
            appearance,
            fonts,
            notifications,
            shell: None,
            windows: None,
        }
    }

    pub fn with_shell(mut self, shell: ShellConfig) -> Self {
        self.shell = Some(shell);
        self
    }

    pub fn with_windows(mut self, windows: WindowsConfig) -> Self {
        self.windows = Some(windows);
        self
    }

    pub fn to_toml(&self) -> Result<String> {
        Ok(toml::to_string_pretty(self)?)
    }

    pub fn from_toml(content: &str) -> Result<Self> {
        Ok(toml::from_str(content)?)
    }
}

/// Validates a preset or backup identifier to prevent path traversal.
pub fn validate_id(name: &str) -> Result<()> {
    let valid = !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    if !valid {
        return Err(LinomeError::Validation(format!(
            "invalid name '{name}': use only ASCII letters, digits, '-' or '_'"
        )));
    }
    Ok(())
}

pub(crate) fn list_toml_stems(dir: &Path) -> Result<Vec<String>> {
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let mut names = Vec::new();
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_file() && path.extension().and_then(|e| e.to_str()) == Some("toml") {
            if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                names.push(stem.to_string());
            }
        }
    }
    names.sort();
    Ok(names)
}
