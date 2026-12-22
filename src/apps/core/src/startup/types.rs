use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// A user autostart entry stored in `~/.config/autostart/*.desktop`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StartupApp {
    pub id: String,
    pub name: String,
    pub exec: String,
    pub comment: Option<String>,
    pub icon: Option<String>,
    pub enabled: bool,
    pub path: PathBuf,
}

/// An installed desktop application discovered from XDG application directories.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DesktopAppInfo {
    pub id: String,
    pub name: String,
    pub exec: String,
    pub comment: Option<String>,
    pub icon: Option<String>,
    pub path: PathBuf,
}

/// Request payload for creating a custom startup command `.desktop` file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CustomStartupRequest {
    pub name: String,
    pub exec: String,
    pub comment: Option<String>,
}
