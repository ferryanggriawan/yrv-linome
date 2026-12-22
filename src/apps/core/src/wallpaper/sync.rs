use std::ffi::OsStr;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

use chrono::{DateTime, Utc};
use directories::UserDirs;
use serde::{Deserialize, Serialize};
use tempfile::NamedTempFile;

pub use super::wallhaven::{
    build_wallhaven_api_url, detect_image_extension, extract_meta_image_urls, is_blocked_ip,
    parse_wallhaven_api_response, validate_outbound_url, HttpClient, HttpResponse, UreqHttpClient,
    WallhavenCategory, WallhavenMinResolution, WallhavenSorting, WallpaperSyncSource,
};
use crate::error::{LinomeError, Result};
use crate::paths;

pub const SYNC_CONFIG_FILE: &str = "wallpaper-sync.toml";
pub const SYNC_STATE_FILE: &str = ".linome-sync-state.toml";
pub const SYSTEMD_SERVICE_NAME: &str = "linome-wallpaper-sync.service";
pub const SYSTEMD_TIMER_NAME: &str = "linome-wallpaper-sync.timer";
pub const MANAGED_FILE_PREFIX: &str = "linome-";
pub const MAX_IMAGE_BYTES: u64 = 50 * 1024 * 1024;
pub const MAX_IMAGES_PER_DAY: u32 = 50;
pub const MAX_RETENTION_DAYS: u32 = 365;
pub const MAX_TRACKED_URLS: usize = 1000;

pub fn default_download_dir() -> PathBuf {
    if let Some(user_dirs) = UserDirs::new() {
        if let Some(pictures) = user_dirs.picture_dir() {
            return pictures.join("Linome");
        }
    }
    if let Ok(data_dir) = paths::data_local_dir() {
        return data_dir.join("wallpapers");
    }
    PathBuf::from("wallpapers")
}


#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct WallpaperSyncConfig {
    pub enabled: bool,
    pub source: WallpaperSyncSource,
    pub wallhaven_query: String,
    pub wallhaven_sorting: WallhavenSorting,
    pub wallhaven_category: WallhavenCategory,
    pub wallhaven_min_resolution: WallhavenMinResolution,
    pub custom_url: String,
    pub allow_insecure_http: bool,
    pub download_dir: PathBuf,
    pub images_per_day: u32,
    pub retention_days: u32,
}

impl Default for WallpaperSyncConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            source: WallpaperSyncSource::Wallhaven,
            wallhaven_query: String::new(),
            wallhaven_sorting: WallhavenSorting::Toplist,
            wallhaven_category: WallhavenCategory::General,
            wallhaven_min_resolution: WallhavenMinResolution::Fhd1080p,
            custom_url: String::new(),
            allow_insecure_http: false,
            download_dir: default_download_dir(),
            images_per_day: 3,
            retention_days: 7,
        }
    }
}

fn validate_custom_url_scheme(url: &str, allow_http: bool) -> Result<()> {
    if url.starts_with("https://") {
        return Ok(());
    }
    if url.starts_with("http://") {
        if allow_http {
            return Ok(());
        }
        return Err(LinomeError::Validation(
            "custom_url must use https:// (set allow_insecure_http = true to permit http://)"
                .to_string(),
        ));
    }
    Err(LinomeError::Validation(
        "custom_url must start with https:// (or http:// when allow_insecure_http is enabled)"
            .to_string(),
    ))
}

impl WallpaperSyncConfig {
    fn validate_active_source(&self) -> Result<()> {
        match self.source {
            WallpaperSyncSource::Wallhaven => Ok(()),
            WallpaperSyncSource::Custom => {
                let url = self.custom_url.trim();
                if url.is_empty() {
                    return Err(LinomeError::Validation(
                        "custom_url is required when source is custom".to_string(),
                    ));
                }
                validate_custom_url_scheme(url, self.allow_insecure_http)
            }
        }
    }

    pub fn validate(&self) -> Result<()> {
        if !(1..=MAX_IMAGES_PER_DAY).contains(&self.images_per_day) {
            return Err(LinomeError::Validation(format!(
                "images_per_day must be between 1 and {MAX_IMAGES_PER_DAY}"
            )));
        }
        if self.retention_days > MAX_RETENTION_DAYS {
            return Err(LinomeError::Validation(format!(
                "retention_days must be between 0 and {MAX_RETENTION_DAYS}"
            )));
        }
        if self.download_dir.as_os_str().is_empty() {
            return Err(LinomeError::Validation(
                "download_dir cannot be empty".to_string(),
            ));
        }
        let custom_url = self.custom_url.trim();
        if !custom_url.is_empty() {
            validate_custom_url_scheme(custom_url, self.allow_insecure_http)?;
        }
        if self.enabled {
            self.validate_active_source()?;
        }
        Ok(())
    }

