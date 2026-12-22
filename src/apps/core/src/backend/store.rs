use std::cell::RefCell;
use std::collections::HashMap;
use std::path::Path;
use std::process::Command;

use crate::error::{LinomeError, Result};

/// Abstraction over a desktop settings store (e.g., GNOME GSettings).
pub trait SettingsStore {
    fn get(&self, schema: &str, key: &str) -> Result<String>;
    fn set(&self, schema: &str, key: &str, value: &str) -> Result<()>;
    fn reset(&self, schema: &str, key: &str) -> Result<()>;

    fn get_in_schemadir(
        &self,
        _schemadir: Option<&Path>,
        schema: &str,
        key: &str,
    ) -> Result<String> {
        self.get(schema, key)
    }

    fn set_in_schemadir(
        &self,
        _schemadir: Option<&Path>,
        schema: &str,
        key: &str,
        value: &str,
    ) -> Result<()> {
        self.set(schema, key, value)
    }

    fn is_system_store(&self) -> bool {
        false
    }
}

/// Quotes a string as a GVariant single-quoted literal.
pub fn quote_gvariant_string(value: &str) -> String {
    let escaped = value.replace('\\', "\\\\").replace('\'', "\\'");
    format!("'{escaped}'")
}

/// Unquotes a GVariant single-quoted literal, returning trimmed text if unquoted.
pub fn unquote_gvariant_string(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.len() >= 2 && trimmed.starts_with('\'') && trimmed.ends_with('\'') {
        let inner = &trimmed[1..trimmed.len() - 1];
        let mut out = String::with_capacity(inner.len());
        let mut chars = inner.chars();
        while let Some(ch) = chars.next() {
            if ch == '\\' {
                match chars.next() {
                    Some('\'') => out.push('\''),
                    Some('\\') => out.push('\\'),
                    Some(other) => {
                        out.push('\\');
                        out.push(other);
                    }
                    None => out.push('\\'),
                }
            } else {
                out.push(ch);
            }
        }
        out
    } else {
        trimmed.to_string()
    }
}

pub fn get_string(store: &dyn SettingsStore, schema: &str, key: &str) -> Result<String> {
    get_string_in(store, None, schema, key)
}

pub fn set_string(store: &dyn SettingsStore, schema: &str, key: &str, value: &str) -> Result<()> {
    set_string_in(store, None, schema, key, value)
}

pub fn get_string_in(
    store: &dyn SettingsStore,
    schemadir: Option<&Path>,
    schema: &str,
    key: &str,
) -> Result<String> {
    let raw = store.get_in_schemadir(schemadir, schema, key)?;
    Ok(unquote_gvariant_string(&raw))
}

pub fn set_string_in(
    store: &dyn SettingsStore,
    schemadir: Option<&Path>,
    schema: &str,
    key: &str,
    value: &str,
) -> Result<()> {
    store.set_in_schemadir(schemadir, schema, key, &quote_gvariant_string(value))
}

pub fn get_bool(store: &dyn SettingsStore, schema: &str, key: &str) -> Result<bool> {
    get_bool_in(store, None, schema, key)
}

pub fn set_bool(store: &dyn SettingsStore, schema: &str, key: &str, value: bool) -> Result<()> {
    set_bool_in(store, None, schema, key, value)
}

pub fn get_bool_in(
    store: &dyn SettingsStore,
    schemadir: Option<&Path>,
    schema: &str,
    key: &str,
) -> Result<bool> {
    let raw = store.get_in_schemadir(schemadir, schema, key)?;
    match raw.trim() {
        "true" => Ok(true),
        "false" => Ok(false),
        other => Err(LinomeError::InvalidValue {
            key: format!("{schema}.{key}"),
            value: other.to_string(),
        }),
    }
}

