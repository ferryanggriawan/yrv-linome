use std::collections::{HashMap, HashSet};
use std::ffi::OsString;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use crate::error::{LinomeError, Result};

use super::types::{CustomStartupRequest, DesktopAppInfo, StartupApp};

const MAX_CUSTOM_SLUG_LEN: usize = 64;
const MAX_APP_SCAN_DEPTH: usize = 8;

const KEY_TYPE: &str = "Type";
const KEY_NAME: &str = "Name";
const KEY_EXEC: &str = "Exec";
const KEY_COMMENT: &str = "Comment";
const KEY_ICON: &str = "Icon";
const KEY_HIDDEN: &str = "Hidden";
const KEY_NO_DISPLAY: &str = "NoDisplay";
const KEY_AUTOSTART_ENABLED: &str = "X-GNOME-Autostart-enabled";

pub fn default_autostart_dir() -> Result<PathBuf> {
    if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME") {
        let path = PathBuf::from(xdg);
        if !path.as_os_str().is_empty() && path.is_absolute() {
            return Ok(path.join("autostart"));
        }
    }
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .filter(|p| !p.as_os_str().is_empty() && p.is_absolute())
        .ok_or_else(|| {
            LinomeError::Validation("unable to determine HOME directory for autostart".to_string())
        })?;
    Ok(home.join(".config/autostart"))
}

pub(crate) fn application_dirs_from(
    home: Option<PathBuf>,
    xdg_data_home: Option<OsString>,
    xdg_data_dirs: Option<OsString>,
) -> Vec<PathBuf> {
    let home = home.filter(|p| !p.as_os_str().is_empty() && p.is_absolute());
    let mut dirs = Vec::new();

    let data_home = xdg_data_home
        .map(PathBuf::from)
        .filter(|p| !p.as_os_str().is_empty() && p.is_absolute());
    if let Some(p) = data_home {
        dirs.push(p.join("applications"));
    } else if let Some(ref home) = home {
        dirs.push(home.join(".local/share/applications"));
    }

    let valid_data_dirs: Vec<PathBuf> = xdg_data_dirs
        .map(|raw| {
            std::env::split_paths(&raw)
                .filter(|p| !p.as_os_str().is_empty() && p.is_absolute())
                .map(|p| p.join("applications"))
                .collect()
        })
        .unwrap_or_default();
    if !valid_data_dirs.is_empty() {
        dirs.extend(valid_data_dirs);
    } else {
        dirs.push(PathBuf::from("/usr/local/share/applications"));
        dirs.push(PathBuf::from("/usr/share/applications"));
    }

    if let Some(ref home) = home {
        dirs.push(home.join(".local/share/flatpak/exports/share/applications"));
    }
    dirs.push(PathBuf::from("/var/lib/flatpak/exports/share/applications"));
    dirs.push(PathBuf::from("/var/lib/snapd/desktop/applications"));

    let mut seen = HashSet::new();
    dirs.retain(|d| seen.insert(d.clone()));
    dirs
}

pub fn default_application_dirs() -> Vec<PathBuf> {
    application_dirs_from(
        std::env::var_os("HOME").map(PathBuf::from),
        std::env::var_os("XDG_DATA_HOME"),
        std::env::var_os("XDG_DATA_DIRS"),
    )
}

/// Validates and normalizes a desktop entry filename/ID (appending `.desktop` if omitted).
pub fn validate_desktop_id(id: &str) -> Result<String> {
    let trimmed = id.trim();
    if trimmed.is_empty() {
        return Err(LinomeError::Validation(
            "desktop entry id must not be empty".to_string(),
        ));
    }
    if trimmed.contains('/')
        || trimmed.contains('\\')
        || trimmed.contains("..")
        || trimmed.contains('\0')
        || trimmed.chars().any(char::is_control)
    {
        return Err(LinomeError::Validation(format!(
            "invalid desktop entry id '{trimmed}'"
        )));
    }
    let stem = trimmed.strip_suffix(".desktop").unwrap_or(trimmed);
    if stem.is_empty() || stem.starts_with('.') {
        return Err(LinomeError::Validation(format!(
            "invalid desktop entry id '{trimmed}'"
        )));
    }
    if trimmed.ends_with(".desktop") {
        Ok(trimmed.to_string())
    } else {
        Ok(format!("{trimmed}.desktop"))
    }
}

