pub mod service;
pub mod types;

#[cfg(test)]
mod tests;

pub use service::{
    add_custom_startup_app, add_startup_app_by_id, add_startup_app_from_desktop,
    default_application_dirs, default_autostart_dir, discover_installed_apps,
    discover_installed_apps_in, list_startup_apps, remove_startup_app, set_startup_app_enabled,
    upsert_desktop_entry_key, validate_desktop_id,
};
pub use types::{CustomStartupRequest, DesktopAppInfo, StartupApp};
