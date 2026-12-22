use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

fn home_dir() -> Option<PathBuf> {
    std::env::var_os("HOME").map(PathBuf::from)
}

fn theme_search_dirs() -> Vec<PathBuf> {
    let mut dirs = vec![PathBuf::from("/usr/share/themes")];
    if let Some(home) = home_dir() {
        dirs.push(home.join(".local/share/themes"));
        dirs.push(home.join(".themes"));
    }
    dirs
}

fn icon_search_dirs() -> Vec<PathBuf> {
    let mut dirs = vec![PathBuf::from("/usr/share/icons")];
    if let Some(home) = home_dir() {
        dirs.push(home.join(".local/share/icons"));
        dirs.push(home.join(".icons"));
    }
    dirs
}

fn scan_dirs<F>(dirs: &[PathBuf], predicate: F) -> Vec<String>
where
    F: Fn(&Path) -> bool,
{
    let mut found = BTreeSet::new();
    for dir in dirs {
        let Ok(entries) = fs::read_dir(dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }
            if !predicate(&path) {
                continue;
            }
            if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                found.insert(name.to_string());
            }
        }
    }
    found.into_iter().collect()
}

/// Lists installed GTK themes across system and user directories.
pub fn list_gtk_themes() -> Vec<String> {
    scan_dirs(&theme_search_dirs(), |path| {
        path.join("gtk-3.0").is_dir()
            || path.join("gtk-4.0").is_dir()
            || path.join("index.theme").is_file()
    })
}

fn is_not_default_dir(path: &Path) -> bool {
    path.file_name().and_then(|n| n.to_str()) != Some("default")
}

pub(super) fn list_icon_themes_in(dirs: &[PathBuf]) -> Vec<String> {
    scan_dirs(dirs, |path| {
        is_not_default_dir(path) && path.join("index.theme").is_file()
    })
}

pub(super) fn list_cursor_themes_in(dirs: &[PathBuf]) -> Vec<String> {
    scan_dirs(dirs, |path| {
        is_not_default_dir(path)
            && path.join("cursors").is_dir()
            && path.join("index.theme").is_file()
    })
}

/// Lists installed icon themes across system and user directories.
pub fn list_icon_themes() -> Vec<String> {
    list_icon_themes_in(&icon_search_dirs())
}

/// Lists installed cursor themes across system and user directories.
pub fn list_cursor_themes() -> Vec<String> {
    list_cursor_themes_in(&icon_search_dirs())
}

const MANAGED_SHELL_THEME_NAME: &str = "Linome-Shell";

fn system_shell_theme_dir() -> PathBuf {
    PathBuf::from("/usr/share/gnome-shell/theme")
}

/// Lists installed GNOME Shell themes across system and user directories,
/// excluding the managed `Linome-Shell` overlay theme.
pub fn list_shell_themes() -> Vec<String> {
    let mut found = BTreeSet::new();

    for name in scan_dirs(&[system_shell_theme_dir()], |path| {
        path.join("gnome-shell.css").is_file()
    }) {
        if name != MANAGED_SHELL_THEME_NAME {
            found.insert(name);
        }
    }

    for name in scan_dirs(&theme_search_dirs(), |path| {
        path.join("gnome-shell/gnome-shell.css").is_file()
    }) {
        if name != MANAGED_SHELL_THEME_NAME {
            found.insert(name);
        }
    }

    found.into_iter().collect()
}

/// Validates that a theme name cannot traverse directories or inject control characters.
pub fn is_safe_theme_name(name: &str) -> bool {
    !name.is_empty()
        && name != "."
        && name != ".."
        && !name.contains('/')
        && !name.contains('\\')
        && !name.contains("..")
        && !name.chars().any(char::is_control)
}

/// Resolves the `gnome-shell.css` path for a named shell theme.
pub fn resolve_shell_theme_css(name: &str) -> Option<PathBuf> {
    let trimmed = name.trim();
    if !is_safe_theme_name(trimmed) {
        return None;
    }

    let mut candidates = Vec::new();
    if let Some(home) = home_dir() {
        candidates.push(
            home.join(".local/share/themes")
                .join(trimmed)
                .join("gnome-shell/gnome-shell.css"),
        );
        candidates.push(
            home.join(".themes")
                .join(trimmed)
                .join("gnome-shell/gnome-shell.css"),
        );
    }
    candidates.push(
        PathBuf::from("/usr/share/themes")
            .join(trimmed)
            .join("gnome-shell/gnome-shell.css"),
    );
    candidates.push(
        system_shell_theme_dir()
            .join(trimmed)
            .join("gnome-shell.css"),
    );

    candidates.into_iter().find(|p| p.is_file())
}

fn extension_search_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(home) = home_dir() {
        dirs.push(home.join(".local/share/gnome-shell/extensions"));
    }
    dirs.push(PathBuf::from("/usr/share/gnome-shell/extensions"));
    dirs
}

/// Finds the compiled GSettings schema directory for a GNOME Shell extension UUID.
pub fn find_extension_schemadir(uuid: &str) -> Option<PathBuf> {
    extension_search_dirs()
        .into_iter()
        .map(|d| d.join(uuid).join("schemas"))
        .find(|p| p.is_dir())
}

/// Checks whether a GNOME Shell extension UUID is installed in user or system directories.
pub fn is_extension_installed(uuid: &str) -> bool {
    extension_search_dirs()
        .into_iter()
        .map(|d| d.join(uuid))
        .any(|p| p.is_dir())
}