fn validate_entry_value(field: &str, value: &str, allow_empty: bool) -> Result<String> {
    if value.contains('\n') || value.contains('\r') || value.contains('\0') {
        return Err(LinomeError::Validation(format!(
            "{field} must not contain newline or NUL characters"
        )));
    }
    let trimmed = value.trim();
    if !allow_empty && trimmed.is_empty() {
        return Err(LinomeError::Validation(format!("{field} must not be empty")));
    }
    Ok(trimmed.to_string())
}

fn write_regular_file_atomic(dir: &Path, target: &Path, content: &str) -> Result<()> {
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
    tmp.write_all(content.as_bytes())?;
    tmp.flush()?;
    tmp.persist(target).map_err(|e| LinomeError::Io(e.error))?;
    Ok(())
}

fn write_regular_file_atomic_new(dir: &Path, target: &Path, content: &str) -> io::Result<()> {
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
    tmp.write_all(content.as_bytes())?;
    tmp.flush()?;
    tmp.persist_noclobber(target).map_err(|e| e.error)?;
    Ok(())
}

fn base_desktop_slug(name: &str) -> String {
    let mut slug = String::new();
    let mut last_dash = false;
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
            last_dash = false;
        } else if !last_dash && !slug.is_empty() {
            slug.push('-');
            last_dash = true;
        }
    }
    if slug.len() > MAX_CUSTOM_SLUG_LEN {
        slug.truncate(MAX_CUSTOM_SLUG_LEN);
    }
    while slug.ends_with('-') {
        slug.pop();
    }
    if slug.is_empty() {
        slug = "custom-startup".to_string();
    }
    slug
}

fn parse_desktop_bool(raw: &str) -> Option<bool> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

/// Parses exact non-localized keys from the `[Desktop Entry]` section only.
pub(crate) fn parse_desktop_entry(content: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let mut in_desktop_entry = false;

    for raw_line in content.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            in_desktop_entry = line == "[Desktop Entry]";
            continue;
        }
        if !in_desktop_entry {
            continue;
        }
        if let Some((key, value)) = raw_line.split_once('=') {
            let key = key.trim();
            // Skip localized keys such as `Name[id]` and keep the last occurrence to match GLib GKeyFile.
            if !key.contains('[') {
                map.insert(key.to_string(), value.trim().to_string());
            }
        }
    }

    map
}

/// Updates or inserts `key=value` inside the `[Desktop Entry]` section,
/// preserving all other lines and sections.
pub fn upsert_desktop_entry_key(content: &str, key: &str, value: &str) -> String {
    let mut lines: Vec<String> = Vec::new();
    let mut in_desktop_entry = false;
    let mut found_section = false;
    let mut done_desktop_entry = false;
    let mut insert_at = 0;
    let mut updated = false;
    let new_line = format!("{key}={value}");

    for raw_line in content.lines() {
        let trimmed = raw_line.trim();
        if !done_desktop_entry && trimmed.starts_with('[') && trimmed.ends_with(']') {
            if in_desktop_entry {
                in_desktop_entry = false;
                done_desktop_entry = true;
            } else if trimmed == "[Desktop Entry]" {
                in_desktop_entry = true;
                found_section = true;
                lines.push(raw_line.to_string());
                insert_at = lines.len();
                continue;
            }
            lines.push(raw_line.to_string());
            continue;
        }
        if in_desktop_entry {
            if !trimmed.is_empty() && !trimmed.starts_with('#') {
                if let Some((existing_key, _)) = raw_line.split_once('=') {
                    if existing_key.trim() == key {
                        if !updated {
                            lines.push(new_line.clone());
                            insert_at = lines.len();
                            updated = true;
                        }
                        continue;
                    }
                }
            }
            lines.push(raw_line.to_string());
            if !trimmed.is_empty() {
                insert_at = lines.len();
            }
            continue;
        }
        lines.push(raw_line.to_string());
    }

    if !found_section {
        let mut out = String::from("[Desktop Entry]\n");
        out.push_str(&new_line);
        out.push('\n');
        if !content.is_empty() {
            out.push_str(content);
            if !content.ends_with('\n') {
                out.push('\n');
            }
        }
        return out;
    }

    if !updated {
        lines.insert(insert_at, new_line);
    }

    let mut out = lines.join("\n");
    out.push('\n');
    out
}

