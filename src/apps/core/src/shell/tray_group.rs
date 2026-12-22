use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::{Deserialize, Serialize};

use super::types::{
    default_tray_drawer_columns, default_tray_drawer_padding, default_tray_icon_padding,
    ShellConfig, TrayGroupConfig, TrayGroupMode, MAX_TRAY_DRAWER_COLUMNS, MAX_TRAY_DRAWER_PADDING,
    MAX_TRAY_ICON_PADDING, MIN_TRAY_DRAWER_COLUMNS,
};
use crate::backend::SettingsStore;
use crate::error::{LinomeError, Result};
use crate::paths;

pub const EXT_LINOME_TRAY_GROUP: &str = "linome-tray-group@yrv";

const TRAY_EXT_METADATA_JSON: &str =
    include_str!("../../assets/extensions/linome-tray-group@yrv/metadata.json");
const TRAY_EXT_EXTENSION_JS: &str =
    include_str!("../../assets/extensions/linome-tray-group@yrv/extension.js");
const TRAY_EXT_STYLESHEET_CSS: &str =
    include_str!("../../assets/extensions/linome-tray-group@yrv/stylesheet.css");

pub fn parse_pinned_list(raw: &str) -> Vec<String> {
    let mut out = Vec::new();
    for part in raw.split(',') {
        let trimmed = part.trim();
        if trimmed.is_empty() {
            continue;
        }
        if !out
            .iter()
            .any(|existing: &String| existing.eq_ignore_ascii_case(trimmed))
        {
            out.push(trimmed.to_string());
        }
    }
    out
}

pub fn format_pinned_list(items: &[String]) -> String {
    items.join(", ")
}

#[derive(Debug, Serialize, Deserialize)]
struct TrayGroupFilePayload {
    mode: TrayGroupMode,
    pinned: Vec<String>,
    #[serde(default = "default_tray_drawer_padding")]
    drawer_padding: u32,
    #[serde(default = "default_tray_icon_padding")]
    icon_padding: u32,
    #[serde(default = "default_tray_drawer_columns")]
    drawer_columns: u32,
}

pub fn default_tray_group_config_path() -> Result<PathBuf> {
    Ok(paths::config_dir()?.join("tray-group.json"))
}

pub(super) fn tray_group_config_path_from_style(style_config_path: Option<&Path>) -> Option<PathBuf> {
    style_config_path
        .and_then(|p| p.parent())
        .map(|dir| dir.join("tray-group.json"))
}

pub fn load_tray_group_config(path: &Path) -> Result<TrayGroupConfig> {
    if !path.is_file() {
        return Ok(TrayGroupConfig::default());
    }
    let raw = fs::read_to_string(path)?;
    let parsed: TrayGroupFilePayload = serde_json::from_str(&raw)
        .map_err(|e| LinomeError::Validation(format!("invalid tray group JSON: {e}")))?;
    Ok(TrayGroupConfig {
        enabled: false,
        mode: parsed.mode,
        pinned: parsed.pinned,
        drawer_padding: parsed.drawer_padding.min(MAX_TRAY_DRAWER_PADDING),
        icon_padding: parsed.icon_padding.min(MAX_TRAY_ICON_PADDING),
        drawer_columns: parsed
            .drawer_columns
            .clamp(MIN_TRAY_DRAWER_COLUMNS, MAX_TRAY_DRAWER_COLUMNS),
    })
}

pub fn save_tray_group_config(path: &Path, cfg: &TrayGroupConfig) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let payload = TrayGroupFilePayload {
        mode: cfg.mode,
        pinned: cfg.pinned.clone(),
        drawer_padding: cfg.drawer_padding,
        icon_padding: cfg.icon_padding,
        drawer_columns: cfg.drawer_columns,
    };
    let content = serde_json::to_string_pretty(&payload)
        .map_err(|e| LinomeError::Validation(format!("failed to serialize tray group JSON: {e}")))?;
    fs::write(path, content)?;
    Ok(())
}

pub fn install_tray_group_extension(home_dir: &Path) -> Result<PathBuf> {
    let ext_dir = home_dir
        .join(".local/share/gnome-shell/extensions")
        .join(EXT_LINOME_TRAY_GROUP);
    fs::create_dir_all(&ext_dir)?;
    fs::write(ext_dir.join("metadata.json"), TRAY_EXT_METADATA_JSON)?;
    fs::write(ext_dir.join("extension.js"), TRAY_EXT_EXTENSION_JS)?;
    fs::write(ext_dir.join("stylesheet.css"), TRAY_EXT_STYLESHEET_CSS)?;
    Ok(ext_dir)
}

pub fn is_extension_loaded_by_shell(uuid: &str) -> bool {
    Command::new(paths::resolve_system_binary("gnome-extensions"))
        .args(["info", uuid])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

pub fn tray_group_needs_relogin(store: &dyn SettingsStore, config: &ShellConfig) -> bool {
    store.is_system_store()
        && config.tray_group.enabled
        && !is_extension_loaded_by_shell(EXT_LINOME_TRAY_GROUP)
}
