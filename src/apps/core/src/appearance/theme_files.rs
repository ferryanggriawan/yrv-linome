use std::fs;
use std::path::Path;

use super::discovery::is_safe_theme_name;
use super::AppearanceConfig;
use crate::error::{LinomeError, Result};

pub(crate) fn upsert_ini_key(content: &str, section: &str, key: &str, value: &str) -> String {
    let target_header = format!("[{section}]");
    let mut out: Vec<String> = Vec::new();
    let mut in_target = false;
    let mut saw_target = false;
    let mut updated = false;

    let push_key_before_trailing_blanks = |out: &mut Vec<String>, key: &str, value: &str| {
        let mut blanks = Vec::new();
        while out.last().is_some_and(|l| l.trim().is_empty()) {
            if let Some(blank) = out.pop() {
                blanks.push(blank);
            }
        }
        out.push(format!("{key}={value}"));
        for blank in blanks.into_iter().rev() {
            out.push(blank);
        }
    };

    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            if in_target && !updated {
                push_key_before_trailing_blanks(&mut out, key, value);
                updated = true;
            }
            if trimmed == target_header {
                in_target = true;
                saw_target = true;
            } else {
                in_target = false;
            }
            out.push(line.to_string());
            continue;
        }

        if in_target && !updated {
            if let Some((existing_key, _)) = line.split_once('=') {
                if existing_key.trim() == key {
                    out.push(format!("{key}={value}"));
                    updated = true;
                    continue;
                }
            }
        }

        out.push(line.to_string());
    }

    if in_target && !updated {
        push_key_before_trailing_blanks(&mut out, key, value);
    } else if !saw_target {
        if !out.is_empty() && out.last().is_some_and(|l| !l.trim().is_empty()) {
            out.push(String::new());
        }
        out.push(target_header);
        out.push(format!("{key}={value}"));
    }

    let mut result = out.join("\n");
    result.push('\n');
    result
}

fn update_ini_file(path: &Path, section: &str, key: &str, value: &str) -> Result<()> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Ok(());
    }
    if !is_safe_theme_name(trimmed) {
        return Err(LinomeError::Validation(format!(
            "invalid theme name for {key}: contains forbidden characters"
        )));
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let existing = if path.exists() {
        fs::read_to_string(path)?
    } else {
        String::new()
    };
    let updated = upsert_ini_key(&existing, section, key, trimmed);
    fs::write(path, updated)?;
    Ok(())
}

pub fn sync_gtk_theme_files(home_dir: &Path, theme: &str) -> Result<()> {
    update_ini_file(
        &home_dir.join(".config/gtk-3.0/settings.ini"),
        "Settings",
        "gtk-theme-name",
        theme,
    )?;
    Ok(())
}

pub fn sync_icon_theme_files(home_dir: &Path, theme: &str) -> Result<()> {
    update_ini_file(
        &home_dir.join(".config/gtk-3.0/settings.ini"),
        "Settings",
        "gtk-icon-theme-name",
        theme,
    )?;
    update_ini_file(
        &home_dir.join(".config/gtk-4.0/settings.ini"),
        "Settings",
        "gtk-icon-theme-name",
        theme,
    )?;
    Ok(())
}

pub fn sync_cursor_theme_files(home_dir: &Path, theme: &str) -> Result<()> {
    update_ini_file(
        &home_dir.join(".config/gtk-3.0/settings.ini"),
        "Settings",
        "gtk-cursor-theme-name",
        theme,
    )?;
    update_ini_file(
        &home_dir.join(".config/gtk-4.0/settings.ini"),
        "Settings",
        "gtk-cursor-theme-name",
        theme,
    )?;
    update_ini_file(
        &home_dir.join(".icons/default/index.theme"),
        "Icon Theme",
        "Inherits",
        theme,
    )?;
    Ok(())
}

pub fn sync_appearance_theme_files(home_dir: &Path, config: &AppearanceConfig) -> Result<()> {
    sync_gtk_theme_files(home_dir, &config.gtk_theme)?;
    sync_icon_theme_files(home_dir, &config.icon_theme)?;
    sync_cursor_theme_files(home_dir, &config.cursor_theme)?;
    Ok(())
}