fn read_startup_app_from_path(path: &Path) -> Option<StartupApp> {
    if !path.is_file() || path.extension().and_then(|e| e.to_str()) != Some("desktop") {
        return None;
    }
    let id = path.file_name()?.to_str()?.to_string();
    let content = fs::read_to_string(path).ok()?;
    let entry = parse_desktop_entry(&content);
    let name = entry
        .get(KEY_NAME)
        .filter(|s| !s.is_empty())
        .cloned()
        .unwrap_or_else(|| id.trim_end_matches(".desktop").to_string());
    let exec = entry.get(KEY_EXEC).cloned().unwrap_or_default();
    let comment = entry.get(KEY_COMMENT).filter(|s| !s.is_empty()).cloned();
    let icon = entry.get(KEY_ICON).filter(|s| !s.is_empty()).cloned();
    let hidden = entry
        .get(KEY_HIDDEN)
        .and_then(|v| parse_desktop_bool(v))
        .unwrap_or(false);
    let autostart_enabled = entry
        .get(KEY_AUTOSTART_ENABLED)
        .and_then(|v| parse_desktop_bool(v))
        .unwrap_or(true);

    Some(StartupApp {
        id,
        name,
        exec,
        comment,
        icon,
        enabled: !hidden && autostart_enabled,
        path: path.to_path_buf(),
    })
}

fn read_desktop_app_info(path: &Path, id: String) -> Option<DesktopAppInfo> {
    if !path.is_file() || path.extension().and_then(|e| e.to_str()) != Some("desktop") {
        return None;
    }
    let content = fs::read_to_string(path).ok()?;
    let entry = parse_desktop_entry(&content);

    let app_type = entry.get(KEY_TYPE).map(String::as_str).unwrap_or("");
    if app_type != "Application" {
        return None;
    }
    if entry
        .get(KEY_NO_DISPLAY)
        .and_then(|v| parse_desktop_bool(v))
        .unwrap_or(false)
    {
        return None;
    }
    if entry
        .get(KEY_HIDDEN)
        .and_then(|v| parse_desktop_bool(v))
        .unwrap_or(false)
    {
        return None;
    }

    let name = entry.get(KEY_NAME).filter(|s| !s.is_empty())?.clone();
    let exec = entry.get(KEY_EXEC).filter(|s| !s.is_empty())?.clone();
    let comment = entry.get(KEY_COMMENT).filter(|s| !s.is_empty()).cloned();
    let icon = entry.get(KEY_ICON).filter(|s| !s.is_empty()).cloned();

    Some(DesktopAppInfo {
        id,
        name,
        exec,
        comment,
        icon,
        path: path.to_path_buf(),
    })
}

pub fn list_startup_apps(autostart_dir: &Path) -> Result<Vec<StartupApp>> {
    if !autostart_dir.exists() {
        return Ok(Vec::new());
    }
    let mut apps = Vec::new();
    for entry in fs::read_dir(autostart_dir)? {
        let path = entry?.path();
        if let Some(app) = read_startup_app_from_path(&path) {
            apps.push(app);
        }
    }
    apps.sort_by(|a, b| {
        a.name
            .to_ascii_lowercase()
            .cmp(&b.name.to_ascii_lowercase())
            .then_with(|| a.id.cmp(&b.id))
    });
    Ok(apps)
}

fn walk_desktop_entries(
    dir: &Path,
    prefix: &mut Vec<String>,
    depth: usize,
    visited_dirs: &mut HashSet<PathBuf>,
    out: &mut Vec<(String, PathBuf)>,
) {
    let Ok(read_dir) = fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<_> = read_dir.flatten().collect();
    entries.sort_by_key(|e| e.file_name());

    for entry in entries {
        let path = entry.path();
        if path.is_dir() {
            if depth < MAX_APP_SCAN_DEPTH {
                let Some(dir_name) = path.file_name().and_then(|n| n.to_str()) else {
                    continue;
                };
                if let Ok(canon) = fs::canonicalize(&path) {
                    if visited_dirs.insert(canon) {
                        prefix.push(dir_name.to_string());
                        walk_desktop_entries(&path, prefix, depth + 1, visited_dirs, out);
                        prefix.pop();
                    }
                }
            }
        } else if path.is_file() && path.extension().and_then(|e| e.to_str()) == Some("desktop") {
            let Some(file_name) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            let id = if prefix.is_empty() {
                file_name.to_string()
            } else {
                format!("{}-{file_name}", prefix.join("-"))
            };
            out.push((id, path));
        }
    }
}

