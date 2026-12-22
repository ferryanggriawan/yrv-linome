use std::io::{self, Read};
use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tempfile::Builder;

use crate::error::{LinomeError, Result};
use crate::paths;
use crate::shell::service::{
    EXT_DASH_TO_DOCK, EXT_DASH_TO_PANEL, EXT_UBUNTU_DOCK, EXT_USER_THEME,
};

pub const MAX_EXTENSION_ZIP_BYTES: u64 = 25 * 1024 * 1024;

pub(crate) fn validate_ego_download_path(path: &str) -> Result<&str> {
    if !path.starts_with('/') || path.starts_with("//") || path.chars().any(char::is_control) {
        return Err(LinomeError::Http(format!(
            "invalid extension download path from extensions.gnome.org: {path}"
        )));
    }
    Ok(path)
}

pub const EXT_APPINDICATOR: &str = "appindicatorsupport@rgcjonas.gmail.com";
pub const EXT_UBUNTU_APPINDICATORS: &str = "ubuntu-appindicators@ubuntu.com";

pub const MANAGED_EXTENSIONS: &[(&str, &str)] = &[
    (EXT_APPINDICATOR, "AppIndicator Support"),
    (EXT_USER_THEME, "User Themes"),
    (EXT_DASH_TO_DOCK, "Dash to Dock"),
    (EXT_DASH_TO_PANEL, "Dash to Panel"),
];

pub trait ExtensionBackend {
    fn has_gnome_extensions_cli(&self) -> bool;
    fn gnome_shell_major_version(&self) -> Result<String>;
    fn is_installed(&self, uuid: &str) -> bool;
    fn is_enabled(&self, uuid: &str) -> bool;
    fn install_from_ego(&self, uuid: &str, shell_version: &str) -> Result<()>;
    fn enable(&self, uuid: &str) -> Result<()>;
    fn disable(&self, uuid: &str) -> Result<()>;
}

pub struct SystemExtensionBackend;

impl SystemExtensionBackend {
    fn run_gnome_extensions(args: &[&str]) -> Result<()> {
        let output = Command::new(paths::resolve_system_binary("gnome-extensions"))
            .args(args)
            .output()?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
            let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
            let message = if !stderr.is_empty() { stderr } else { stdout };
            return Err(LinomeError::CommandFailed {
                command: format!("gnome-extensions {}", args.join(" ")),
                message,
            });
        }
        Ok(())
    }
}

