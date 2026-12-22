use serde::{Deserialize, Serialize};

use crate::backend::{get_bool, set_bool, SettingsStore};
use crate::error::Result;

pub const SCHEMA_NOTIFICATIONS: &str = "org.gnome.desktop.notifications";
pub const KEY_SHOW_BANNERS: &str = "show-banners";
pub const KEY_SHOW_IN_LOCK_SCREEN: &str = "show-in-lock-screen";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NotificationsConfig {
    pub show_banners: bool,
    pub show_in_lock_screen: bool,
}

pub fn get_notifications(store: &dyn SettingsStore) -> Result<NotificationsConfig> {
    let show_banners = get_bool(store, SCHEMA_NOTIFICATIONS, KEY_SHOW_BANNERS)?;
    let show_in_lock_screen = get_bool(store, SCHEMA_NOTIFICATIONS, KEY_SHOW_IN_LOCK_SCREEN)?;

    Ok(NotificationsConfig {
        show_banners,
        show_in_lock_screen,
    })
}

pub fn set_notifications(store: &dyn SettingsStore, config: &NotificationsConfig) -> Result<()> {
    set_bool(store, SCHEMA_NOTIFICATIONS, KEY_SHOW_BANNERS, config.show_banners)?;
    set_bool(
        store,
        SCHEMA_NOTIFICATIONS,
        KEY_SHOW_IN_LOCK_SCREEN,
        config.show_in_lock_screen,
    )?;
    Ok(())
}
