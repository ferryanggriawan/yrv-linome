use std::cell::RefCell;
use std::collections::BTreeSet;

use crate::error::Result;
use crate::shell::service::{
    EXT_DASH_TO_DOCK, EXT_DASH_TO_PANEL, EXT_UBUNTU_DOCK, EXT_USER_THEME,
};

use super::service::{
    check_extension_setup_with, revert_extension_setup_with, run_extension_setup_with,
    ExtensionBackend, ExtensionSetupOutcome, EXT_APPINDICATOR, EXT_UBUNTU_APPINDICATORS,
};

struct MockBackend {
    has_cli: bool,
    shell_version: String,
    installed: RefCell<BTreeSet<String>>,
    enabled: RefCell<BTreeSet<String>>,
    downloads: RefCell<Vec<(String, String)>>,
}

impl MockBackend {
    fn new(installed: &[&str], enabled: &[&str]) -> Self {
        Self {
            has_cli: true,
            shell_version: "46".to_string(),
            installed: RefCell::new(installed.iter().map(|s| (*s).to_string()).collect()),
            enabled: RefCell::new(enabled.iter().map(|s| (*s).to_string()).collect()),
            downloads: RefCell::new(Vec::new()),
        }
    }

    fn is_ext_installed(&self, uuid: &str) -> bool {
        self.installed.borrow().contains(uuid)
    }

    fn is_ext_enabled(&self, uuid: &str) -> bool {
        self.enabled.borrow().contains(uuid)
    }
}

impl ExtensionBackend for MockBackend {
    fn has_gnome_extensions_cli(&self) -> bool {
        self.has_cli
    }

    fn gnome_shell_major_version(&self) -> Result<String> {
        Ok(self.shell_version.clone())
    }

    fn is_installed(&self, uuid: &str) -> bool {
        self.installed.borrow().contains(uuid)
    }

    fn is_enabled(&self, uuid: &str) -> bool {
        self.enabled.borrow().contains(uuid)
    }

    fn install_from_ego(&self, uuid: &str, shell_version: &str) -> Result<()> {
        self.downloads
            .borrow_mut()
            .push((uuid.to_string(), shell_version.to_string()));
        self.installed.borrow_mut().insert(uuid.to_string());
        Ok(())
    }

    fn enable(&self, uuid: &str) -> Result<()> {
        self.enabled.borrow_mut().insert(uuid.to_string());
        Ok(())
    }

    fn disable(&self, uuid: &str) -> Result<()> {
        self.enabled.borrow_mut().remove(uuid);
        Ok(())
    }
}

#[test]
fn fresh_system_installs_all_four_and_keeps_panel_disabled() {
    let backend = MockBackend::new(&[], &[]);
    let report = run_extension_setup_with(&backend).unwrap();

    assert!(report.needs_relogin);
    assert!(report.status.all_installed);
    assert_eq!(backend.downloads.borrow().len(), 4);

    assert!(backend.is_ext_enabled(EXT_APPINDICATOR));
    assert!(backend.is_ext_enabled(EXT_USER_THEME));
    assert!(backend.is_ext_enabled(EXT_DASH_TO_DOCK));
    assert!(!backend.is_ext_enabled(EXT_DASH_TO_PANEL));
    assert!(backend.is_ext_installed(EXT_DASH_TO_PANEL));
}

#[test]
fn ubuntu_system_disables_ubuntu_extensions_and_installs_replacements() {
    let backend = MockBackend::new(
        &[EXT_UBUNTU_APPINDICATORS, EXT_UBUNTU_DOCK],
        &[EXT_UBUNTU_APPINDICATORS, EXT_UBUNTU_DOCK],
    );
    let report = run_extension_setup_with(&backend).unwrap();

    assert!(report.needs_relogin);
    assert!(!backend.is_ext_enabled(EXT_UBUNTU_APPINDICATORS));
    assert!(!backend.is_ext_enabled(EXT_UBUNTU_DOCK));
    assert!(backend.is_ext_enabled(EXT_APPINDICATOR));
    assert!(backend.is_ext_enabled(EXT_DASH_TO_DOCK));
    assert!(backend.is_ext_enabled(EXT_USER_THEME));
    assert!(!backend.is_ext_enabled(EXT_DASH_TO_PANEL));
}