impl ExtensionBackend for SystemExtensionBackend {
    fn has_gnome_extensions_cli(&self) -> bool {
        Command::new(paths::resolve_system_binary("gnome-extensions"))
            .arg("--version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    }

    fn gnome_shell_major_version(&self) -> Result<String> {
        let output = Command::new(paths::resolve_system_binary("gnome-shell"))
            .arg("--version")
            .output()
            .map_err(|e| {
                LinomeError::Validation(format!("could not execute gnome-shell --version: {e}"))
            })?;
        if !output.status.success() {
            return Err(LinomeError::CommandFailed {
                command: "gnome-shell --version".to_string(),
                message: String::from_utf8_lossy(&output.stderr).trim().to_string(),
            });
        }
        let stdout = String::from_utf8_lossy(&output.stdout);
        let version = stdout
            .split_whitespace()
            .nth(2)
            .and_then(|v| v.split('.').next())
            .filter(|v| !v.is_empty())
            .ok_or_else(|| {
                LinomeError::Validation(format!(
                    "could not determine GNOME Shell version from output: {}",
                    stdout.trim()
                ))
            })?;
        Ok(version.to_string())
    }

    fn is_installed(&self, uuid: &str) -> bool {
        if let Some(home) = std::env::var_os("HOME") {
            let user_dir = PathBuf::from(home)
                .join(".local/share/gnome-shell/extensions")
                .join(uuid);
            if user_dir.is_dir() {
                return true;
            }
        }
        let system_dir = PathBuf::from("/usr/share/gnome-shell/extensions").join(uuid);
        if system_dir.is_dir() {
            return true;
        }
        Command::new(paths::resolve_system_binary("gnome-extensions"))
            .args(["info", uuid])
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    }

    fn is_enabled(&self, uuid: &str) -> bool {
        Command::new(paths::resolve_system_binary("gnome-extensions"))
            .args(["list", "--enabled"])
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| {
                String::from_utf8_lossy(&o.stdout)
                    .lines()
                    .any(|line| line.trim() == uuid)
            })
            .unwrap_or(false)
    }

    fn install_from_ego(&self, uuid: &str, shell_version: &str) -> Result<()> {
        let agent = ureq::AgentBuilder::new()
            .timeout_connect(Duration::from_secs(15))
            .timeout_read(Duration::from_secs(30))
            .redirects(5)
            .user_agent("linome/0.1")
            .build();

        let info_url = format!(
            "https://extensions.gnome.org/extension-info/?uuid={uuid}&shell_version={shell_version}"
        );
        let resp = agent
            .get(&info_url)
            .call()
            .map_err(|e| LinomeError::Http(format!("failed to fetch metadata for {uuid}: {e}")))?;
        let json: serde_json::Value = resp
            .into_json()
            .map_err(|e| LinomeError::Http(format!("invalid metadata JSON for {uuid}: {e}")))?;
        let raw_download_path = json
            .get("download_url")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .ok_or_else(|| {
                LinomeError::Http(format!(
                    "no compatible download URL found for {uuid} on GNOME Shell {shell_version}"
                ))
            })?;
        let download_path = validate_ego_download_path(raw_download_path)?;

        let download_url = format!("https://extensions.gnome.org{download_path}");
        let zip_resp = agent
            .get(&download_url)
            .call()
            .map_err(|e| LinomeError::Http(format!("failed to download {uuid}: {e}")))?;

        let mut tmp_file = Builder::new().suffix(".zip").tempfile()?;
        let mut reader = zip_resp.into_reader().take(MAX_EXTENSION_ZIP_BYTES + 1);
        let copied = io::copy(&mut reader, &mut tmp_file)?;
        if copied > MAX_EXTENSION_ZIP_BYTES {
            return Err(LinomeError::Http(format!(
                "extension archive for {uuid} exceeds max allowed size ({MAX_EXTENSION_ZIP_BYTES} bytes)"
            )));
        }

        let path_str = tmp_file.path().to_string_lossy().to_string();
        Self::run_gnome_extensions(&["install", "--force", &path_str])
    }

    fn enable(&self, uuid: &str) -> Result<()> {
        Self::run_gnome_extensions(&["enable", uuid])
    }

    fn disable(&self, uuid: &str) -> Result<()> {
        Self::run_gnome_extensions(&["disable", uuid])
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtensionState {
    pub uuid: String,
    pub name: String,
    pub installed: bool,
    pub enabled: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetupStatus {
    pub gnome_shell_version: Option<String>,
    pub extensions: Vec<ExtensionState>,
    pub all_installed: bool,
}

impl SetupStatus {
    pub fn missing_names(&self) -> Vec<&str> {
        self.extensions
            .iter()
            .filter(|e| !e.installed)
            .map(|e| e.name.as_str())
            .collect()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ExtensionSetupOutcome {
    Installed,
    AlreadyInstalled,
    Skipped,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtensionActionOutcome {
    pub uuid: String,
    pub name: String,
    pub outcome: ExtensionSetupOutcome,
    pub enabled: bool,
    pub message: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetupReport {
    pub results: Vec<ExtensionActionOutcome>,
    pub needs_relogin: bool,
    pub status: SetupStatus,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RevertReport {
    pub appindicator_disabled: bool,
    pub ubuntu_appindicators_reenabled: bool,
    pub message: String,
}

pub fn check_extension_setup_with(backend: &dyn ExtensionBackend) -> SetupStatus {
    let gnome_shell_version = backend.gnome_shell_major_version().ok();
    let extensions: Vec<ExtensionState> = MANAGED_EXTENSIONS
        .iter()
        .map(|(uuid, name)| ExtensionState {
            uuid: (*uuid).to_string(),
            name: (*name).to_string(),
            installed: backend.is_installed(uuid),
            enabled: backend.is_enabled(uuid),
        })
        .collect();
    let all_installed = extensions.iter().all(|e| e.installed);
    SetupStatus {
        gnome_shell_version,
        extensions,
        all_installed,
    }
}

pub fn check_extension_setup() -> SetupStatus {
    check_extension_setup_with(&SystemExtensionBackend)
}

fn ensure_installed(
    backend: &dyn ExtensionBackend,
    uuid: &str,
    shell_version: Option<&str>,
    version_error: Option<&str>,
) -> (ExtensionSetupOutcome, Option<String>, bool) {
    if backend.is_installed(uuid) {
        return (ExtensionSetupOutcome::AlreadyInstalled, None, false);
    }
    let Some(version) = shell_version else {
        return (
            ExtensionSetupOutcome::Failed,
            Some(
                version_error
                    .unwrap_or("could not determine GNOME Shell version")
                    .to_string(),
            ),
            false,
        );
    };
    match backend.install_from_ego(uuid, version) {
        Ok(()) => (ExtensionSetupOutcome::Installed, None, true),
        Err(e) => (ExtensionSetupOutcome::Failed, Some(e.to_string()), false),
    }
}

pub fn run_extension_setup_with(backend: &dyn ExtensionBackend) -> Result<SetupReport> {
    if !backend.has_gnome_extensions_cli() {
        return Err(LinomeError::Validation(
            "gnome-extensions CLI not found; GNOME Shell is required".to_string(),
        ));
    }

    let any_missing = MANAGED_EXTENSIONS
        .iter()
        .any(|(uuid, _)| !backend.is_installed(uuid));
    let (shell_version, version_error) = if any_missing {
        match backend.gnome_shell_major_version() {
            Ok(v) => (Some(v), None),
            Err(e) => (None, Some(e.to_string())),
        }
    } else {
        (None, None)
    };

    let dash_to_panel_was_enabled = backend.is_enabled(EXT_DASH_TO_PANEL);
    let mut needs_relogin = false;
    let mut results = Vec::with_capacity(MANAGED_EXTENSIONS.len());

    // 1. AppIndicator Support
    {
        let (outcome, mut msg, installed_now) = ensure_installed(
            backend,
            EXT_APPINDICATOR,
            shell_version.as_deref(),
            version_error.as_deref(),
        );
        needs_relogin |= installed_now;
        let mut enabled = false;
        if outcome != ExtensionSetupOutcome::Failed {
            if backend.is_installed(EXT_UBUNTU_APPINDICATORS) {
                let _ = backend.disable(EXT_UBUNTU_APPINDICATORS);
            }
            if let Err(e) = backend.enable(EXT_APPINDICATOR) {
                msg = Some(e.to_string());
            } else {
                enabled = true;
            }
        }
        results.push(ExtensionActionOutcome {
            uuid: EXT_APPINDICATOR.to_string(),
            name: "AppIndicator Support".to_string(),
            outcome,
            enabled,
            message: msg,
        });
    }

    // 2. User Themes
    {
        let (outcome, mut msg, installed_now) = ensure_installed(
            backend,
            EXT_USER_THEME,
            shell_version.as_deref(),
            version_error.as_deref(),
        );
        needs_relogin |= installed_now;
        let mut enabled = false;
        if outcome != ExtensionSetupOutcome::Failed {
            if let Err(e) = backend.enable(EXT_USER_THEME) {
                msg = Some(e.to_string());
            } else {
                enabled = true;
            }
        }
        results.push(ExtensionActionOutcome {
            uuid: EXT_USER_THEME.to_string(),
            name: "User Themes".to_string(),
            outcome,
            enabled,
            message: msg,
        });
    }

    // 3. Dash to Dock (always install even if ubuntu-dock is present; disable ubuntu-dock)
    {
        let (outcome, mut msg, installed_now) = ensure_installed(
            backend,
            EXT_DASH_TO_DOCK,
            shell_version.as_deref(),
            version_error.as_deref(),
        );
        needs_relogin |= installed_now;
        let mut enabled = false;
        if outcome != ExtensionSetupOutcome::Failed {
            if backend.is_installed(EXT_UBUNTU_DOCK) {
                let _ = backend.disable(EXT_UBUNTU_DOCK);
            }
            if dash_to_panel_was_enabled {
                if let Err(e) = backend.disable(EXT_DASH_TO_DOCK) {
                    msg = Some(e.to_string());
                } else {
                    msg = Some("left disabled because Dash to Panel is enabled".to_string());
                }
            } else if let Err(e) = backend.enable(EXT_DASH_TO_DOCK) {
                msg = Some(e.to_string());
            } else {
                enabled = true;
            }
        }
        results.push(ExtensionActionOutcome {
            uuid: EXT_DASH_TO_DOCK.to_string(),
            name: "Dash to Dock".to_string(),
            outcome,
            enabled,
            message: msg,
        });
    }

    // 4. Dash to Panel (mutually exclusive with Dash to Dock)
    {
        let (outcome, mut msg, installed_now) = ensure_installed(
            backend,
            EXT_DASH_TO_PANEL,
            shell_version.as_deref(),
            version_error.as_deref(),
        );
        needs_relogin |= installed_now;
        let mut enabled = false;
        if outcome != ExtensionSetupOutcome::Failed {
            if dash_to_panel_was_enabled {
                if let Err(e) = backend.enable(EXT_DASH_TO_PANEL) {
                    msg = Some(e.to_string());
                } else {
                    enabled = true;
                }
            } else if let Err(e) = backend.disable(EXT_DASH_TO_PANEL) {
                msg = Some(e.to_string());
            } else {
                msg = Some("installed disabled (ready for Taskbar layout)".to_string());
            }
        }
        results.push(ExtensionActionOutcome {
            uuid: EXT_DASH_TO_PANEL.to_string(),
            name: "Dash to Panel".to_string(),
            outcome,
            enabled,
            message: msg,
        });
    }

    let status = check_extension_setup_with(backend);
    Ok(SetupReport {
        results,
        needs_relogin,
        status,
    })
}

pub fn run_extension_setup() -> Result<SetupReport> {
    run_extension_setup_with(&SystemExtensionBackend)
}

pub fn revert_extension_setup_with(backend: &dyn ExtensionBackend) -> Result<RevertReport> {
    if !backend.has_gnome_extensions_cli() {
        return Err(LinomeError::Validation(
            "gnome-extensions CLI not found; GNOME Shell is required".to_string(),
        ));
    }

    let mut appindicator_disabled = false;
    if backend.is_installed(EXT_APPINDICATOR) || backend.is_enabled(EXT_APPINDICATOR) {
        let _ = backend.disable(EXT_APPINDICATOR);
        appindicator_disabled = true;
    }

    let ubuntu_appindicators_reenabled = if backend.is_installed(EXT_UBUNTU_APPINDICATORS) {
        let _ = backend.enable(EXT_UBUNTU_APPINDICATORS);
        true
    } else {
        false
    };

    let message = if ubuntu_appindicators_reenabled {
        format!("Disabled {EXT_APPINDICATOR} and re-enabled {EXT_UBUNTU_APPINDICATORS}.")
    } else {
        format!("Disabled {EXT_APPINDICATOR} ({EXT_UBUNTU_APPINDICATORS} is not installed).")
    };

    Ok(RevertReport {
        appindicator_disabled,
        ubuntu_appindicators_reenabled,
        message,
    })
}

pub fn revert_extension_setup() -> Result<RevertReport> {
    revert_extension_setup_with(&SystemExtensionBackend)
}
