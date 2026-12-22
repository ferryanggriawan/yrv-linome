pub mod service;
#[cfg(test)]
mod tests;

pub use crate::snapshot::{validate_id, DesktopSnapshot};
pub use service::PresetManager;