#[test]
fn existing_dash_to_panel_stays_enabled_and_dock_stays_disabled() {
    let backend = MockBackend::new(&[EXT_DASH_TO_PANEL], &[EXT_DASH_TO_PANEL]);
    let report = run_extension_setup_with(&backend).unwrap();

    assert!(report.needs_relogin);
    assert!(backend.is_ext_enabled(EXT_DASH_TO_PANEL));
    assert!(backend.is_ext_installed(EXT_DASH_TO_DOCK));
    assert!(!backend.is_ext_enabled(EXT_DASH_TO_DOCK));
}

#[test]
fn all_installed_skips_downloads_and_no_relogin() {
    let backend = MockBackend::new(
        &[
            EXT_APPINDICATOR,
            EXT_USER_THEME,
            EXT_DASH_TO_DOCK,
            EXT_DASH_TO_PANEL,
        ],
        &[EXT_APPINDICATOR, EXT_USER_THEME, EXT_DASH_TO_DOCK],
    );
    let report = run_extension_setup_with(&backend).unwrap();

    assert!(!report.needs_relogin);
    assert!(backend.downloads.borrow().is_empty());
    assert!(report
        .results
        .iter()
        .all(|r| r.outcome == ExtensionSetupOutcome::AlreadyInstalled));
}

#[test]
fn check_reports_missing_names() {
    let backend = MockBackend::new(&[EXT_APPINDICATOR, EXT_DASH_TO_DOCK], &[EXT_APPINDICATOR]);
    let status = check_extension_setup_with(&backend);
    assert!(!status.all_installed);
    assert_eq!(status.missing_names(), vec!["User Themes", "Dash to Panel"]);
    assert_eq!(status.gnome_shell_version.as_deref(), Some("46"));
}

#[test]
fn revert_with_and_without_ubuntu_appindicators() {
    let with_ubuntu = MockBackend::new(
        &[
            EXT_APPINDICATOR,
            EXT_UBUNTU_APPINDICATORS,
            EXT_DASH_TO_DOCK,
            EXT_USER_THEME,
        ],
        &[EXT_APPINDICATOR, EXT_DASH_TO_DOCK, EXT_USER_THEME],
    );
    let report = revert_extension_setup_with(&with_ubuntu).unwrap();
    assert!(report.appindicator_disabled);
    assert!(report.ubuntu_appindicators_reenabled);
    assert!(!with_ubuntu.is_ext_enabled(EXT_APPINDICATOR));
    assert!(with_ubuntu.is_ext_enabled(EXT_UBUNTU_APPINDICATORS));
    assert!(with_ubuntu.is_ext_enabled(EXT_DASH_TO_DOCK));
    assert!(with_ubuntu.is_ext_enabled(EXT_USER_THEME));

    let without_ubuntu = MockBackend::new(&[EXT_APPINDICATOR], &[EXT_APPINDICATOR]);
    let report2 = revert_extension_setup_with(&without_ubuntu).unwrap();
    assert!(report2.appindicator_disabled);
    assert!(!report2.ubuntu_appindicators_reenabled);
    assert!(!without_ubuntu.is_ext_enabled(EXT_APPINDICATOR));
}

#[test]
fn missing_cli_returns_validation_error() {
    let mut backend = MockBackend::new(&[], &[]);
    backend.has_cli = false;
    assert!(run_extension_setup_with(&backend).is_err());
    assert!(revert_extension_setup_with(&backend).is_err());
}

#[test]
fn validate_ego_download_path_blocks_unsafe_paths() {
    use super::service::validate_ego_download_path;

    assert_eq!(
        validate_ego_download_path("/download-extension/foo.shell-extension.zip").unwrap(),
        "/download-extension/foo.shell-extension.zip"
    );
    for bad in [
        "@evil.com/a.zip",
        "//evil.com/a.zip",
        "relative.zip",
        "/a\nb",
        "/a\r\nHost: evil.com",
        "",
    ] {
        assert!(
            validate_ego_download_path(bad).is_err(),
            "expected {bad:?} to be rejected"
        );
    }
}
