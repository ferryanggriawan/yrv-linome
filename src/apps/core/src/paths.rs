use std::path::PathBuf;

use directories::ProjectDirs;

use crate::error::{LinomeError, Result};

pub fn project_dirs() -> Result<ProjectDirs> {
    ProjectDirs::from("com", "yrv", "linome").ok_or_else(|| {
        LinomeError::Validation("unable to determine XDG project directories".to_string())
    })
}

pub fn config_dir() -> Result<PathBuf> {
    Ok(project_dirs()?.config_dir().to_path_buf())
}

pub fn data_local_dir() -> Result<PathBuf> {
    Ok(project_dirs()?.data_local_dir().to_path_buf())
}

/// Resolves a system binary preferring `/usr/bin/<name>` before falling back to `PATH`.
pub fn resolve_system_binary(name: &str) -> PathBuf {
    let sys_path = PathBuf::from(format!("/usr/bin/{name}"));
    if sys_path.is_file() {
        sys_path
    } else {
        PathBuf::from(name)
    }
}
