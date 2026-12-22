pub mod service;

pub use service::{
    check_extension_setup, check_extension_setup_with, revert_extension_setup,
    revert_extension_setup_with, run_extension_setup, run_extension_setup_with, ExtensionBackend,
    ExtensionActionOutcome, ExtensionSetupOutcome, ExtensionState, RevertReport, SetupReport,
    SetupStatus, SystemExtensionBackend, EXT_APPINDICATOR, EXT_UBUNTU_APPINDICATORS,
};

#[cfg(test)]
mod tests;
