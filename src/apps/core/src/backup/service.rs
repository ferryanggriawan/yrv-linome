use std::fs;
use std::path::{Path, PathBuf};

use chrono::Utc;

use crate::error::{LinomeError, Result};
use crate::paths;
use crate::snapshot::{list_toml_stems, validate_id, DesktopSnapshot};

pub const DEFAULT_MAX_BACKUPS: usize = 20;

#[derive(Debug, Clone)]
pub struct BackupManager {
    backups_dir: PathBuf,
}

impl BackupManager {
    pub fn new() -> Result<Self> {
        Ok(Self {
            backups_dir: paths::data_local_dir()?.join("backups"),
        })
    }

    pub fn with_dir(backups_dir: PathBuf) -> Self {
        Self { backups_dir }
    }

    pub fn backups_dir(&self) -> &Path {
        &self.backups_dir
    }

    fn backup_path(&self, id: &str) -> Result<PathBuf> {
        validate_id(id)?;
        Ok(self.backups_dir.join(format!("{id}.toml")))
    }

    /// Lists backups newest-first.
    pub fn list_backups(&self) -> Result<Vec<String>> {
        let mut names = list_toml_stems(&self.backups_dir)?;
        names.reverse();
        Ok(names)
    }

    pub fn save_backup(&self, snapshot: &DesktopSnapshot) -> Result<String> {
        fs::create_dir_all(&self.backups_dir)?;
        let base_id = Utc::now().format("%Y%m%d_%H%M%S_%3f").to_string();
        let mut id = base_id.clone();
        let mut suffix = 1u32;
        while self.backups_dir.join(format!("{id}.toml")).exists() {
            id = format!("{base_id}_{suffix}");
            suffix += 1;
        }
        let path = self.backup_path(&id)?;
        fs::write(&path, snapshot.to_toml()?)?;
        self.prune_backups(DEFAULT_MAX_BACKUPS)?;
        Ok(id)
    }

    pub fn load_backup(&self, id: &str) -> Result<DesktopSnapshot> {
        let path = self.backup_path(id)?;
        if !path.is_file() {
            return Err(LinomeError::NotFound(format!("backup '{id}'")));
        }
        let content = fs::read_to_string(path)?;
        DesktopSnapshot::from_toml(&content)
    }

    pub fn prune_backups(&self, max_keep: usize) -> Result<usize> {
        let backups = self.list_backups()?;
        let mut removed = 0usize;
        for id in backups.into_iter().skip(max_keep) {
            let path = self.backup_path(&id)?;
            if path.is_file() {
                fs::remove_file(path)?;
                removed += 1;
            }
        }
        Ok(removed)
    }
}