pub fn set_bool_in(
    store: &dyn SettingsStore,
    schemadir: Option<&Path>,
    schema: &str,
    key: &str,
    value: bool,
) -> Result<()> {
    let encoded = if value { "true" } else { "false" };
    store.set_in_schemadir(schemadir, schema, key, encoded)
}

pub fn get_i32_in(
    store: &dyn SettingsStore,
    schemadir: Option<&Path>,
    schema: &str,
    key: &str,
) -> Result<i32> {
    let raw = store.get_in_schemadir(schemadir, schema, key)?;
    raw.trim()
        .parse::<i32>()
        .map_err(|_| LinomeError::InvalidValue {
            key: format!("{schema}.{key}"),
            value: raw.trim().to_string(),
        })
}

pub fn set_i32_in(
    store: &dyn SettingsStore,
    schemadir: Option<&Path>,
    schema: &str,
    key: &str,
    value: i32,
) -> Result<()> {
    store.set_in_schemadir(schemadir, schema, key, &value.to_string())
}

pub fn get_f64(store: &dyn SettingsStore, schema: &str, key: &str) -> Result<f64> {
    get_f64_in(store, None, schema, key)
}

pub fn set_f64(store: &dyn SettingsStore, schema: &str, key: &str, value: f64) -> Result<()> {
    set_f64_in(store, None, schema, key, value)
}

pub fn get_f64_in(
    store: &dyn SettingsStore,
    schemadir: Option<&Path>,
    schema: &str,
    key: &str,
) -> Result<f64> {
    let raw = store.get_in_schemadir(schemadir, schema, key)?;
    raw.trim()
        .parse::<f64>()
        .map_err(|_| LinomeError::InvalidValue {
            key: format!("{schema}.{key}"),
            value: raw.trim().to_string(),
        })
}

pub fn set_f64_in(
    store: &dyn SettingsStore,
    schemadir: Option<&Path>,
    schema: &str,
    key: &str,
    value: f64,
) -> Result<()> {
    store.set_in_schemadir(schemadir, schema, key, &value.to_string())
}

/// Parses a GVariant string array (e.g. `@as []`, `[]`, or `['a', 'b']`).
pub fn parse_gvariant_strv(raw: &str) -> Vec<String> {
    let trimmed = raw.trim();
    let inner = trimmed
        .strip_prefix("@as")
        .map(str::trim)
        .unwrap_or(trimmed);
    let Some(content) = inner.strip_prefix('[').and_then(|s| s.strip_suffix(']')) else {
        return Vec::new();
    };
    let content = content.trim();
    if content.is_empty() {
        return Vec::new();
    }

    let mut out = Vec::new();
    let mut current = String::new();
    let mut in_quote = false;
    let mut quote_char = '\'';
    let mut escape = false;

    for ch in content.chars() {
        if escape {
            current.push(ch);
            escape = false;
            continue;
        }
        if in_quote {
            if ch == '\\' {
                escape = true;
            } else if ch == quote_char {
                in_quote = false;
                out.push(std::mem::take(&mut current));
            } else {
                current.push(ch);
            }
        } else if ch == '\'' || ch == '"' {
            in_quote = true;
            quote_char = ch;
        }
    }
    out
}

/// Formats a slice of strings as a GVariant string array literal.
pub fn format_gvariant_strv(items: &[String]) -> String {
    if items.is_empty() {
        return "@as []".to_string();
    }
    let quoted: Vec<String> = items.iter().map(|s| quote_gvariant_string(s)).collect();
    format!("[{}]", quoted.join(", "))
}

pub fn get_strv(store: &dyn SettingsStore, schema: &str, key: &str) -> Result<Vec<String>> {
    let raw = store.get(schema, key)?;
    Ok(parse_gvariant_strv(&raw))
}

pub fn set_strv(
    store: &dyn SettingsStore,
    schema: &str,
    key: &str,
    values: &[String],
) -> Result<()> {
    store.set(schema, key, &format_gvariant_strv(values))
}