    pub fn validate_for_sync(&self) -> Result<()> {
        self.validate()?;
        self.validate_active_source()?;
        Ok(())
    }
}

pub fn default_sync_config_path() -> Result<PathBuf> {
    Ok(paths::config_dir()?.join(SYNC_CONFIG_FILE))
}

pub fn load_sync_config(path: &Path) -> Result<WallpaperSyncConfig> {
    if !path.exists() {
        return Ok(WallpaperSyncConfig::default());
    }
    let content = fs::read_to_string(path)?;
    let cfg: WallpaperSyncConfig = toml::from_str(&content)?;
    Ok(cfg)
}

pub fn save_sync_config(path: &Path, cfg: &WallpaperSyncConfig) -> Result<()> {
    cfg.validate()?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let content = toml::to_string_pretty(cfg)?;
    fs::write(path, content)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let perms = fs::Permissions::from_mode(0o600);
        let _ = fs::set_permissions(path, perms);
    }
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncedFile {
    pub filename: String,
    pub source_url: String,
    pub downloaded_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct WallpaperSyncState {
    pub next_page: u32,
    pub last_wallhaven_target: Option<String>,
    pub downloaded_urls: Vec<String>,
    pub entries: Vec<SyncedFile>,
}

impl Default for WallpaperSyncState {
    fn default() -> Self {
        Self {
            next_page: 1,
            last_wallhaven_target: None,
            downloaded_urls: Vec::new(),
            entries: Vec::new(),
        }
    }
}

impl WallpaperSyncState {
    pub fn load(download_dir: &Path) -> Result<Self> {
        let path = download_dir.join(SYNC_STATE_FILE);
        if !path.exists() {
            return Ok(Self::default());
        }
        let content = fs::read_to_string(path)?;
        let mut state: Self = toml::from_str(&content)?;
        if state.next_page == 0 {
            state.next_page = 1;
        }
        Ok(state)
    }

    pub fn save(&self, download_dir: &Path) -> Result<()> {
        fs::create_dir_all(download_dir)?;
        let path = download_dir.join(SYNC_STATE_FILE);
        let content = toml::to_string_pretty(self)?;
        fs::write(path, content)?;
        Ok(())
    }

    fn record_url(&mut self, url: String) {
        if !self.downloaded_urls.contains(&url) {
            self.downloaded_urls.push(url);
            if self.downloaded_urls.len() > MAX_TRACKED_URLS {
                let overflow = self.downloaded_urls.len() - MAX_TRACKED_URLS;
                self.downloaded_urls.drain(0..overflow);
            }
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WallpaperSyncReport {
    pub downloaded: Vec<PathBuf>,
    pub deleted: Vec<PathBuf>,
    pub skipped_duplicates: usize,
}

fn fnv1a_32(input: &str) -> u32 {
    let mut hash: u32 = 0x811c9dc5;
    for byte in input.bytes() {
        hash ^= byte as u32;
        hash = hash.wrapping_mul(0x01000193);
    }
    hash
}

fn write_image_atomically(
    download_dir: &Path,
    source_url: &str,
    bytes: &[u8],
    now: DateTime<Utc>,
) -> Result<(String, PathBuf)> {
    let ext = detect_image_extension(bytes).ok_or_else(|| {
        LinomeError::Validation(format!("downloaded data from {source_url} is not a valid image"))
    })?;
    let timestamp = now.format("%Y%m%d-%H%M%S");
    let hash = fnv1a_32(source_url);
    let filename = format!("{MANAGED_FILE_PREFIX}{timestamp}-{hash:08x}.{ext}");
    let dest = download_dir.join(&filename);
    let mut tmp = NamedTempFile::new_in(download_dir)?;
    tmp.write_all(bytes)?;
    tmp.persist(&dest).map_err(|e| LinomeError::Io(e.error))?;
    Ok((filename, dest))
}

pub(super) fn prune_expired(
    download_dir: &Path,
    state: &mut WallpaperSyncState,
    retention_days: u32,
    now: DateTime<Utc>,
) -> Vec<PathBuf> {
    if retention_days == 0 {
        return Vec::new();
    }

    let cutoff = now - chrono::Duration::days(i64::from(retention_days));
    let mut deleted = Vec::new();
    let mut retained = Vec::with_capacity(state.entries.len());

    for entry in state.entries.drain(..) {
        let is_managed = entry.filename.starts_with(MANAGED_FILE_PREFIX)
            && !entry.filename.contains('/')
            && !entry.filename.contains('\\');

        let expired = DateTime::parse_from_rfc3339(&entry.downloaded_at)
            .map(|dt| dt.with_timezone(&Utc) < cutoff)
            .unwrap_or(false);

        if is_managed && expired {
            let path = download_dir.join(&entry.filename);
            if path.exists() {
                if fs::remove_file(&path).is_ok() {
                    deleted.push(path);
                } else {
                    retained.push(entry);
                }
            }
            // Drop stale entry even if the file was already removed externally.
        } else {
            retained.push(entry);
        }
    }

    state.entries = retained;
    deleted
}

pub fn run_sync_with_client(
    cfg: &WallpaperSyncConfig,
    client: &dyn HttpClient,
    now: DateTime<Utc>,
) -> Result<WallpaperSyncReport> {
    cfg.validate_for_sync()?;
    fs::create_dir_all(&cfg.download_dir)?;

    let mut state = WallpaperSyncState::load(&cfg.download_dir)?;
    let mut report = WallpaperSyncReport::default();

    let mut pending_candidates: Vec<String> = Vec::new();
    let mut direct_fetched: Option<(String, Vec<u8>)> = None;

    match cfg.source {
        WallpaperSyncSource::Wallhaven => {
            let target_key = format!(
                "q={}|s={}|c={}|r={}",
                cfg.wallhaven_query.trim(),
                cfg.wallhaven_sorting,
                cfg.wallhaven_category,
                cfg.wallhaven_min_resolution
            );
            if state.last_wallhaven_target.as_deref() != Some(target_key.as_str()) {
                state.next_page = 1;
                state.last_wallhaven_target = Some(target_key);
            }

            let api_url = build_wallhaven_api_url(cfg, state.next_page);
            let resp = client.get(&api_url, &[])?;
            let (urls, last_page) = parse_wallhaven_api_response(&resp.body)?;
            if urls.is_empty()
                || state.next_page >= last_page
                || cfg.wallhaven_sorting == WallhavenSorting::Random
            {
                state.next_page = 1;
            } else {
                state.next_page = state.next_page.saturating_add(1);
            }
            pending_candidates = urls;
        }
        WallpaperSyncSource::Custom => {
            let source = cfg.custom_url.trim();
            let resp = client.get(source, &[])?;
            if resp.content_type.starts_with("image/")
                || detect_image_extension(&resp.body).is_some()
            {
                direct_fetched = Some((source.to_string(), resp.body));
            } else {
                let html = String::from_utf8_lossy(&resp.body);
                pending_candidates =
                    extract_meta_image_urls(&html, source, cfg.allow_insecure_http);
                if pending_candidates.is_empty() {
                    return Err(LinomeError::Validation(format!(
                        "no downloadable images found at {source}"
                    )));
                }
            }
        }
    }

    let limit = cfg.images_per_day as usize;

    if let Some((url, body)) = direct_fetched {
        if state.downloaded_urls.contains(&url) {
            report.skipped_duplicates += 1;
        } else if detect_image_extension(&body).is_some() {
            let (filename, path) = write_image_atomically(&cfg.download_dir, &url, &body, now)?;
            state.entries.push(SyncedFile {
                filename,
                source_url: url.clone(),
                downloaded_at: now.to_rfc3339(),
            });
            state.record_url(url);
            report.downloaded.push(path);
        } else {
            return Err(LinomeError::Validation(format!(
                "URL {url} did not return a valid JPEG, PNG, or WebP image"
            )));
        }
    } else {
        for url in pending_candidates {
            if report.downloaded.len() >= limit {
                break;
            }
            if state.downloaded_urls.contains(&url) {
                report.skipped_duplicates += 1;
                continue;
            }
            let resp = client.get(&url, &[])?;
            if detect_image_extension(&resp.body).is_none() {
                continue;
            }
            let (filename, path) =
                write_image_atomically(&cfg.download_dir, &url, &resp.body, now)?;
            state.entries.push(SyncedFile {
                filename,
                source_url: url.clone(),
                downloaded_at: now.to_rfc3339(),
            });
            state.record_url(url);
            report.downloaded.push(path);
        }
    }

    report.deleted = prune_expired(&cfg.download_dir, &mut state, cfg.retention_days, now);
    state.save(&cfg.download_dir)?;

    Ok(report)
}

pub fn run_sync(cfg: &WallpaperSyncConfig) -> Result<WallpaperSyncReport> {
    let client = UreqHttpClient::new(cfg.allow_insecure_http);
    run_sync_with_client(cfg, &client, Utc::now())
}

pub(super) fn resolve_linome_cli_path_from(
    current_exe: Option<PathBuf>,
    home: Option<PathBuf>,
    system_bin: &Path,
    path_env: Option<&OsStr>,
) -> Result<PathBuf> {
    if let Some(exe) = current_exe {
        if let Some(dir) = exe.parent() {
            let sibling = dir.join("linome");
            if sibling.is_absolute() && sibling.is_file() {
                return Ok(sibling);
            }
        }
    }
    if let Some(home) = home {
        let local_bin = home.join(".local/bin/linome");
        if local_bin.is_absolute() && local_bin.is_file() {
            return Ok(local_bin);
        }
    }
    if system_bin.is_absolute() && system_bin.is_file() {
        return Ok(system_bin.to_path_buf());
    }
    if let Some(path_var) = path_env {
        for dir in std::env::split_paths(path_var) {
            let candidate = dir.join("linome");
            if candidate.is_absolute() && candidate.is_file() {
                return Ok(candidate);
            }
        }
    }
    Err(LinomeError::Validation(
        "could not locate absolute path to 'linome' CLI binary".to_string(),
    ))
}

pub fn resolve_linome_cli_path() -> Result<PathBuf> {
    resolve_linome_cli_path_from(
        std::env::current_exe().ok(),
        std::env::var_os("HOME").map(PathBuf::from),
        Path::new("/usr/bin/linome"),
        std::env::var_os("PATH").as_deref(),
    )
}

pub(crate) fn format_systemd_exec_start(linome_bin: &Path, args: &str) -> Result<String> {
    if !linome_bin.is_absolute() {
        return Err(LinomeError::Validation(format!(
            "systemd ExecStart binary path must be absolute: {}",
            linome_bin.display()
        )));
    }
    let raw = linome_bin.to_string_lossy();
    if raw.chars().any(char::is_control) {
        return Err(LinomeError::Validation(
            "systemd ExecStart binary path contains forbidden control characters".to_string(),
        ));
    }
    let escaped = raw.replace('\\', "\\\\").replace('"', "\\\"");
    Ok(format!("ExecStart=\"{escaped}\" {args}"))
}

pub fn render_systemd_service(linome_bin: &Path) -> Result<String> {
    let exec_start = format_systemd_exec_start(linome_bin, "wallpaper sync")?;
    Ok(format!(
        "[Unit]\n\
Description=Linome daily wallpaper sync\n\
After=network-online.target\n\
Wants=network-online.target\n\
\n\
[Service]\n\
Type=oneshot\n\
{exec_start}\n"
    ))
}

pub fn render_systemd_timer() -> String {
    "[Unit]\n\
Description=Run Linome wallpaper sync daily\n\
\n\
[Timer]\n\
OnCalendar=daily\n\
Persistent=true\n\
RandomizedDelaySec=15m\n\
\n\
[Install]\n\
WantedBy=timers.target\n"
        .to_string()
}

pub fn apply_systemd_timer(enabled: bool) -> Result<()> {
    let base_dirs = directories::BaseDirs::new().ok_or_else(|| {
        LinomeError::Validation("unable to determine user config directory".to_string())
    })?;
    let unit_dir = base_dirs.config_dir().join("systemd").join("user");
    let service_path = unit_dir.join(SYSTEMD_SERVICE_NAME);
    let timer_path = unit_dir.join(SYSTEMD_TIMER_NAME);

    if enabled {
        fs::create_dir_all(&unit_dir)?;
        let bin = resolve_linome_cli_path()?;
        fs::write(&service_path, render_systemd_service(&bin)?)?;
        fs::write(&timer_path, render_systemd_timer())?;

        run_systemctl_user(&["daemon-reload"])?;
        run_systemctl_user(&["enable", "--now", SYSTEMD_TIMER_NAME])?;
    } else if timer_path.exists() {
        let _ = run_systemctl_user(&["disable", "--now", SYSTEMD_TIMER_NAME]);
    }
    Ok(())
}

pub(crate) fn run_systemctl_user(args: &[&str]) -> Result<()> {
    let output = Command::new(paths::resolve_system_binary("systemctl"))
        .arg("--user")
        .args(args)
        .output()
        .map_err(|e| LinomeError::CommandFailed {
            command: format!("systemctl --user {}", args.join(" ")),
            message: e.to_string(),
        })?;

    if !output.status.success() {
        return Err(LinomeError::CommandFailed {
            command: format!("systemctl --user {}", args.join(" ")),
            message: String::from_utf8_lossy(&output.stderr).trim().to_string(),
        });
    }
    Ok(())
}
