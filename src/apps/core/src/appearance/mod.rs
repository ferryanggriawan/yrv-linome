pub mod discovery;
pub mod service;
pub mod theme_files;
#[cfg(test)]
mod tests;

pub use service::*;
pub use theme_files::{
    sync_appearance_theme_files, sync_cursor_theme_files, sync_gtk_theme_files,
    sync_icon_theme_files,
};