fn collect_desktop_entries_in_dir(root: &Path) -> Vec<(String, PathBuf)> {
    let Ok(canon_root) = fs::canonicalize(root) else {
        return Vec::new();
    };
    let mut visited_dirs = HashSet::new();
    visited_dirs.insert(canon_root);
    let mut prefix = Vec::new();
    let mut out = Vec::new();
    walk_desktop_entries(root, &mut prefix, 0, &mut visited_dirs, &mut out);
    out
}

pub fn discover_installed_apps_in(app_dirs: &[PathBuf]) -> Vec<DesktopAppInfo> {
    let mut seen = HashSet::new();
    let mut apps = Vec::new();

    for dir in app_dirs {
        for (id, path) in collect_desktop_entries_in_dir(dir) {
            if !seen.insert(id.clone()) {
                continue;
            }
            if let Some(info) = read_desktop_app_info(&path, id) {
                apps.push(info);
            }
        }
    }

    apps.sort_by(|a, b| {
        a.name
            .to_ascii_lowercase()
            .cmp(&b.name.to_ascii_lowercase())
            .then_with(|| a.id.cmp(&b.id))
    });
    apps
}

pub fn discover_installed_apps() -> Vec<DesktopAppInfo> {
    discover_installed_apps_in(&default_application_dirs())
}

fn add_startup_app_from_content(
    autostart_dir: &Path,
    id: &str,
    content: &str,
) -> Result<StartupApp> {
    let target = autostart_dir.join(id);
    if fs::symlink_metadata(&target).is_ok() {
        return Err(LinomeError::Validation(format!(
            "startup application already exists: {id}"
        )));
    }
    let entry = parse_desktop_entry(content);
    if entry
        .get(KEY_HIDDEN)
        .and_then(|v| parse_desktop_bool(v))
        .unwrap_or(false)
    {
        return Err(LinomeError::Validation(format!(
            "desktop application is hidden: {id}"
        )));
    }
    let app_type = entry.get(KEY_TYPE).map(String::as_str).unwrap_or("");
    if app_type != "Application" {
        return Err(LinomeError::Validation(format!(
            "desktop entry is not an Application: {id}"
        )));
    }
    if entry
        .get(KEY_EXEC)
        .map(|s| s.trim().is_empty())
        .unwrap_or(true)
    {
        return Err(LinomeError::Validation(format!(
            "desktop entry has no Exec command: {id}"
        )));
    }
    let updated = upsert_desktop_entry_key(content, KEY_AUTOSTART_ENABLED, "true");
    let updated = upsert_desktop_entry_key(&updated, KEY_HIDDEN, "false");

    fs::create_dir_all(autostart_dir)?;
    match write_regular_file_atomic_new(autostart_dir, &target, &updated) {
        Ok(()) => {}
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
            return Err(LinomeError::Validation(format!(
                "startup application already exists: {id}"
            )));
        }
        Err(e) => return Err(LinomeError::Io(e)),
    }

    read_startup_app_from_path(&target).ok_or_else(|| {
        LinomeError::Validation(format!("failed to parse created startup file: {id}"))
    })
}

pub fn add_startup_app_from_desktop(
    autostart_dir: &Path,
    source_desktop: &Path,
) -> Result<StartupApp> {
    let file_name = source_desktop
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| LinomeError::Validation("invalid source desktop file path".to_string()))?;
    let id = validate_desktop_id(file_name)?;
    let content = fs::read_to_string(source_desktop)?;
    add_startup_app_from_content(autostart_dir, &id, &content)
}

