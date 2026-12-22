use serde::{Deserialize, Serialize};

use crate::backend::{get_f64, get_string, set_f64, set_string, SettingsStore};
use crate::error::{LinomeError, Result};
use crate::appearance::SCHEMA_INTERFACE;

pub const KEY_FONT_NAME: &str = "font-name";
pub const KEY_DOCUMENT_FONT_NAME: &str = "document-font-name";
pub const KEY_MONOSPACE_FONT_NAME: &str = "monospace-font-name";
pub const KEY_TEXT_SCALING_FACTOR: &str = "text-scaling-factor";

pub const MIN_TEXT_SCALE: f64 = 0.5;
pub const MAX_TEXT_SCALE: f64 = 3.0;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FontsConfig {
    pub interface_font: String,
    pub document_font: String,
    pub monospace_font: String,
    pub text_scaling_factor: f64,
}

pub fn validate_text_scale(scale: f64) -> Result<()> {
    if !scale.is_finite() || !(MIN_TEXT_SCALE..=MAX_TEXT_SCALE).contains(&scale) {
        return Err(LinomeError::Validation(format!(
            "text_scaling_factor must be between {MIN_TEXT_SCALE} and {MAX_TEXT_SCALE}, got {scale}"
        )));
    }
    Ok(())
}

pub fn get_fonts(store: &dyn SettingsStore) -> Result<FontsConfig> {
    let interface_font = get_string(store, SCHEMA_INTERFACE, KEY_FONT_NAME)?;
    let document_font = get_string(store, SCHEMA_INTERFACE, KEY_DOCUMENT_FONT_NAME)?;
    let monospace_font = get_string(store, SCHEMA_INTERFACE, KEY_MONOSPACE_FONT_NAME)?;
    let text_scaling_factor = get_f64(store, SCHEMA_INTERFACE, KEY_TEXT_SCALING_FACTOR)?;

    Ok(FontsConfig {
        interface_font,
        document_font,
        monospace_font,
        text_scaling_factor,
    })
}

pub fn set_interface_font(store: &dyn SettingsStore, font: &str) -> Result<()> {
    set_string(store, SCHEMA_INTERFACE, KEY_FONT_NAME, font)
}

pub fn set_document_font(store: &dyn SettingsStore, font: &str) -> Result<()> {
    set_string(store, SCHEMA_INTERFACE, KEY_DOCUMENT_FONT_NAME, font)
}

pub fn set_monospace_font(store: &dyn SettingsStore, font: &str) -> Result<()> {
    set_string(store, SCHEMA_INTERFACE, KEY_MONOSPACE_FONT_NAME, font)
}

pub fn set_text_scaling_factor(store: &dyn SettingsStore, scale: f64) -> Result<()> {
    validate_text_scale(scale)?;
    set_f64(store, SCHEMA_INTERFACE, KEY_TEXT_SCALING_FACTOR, scale)
}

pub fn set_fonts(store: &dyn SettingsStore, config: &FontsConfig) -> Result<()> {
    validate_text_scale(config.text_scaling_factor)?;

    set_interface_font(store, &config.interface_font)?;
    set_document_font(store, &config.document_font)?;
    set_monospace_font(store, &config.monospace_font)?;
    set_text_scaling_factor(store, config.text_scaling_factor)?;
    Ok(())
}
