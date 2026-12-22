use std::fs;
use std::path::{Path, PathBuf};

use crate::error::{LinomeError, Result};
use crate::paths;
use crate::snapshot::{list_toml_stems, validate_id, DesktopSnapshot};

#[derive(Debug, Clone)]
pub struct PresetManager {
    presets_dir: PathBuf,
}

impl PresetManager {
    pub fn new() -> Result<Self> {
        Ok(Self {
            presets_dir: paths::config_dir()?.join("presets"),
        })
    }

    pub fn with_dir(presets_dir: PathBuf) -> Self {
        Self { presets_dir }
    }

    pub fn presets_dir(&self) -> &Path {
        &self.presets_dir
    }

    fn preset_path(&self, name: &str) -> Result<PathBuf> {
        validate_id(name)?;
        Ok(self.presets_dir.join(format!("{name}.toml")))
    }

    pub fn list_presets(&self) -> Result<Vec<String>> {
        list_toml_stems(&self.presets_dir)
    }

    pub fn save_preset(&self, name: &str, snapshot: &DesktopSnapshot) -> Result<PathBuf> {
        let path = self.preset_path(name)?;
        fs::create_dir_all(&self.presets_dir)?;
        let mut named = snapshot.clone();
        named.name = Some(name.to_string());
        fs::write(&path, named.to_toml()?)?;
        Ok(path)
    }

    pub fn load_preset(&self, name: &str) -> Result<DesktopSnapshot> {
        let path = self.preset_path(name)?;
        if !path.is_file() {
            return Err(LinomeError::NotFound(format!("preset '{name}'")));
        }
        let content = fs::read_to_string(path)?;
        DesktopSnapshot::from_toml(&content)
    }

    pub fn delete_preset(&self, name: &str) -> Result<()> {
        let path = self.preset_path(name)?;
        if !path.is_file() {
            return Err(LinomeError::NotFound(format!("preset '{name}'")));
        }
        fs::remove_file(path)?;
        Ok(())
    }
}