pub fn add_startup_app_by_id(
    autostart_dir: &Path,
    app_dirs: &[PathBuf],
    app_id: &str,
) -> Result<StartupApp> {
    let id = validate_desktop_id(app_id)?;
    for dir in app_dirs {
        let direct = dir.join(&id);
        let candidate = if direct.is_file() {
            Some(direct)
        } else {
            collect_desktop_entries_in_dir(dir)
                .into_iter()
                .find(|(entry_id, _)| entry_id == &id)
                .map(|(_, path)| path)
        };
        if let Some(candidate) = candidate {
            let content = fs::read_to_string(&candidate)?;
            let entry = parse_desktop_entry(&content);
            if entry
                .get(KEY_HIDDEN)
                .and_then(|v| parse_desktop_bool(v))
                .unwrap_or(false)
            {
                return Err(LinomeError::NotFound(format!(
                    "desktop application not found: {id}"
                )));
            }
            return add_startup_app_from_content(autostart_dir, &id, &content);
        }
    }
    Err(LinomeError::NotFound(format!(
        "desktop application not found: {id}"
    )))
}

pub fn add_custom_startup_app(
    autostart_dir: &Path,
    req: &CustomStartupRequest,
) -> Result<StartupApp> {
    let name = validate_entry_value("name", &req.name, false)?;
    let exec = validate_entry_value("exec", &req.exec, false)?;
    let comment = match &req.comment {
        Some(raw) => {
            let trimmed = validate_entry_value("comment", raw, true)?;
            if trimmed.is_empty() {
                None
            } else {
                Some(trimmed)
            }
        }
        None => None,
    };

    let mut content = format!(
        "[Desktop Entry]\nType=Application\nName={name}\nExec={exec}\n"
    );
    if let Some(ref c) = comment {
        content.push_str(&format!("Comment={c}\n"));
    }
    content.push_str("X-GNOME-Autostart-enabled=true\n");

    fs::create_dir_all(autostart_dir)?;
    let slug = base_desktop_slug(&name);
    for attempt in 1u32..=10_000 {
        let id = if attempt == 1 {
            format!("{slug}.desktop")
        } else {
            format!("{slug}-{attempt}.desktop")
        };
        let target = autostart_dir.join(&id);
        match write_regular_file_atomic_new(autostart_dir, &target, &content) {
            Ok(()) => {
                return read_startup_app_from_path(&target).ok_or_else(|| {
                    LinomeError::Validation(format!("failed to parse created startup file: {id}"))
                });
            }
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(LinomeError::Io(e)),
        }
    }
    Err(LinomeError::Validation(format!(
        "unable to allocate unique startup filename for '{slug}'"
    )))
}

pub fn set_startup_app_enabled(
    autostart_dir: &Path,
    id: &str,
    enabled: bool,
) -> Result<StartupApp> {
    let id = validate_desktop_id(id)?;
    let target = autostart_dir.join(&id);
    if !target.is_file() {
        return Err(LinomeError::NotFound(format!(
            "startup application not found: {id}"
        )));
    }
    let content = fs::read_to_string(&target)?;
    let mut updated = upsert_desktop_entry_key(
        &content,
        KEY_AUTOSTART_ENABLED,
        if enabled { "true" } else { "false" },
    );
    if enabled {
        let parsed = parse_desktop_entry(&updated);
        if parsed
            .get(KEY_HIDDEN)
            .and_then(|v| parse_desktop_bool(v))
            .unwrap_or(false)
        {
            updated = upsert_desktop_entry_key(&updated, KEY_HIDDEN, "false");
        }
    }
    write_regular_file_atomic(autostart_dir, &target, &updated)?;

    read_startup_app_from_path(&target).ok_or_else(|| {
        LinomeError::Validation(format!("failed to parse updated startup file: {id}"))
    })
}

pub fn remove_startup_app(autostart_dir: &Path, id: &str) -> Result<String> {
    let id = validate_desktop_id(id)?;
    let target = autostart_dir.join(&id);
    let meta = match fs::symlink_metadata(&target) {
        Ok(meta) => meta,
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            return Err(LinomeError::NotFound(format!(
                "startup application not found: {id}"
            )));
        }
        Err(e) => return Err(e.into()),
    };
    if meta.is_dir() {
        return Err(LinomeError::Validation(format!(
            "startup entry is a directory: {id}"
        )));
    }
    fs::remove_file(target)?;
    Ok(id)
}
