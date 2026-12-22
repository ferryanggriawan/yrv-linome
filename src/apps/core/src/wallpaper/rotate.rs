use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::error::{LinomeError, Result};
use crate::paths;
use super::sync::{
    default_download_dir, format_systemd_exec_start, resolve_linome_cli_path, run_systemctl_user,
};

pub const ROTATE_CONFIG_FILE: &str = "wallpaper-rotate.toml";
pub const ROTATE_SERVICE_NAME: &str = "linome-wallpaper-rotate.service";
pub const ROTATE_TIMER_NAME: &str = "linome-wallpaper-rotate.timer";
pub const MIN_INTERVAL_MINUTES: u32 = 1;
pub const MAX_INTERVAL_MINUTES: u32 = 1440;

const IMAGE_EXTENSIONS: &[&str] = &["jpg", "jpeg", "png", "webp", "bmp", "avif"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RotationOrder {
    Random,
    Sequential,
}

impl RotationOrder {
    pub const ALL: &'static [RotationOrder] = &[RotationOrder::Random, RotationOrder::Sequential];

    pub fn as_str(self) -> &'static str {
        match self {
            RotationOrder::Random => "random",
            RotationOrder::Sequential => "sequential",
        }
    }
}

impl fmt::Display for RotationOrder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for RotationOrder {
    type Err = LinomeError;

    fn from_str(s: &str) -> Result<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "random" => Ok(RotationOrder::Random),
            "sequential" => Ok(RotationOrder::Sequential),
            other => Err(LinomeError::InvalidValue {
                key: "rotation.order".to_string(),
                value: other.to_string(),
            }),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct WallpaperRotateConfig {
    pub enabled: bool,
    pub folder: PathBuf,
    pub interval_minutes: u32,
    pub order: RotationOrder,
    pub last_applied: Option<PathBuf>,
}

impl Default for WallpaperRotateConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            folder: default_download_dir(),
            interval_minutes: 30,
            order: RotationOrder::Random,
            last_applied: None,
        }
    }
}

impl WallpaperRotateConfig {
    pub fn validate(&self) -> Result<()> {
        if !(MIN_INTERVAL_MINUTES..=MAX_INTERVAL_MINUTES).contains(&self.interval_minutes) {
            return Err(LinomeError::Validation(format!(
                "interval_minutes must be between {MIN_INTERVAL_MINUTES} and {MAX_INTERVAL_MINUTES}"
            )));
        }
        if self.folder.as_os_str().is_empty() {
            return Err(LinomeError::Validation(
                "rotation folder cannot be empty".to_string(),
            ));
        }
        Ok(())
    }
}

pub fn default_rotate_config_path() -> Result<PathBuf> {
    Ok(paths::config_dir()?.join(ROTATE_CONFIG_FILE))
}

pub fn load_rotate_config(path: &Path) -> Result<WallpaperRotateConfig> {
    if !path.exists() {
        return Ok(WallpaperRotateConfig::default());
    }
    let content = fs::read_to_string(path)?;
    let cfg: WallpaperRotateConfig = toml::from_str(&content)?;
    Ok(cfg)
}

pub fn save_rotate_config(path: &Path, cfg: &WallpaperRotateConfig) -> Result<()> {
    cfg.validate()?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let content = toml::to_string_pretty(cfg)?;
    fs::write(path, content)?;
    Ok(())
}

pub fn list_folder_images(folder: &Path) -> Result<Vec<PathBuf>> {
    if !folder.is_dir() {
        return Err(LinomeError::Validation(format!(
            "wallpaper folder does not exist or is not a directory: {}",
            folder.display()
        )));
    }

    let mut paths = Vec::new();
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let is_image = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| IMAGE_EXTENSIONS.contains(&e.to_ascii_lowercase().as_str()))
            .unwrap_or(false);
        if is_image {
            paths.push(path);
        }
    }
    paths.sort();
    Ok(paths)
}

pub fn pick_next_image(
    images: &[PathBuf],
    order: RotationOrder,
    last_applied: Option<&Path>,
    seed: u64,
) -> Option<PathBuf> {
    if images.is_empty() {
        return None;
    }

    match order {
        RotationOrder::Sequential => {
            if let Some(last) = last_applied {
                if let Some(idx) = images.iter().position(|p| p.as_path() == last) {
                    return Some(images[(idx + 1) % images.len()].clone());
                }
            }
            Some(images[0].clone())
        }
        RotationOrder::Random => {
            if images.len() == 1 {
                return Some(images[0].clone());
            }
            let candidates: Vec<&PathBuf> = images
                .iter()
                .filter(|p| last_applied.map(|l| p.as_path() != l).unwrap_or(true))
                .collect();
            if candidates.is_empty() {
                Some(images[(seed as usize) % images.len()].clone())
            } else {
                Some(candidates[(seed as usize) % candidates.len()].clone())
            }
        }
    }
}

pub fn render_rotate_systemd_service(linome_bin: &Path) -> Result<String> {
    let exec_start = format_systemd_exec_start(linome_bin, "wallpaper rotate")?;
    Ok(format!(
        "[Unit]\n\
Description=Linome wallpaper folder rotation\n\
\n\
[Service]\n\
Type=oneshot\n\
{exec_start}\n"
    ))
}

pub fn render_rotate_systemd_timer(interval_minutes: u32) -> String {
    let interval = interval_minutes.clamp(MIN_INTERVAL_MINUTES, MAX_INTERVAL_MINUTES);
    format!(
        "[Unit]\n\
Description=Rotate Linome wallpaper periodically\n\
\n\
[Timer]\n\
OnBootSec=1m\n\
OnUnitActiveSec={interval}m\n\
\n\
[Install]\n\
WantedBy=timers.target\n"
    )
}

pub fn apply_rotate_systemd_timer(enabled: bool, interval_minutes: u32) -> Result<()> {
    let base_dirs = directories::BaseDirs::new().ok_or_else(|| {
        LinomeError::Validation("unable to determine user config directory".to_string())
    })?;
    let unit_dir = base_dirs.config_dir().join("systemd").join("user");
    let service_path = unit_dir.join(ROTATE_SERVICE_NAME);
    let timer_path = unit_dir.join(ROTATE_TIMER_NAME);

    if enabled {
        fs::create_dir_all(&unit_dir)?;
        let bin = resolve_linome_cli_path()?;
        fs::write(&service_path, render_rotate_systemd_service(&bin)?)?;
        fs::write(&timer_path, render_rotate_systemd_timer(interval_minutes))?;

        run_systemctl_user(&["daemon-reload"])?;
        run_systemctl_user(&["enable", "--now", ROTATE_TIMER_NAME])?;
    } else if timer_path.exists() {
        let _ = run_systemctl_user(&["disable", "--now", ROTATE_TIMER_NAME]);
    }
    Ok(())
}