/// Settings backend backed by `/usr/bin/gsettings`.
#[derive(Debug, Default, Clone)]
pub struct GSettingsCliStore {
    binary: String,
}

impl GSettingsCliStore {
    pub fn new() -> Self {
        Self {
            binary: "/usr/bin/gsettings".to_string(),
        }
    }

    pub fn with_binary(binary: impl Into<String>) -> Self {
        Self {
            binary: binary.into(),
        }
    }

    fn run(&self, args: &[&str]) -> Result<String> {
        let output = Command::new(&self.binary).args(args).output().map_err(|e| {
            LinomeError::CommandFailed {
                command: format!("{} {}", self.binary, args.join(" ")),
                message: e.to_string(),
            }
        })?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
            return Err(LinomeError::CommandFailed {
                command: format!("{} {}", self.binary, args.join(" ")),
                message: if stderr.is_empty() {
                    format!("exited with status {}", output.status)
                } else {
                    stderr
                },
            });
        }

        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    }
}

impl SettingsStore for GSettingsCliStore {
    fn get(&self, schema: &str, key: &str) -> Result<String> {
        self.run(&["get", schema, key])
    }

    fn set(&self, schema: &str, key: &str, value: &str) -> Result<()> {
        let _ = self.run(&["set", schema, key, value])?;
        Ok(())
    }

    fn reset(&self, schema: &str, key: &str) -> Result<()> {
        let _ = self.run(&["reset", schema, key])?;
        Ok(())
    }

    fn get_in_schemadir(
        &self,
        schemadir: Option<&Path>,
        schema: &str,
        key: &str,
    ) -> Result<String> {
        if let Some(dir) = schemadir {
            let dir_str = dir.to_string_lossy();
            self.run(&["--schemadir", &dir_str, "get", schema, key])
        } else {
            self.get(schema, key)
        }
    }

    fn set_in_schemadir(
        &self,
        schemadir: Option<&Path>,
        schema: &str,
        key: &str,
        value: &str,
    ) -> Result<()> {
        if let Some(dir) = schemadir {
            let dir_str = dir.to_string_lossy();
            let _ = self.run(&["--schemadir", &dir_str, "set", schema, key, value])?;
            Ok(())
        } else {
            self.set(schema, key, value)
        }
    }

    fn is_system_store(&self) -> bool {
        true
    }
}

/// In-memory settings backend for deterministic unit tests.
#[derive(Debug, Default)]
pub struct MemorySettingsStore {
    values: RefCell<HashMap<(String, String), String>>,
}

impl MemorySettingsStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_entries<I, S1, S2, S3>(entries: I) -> Self
    where
        I: IntoIterator<Item = (S1, S2, S3)>,
        S1: Into<String>,
        S2: Into<String>,
        S3: Into<String>,
    {
        let mut map = HashMap::new();
        for (schema, key, val) in entries {
            map.insert((schema.into(), key.into()), val.into());
        }
        Self {
            values: RefCell::new(map),
        }
    }

    pub fn raw_get(&self, schema: &str, key: &str) -> Option<String> {
        self.values
            .borrow()
            .get(&(schema.to_string(), key.to_string()))
            .cloned()
    }
}

impl SettingsStore for MemorySettingsStore {
    fn get(&self, schema: &str, key: &str) -> Result<String> {
        self.values
            .borrow()
            .get(&(schema.to_string(), key.to_string()))
            .cloned()
            .ok_or_else(|| LinomeError::NotFound(format!("{schema}.{key}")))
    }

    fn set(&self, schema: &str, key: &str, value: &str) -> Result<()> {
        self.values
            .borrow_mut()
            .insert((schema.to_string(), key.to_string()), value.to_string());
        Ok(())
    }

    fn reset(&self, schema: &str, key: &str) -> Result<()> {
        self.values
            .borrow_mut()
            .remove(&(schema.to_string(), key.to_string()));
        Ok(())
    }
}
