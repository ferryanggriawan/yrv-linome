use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use tempfile::TempDir;

use super::path_to_file_uri;
use super::rotate::{
    list_folder_images, load_rotate_config, pick_next_image, render_rotate_systemd_service,
    render_rotate_systemd_timer, save_rotate_config, RotationOrder, WallpaperRotateConfig,
};
use super::sync::{
    load_sync_config, prune_expired, render_systemd_service, render_systemd_timer,
    resolve_linome_cli_path_from, run_sync_with_client, save_sync_config, SyncedFile,
    WallhavenCategory, WallhavenMinResolution, WallhavenSorting, WallpaperSyncConfig,
    WallpaperSyncSource, WallpaperSyncState,
};
use super::wallhaven::{
    build_wallhaven_api_url, extract_meta_image_urls, is_blocked_ip,
    parse_wallhaven_api_response, validate_outbound_url, HttpClient, HttpResponse,
};
use crate::error::{LinomeError, Result};

#[test]
fn wallpaper_uri_conversion() {
    assert_eq!(
        path_to_file_uri("file:///tmp/bg.png"),
        "file:///tmp/bg.png"
    );
    assert_eq!(
        path_to_file_uri("/home/user/My Wallpaper.jpg"),
        "file:///home/user/My%20Wallpaper.jpg"
    );
}

#[test]
fn rotate_config_roundtrip_and_validation() {
    let tmp = TempDir::new().unwrap();
    let path = tmp.path().join("wallpaper-rotate.toml");

    let cfg = WallpaperRotateConfig {
        enabled: true,
        folder: tmp.path().join("wallpapers"),
        interval_minutes: 45,
        order: RotationOrder::Sequential,
        last_applied: Some(tmp.path().join("wallpapers/a.jpg")),
    };
    save_rotate_config(&path, &cfg).unwrap();
    let loaded = load_rotate_config(&path).unwrap();
    assert_eq!(loaded, cfg);

    let mut bad = cfg.clone();
    bad.interval_minutes = 0;
    assert!(bad.validate().is_err());

    let mut bad2 = cfg.clone();
    bad2.interval_minutes = 2000;
    assert!(bad2.validate().is_err());
}

#[test]
fn list_folder_images_filters_and_sorts() {
    let tmp = TempDir::new().unwrap();
    fs::write(tmp.path().join("b.png"), b"png").unwrap();
    fs::write(tmp.path().join("a.JPG"), b"jpg").unwrap();
    fs::write(tmp.path().join("notes.txt"), b"txt").unwrap();
    fs::create_dir(tmp.path().join("subdir.jpg")).unwrap();

    let images = list_folder_images(tmp.path()).unwrap();
    let names: Vec<_> = images
        .iter()
        .map(|p| p.file_name().unwrap().to_string_lossy().to_string())
        .collect();
    assert_eq!(names, vec!["a.JPG", "b.png"]);
}

#[test]
fn pick_next_image_sequential_and_random() {
    let imgs = vec![
        PathBuf::from("/w/1.jpg"),
        PathBuf::from("/w/2.jpg"),
        PathBuf::from("/w/3.jpg"),
    ];

    assert_eq!(
        pick_next_image(&imgs, RotationOrder::Sequential, None, 0),
        Some(PathBuf::from("/w/1.jpg"))
    );
    assert_eq!(
        pick_next_image(
            &imgs,
            RotationOrder::Sequential,
            Some(Path::new("/w/2.jpg")),
            0
        ),
        Some(PathBuf::from("/w/3.jpg"))
    );
    assert_eq!(
        pick_next_image(
            &imgs,
            RotationOrder::Sequential,
            Some(Path::new("/w/3.jpg")),
            0
        ),
        Some(PathBuf::from("/w/1.jpg"))
    );

    for seed in 0..10 {
        let picked = pick_next_image(
            &imgs,
            RotationOrder::Random,
            Some(Path::new("/w/2.jpg")),
            seed,
        )
        .unwrap();
        assert_ne!(picked, PathBuf::from("/w/2.jpg"));
    }
}

#[test]
fn systemd_rotate_unit_rendering() {
    let svc = render_rotate_systemd_service(Path::new("/usr/local/bin/linome")).unwrap();
    assert!(svc.contains("ExecStart=\"/usr/local/bin/linome\" wallpaper rotate"));
    let svc_space = render_rotate_systemd_service(Path::new("/opt/my tools/linome")).unwrap();
    assert!(svc_space.contains("ExecStart=\"/opt/my tools/linome\" wallpaper rotate"));
    assert!(render_rotate_systemd_service(Path::new("linome")).is_err());
    assert!(render_rotate_systemd_service(Path::new("/usr/bin/linome\nExecStart=/evil")).is_err());
    let timer = render_rotate_systemd_timer(15);
    assert!(timer.contains("OnUnitActiveSec=15m"));
}

struct MockHttpClient {
    responses: HashMap<String, HttpResponse>,
}

impl MockHttpClient {
    fn new(items: Vec<(&str, &str, Vec<u8>)>) -> Self {
        let mut responses = HashMap::new();
        for (url, ct, body) in items {
            responses.insert(
                url.to_string(),
                HttpResponse {
                    content_type: ct.to_string(),
                    body,
                },
            );
        }
        Self { responses }
    }
}

impl HttpClient for MockHttpClient {
    fn get(&self, url: &str, _headers: &[(&str, &str)]) -> Result<HttpResponse> {
        self.responses
            .get(url)
            .cloned()
            .ok_or_else(|| LinomeError::Http(format!("unexpected URL: {url}")))
    }
}

fn fake_jpeg() -> Vec<u8> {
    vec![0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x10, b'J', b'F', b'I', b'F']
}

fn fake_png() -> Vec<u8> {
    vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00]
}

#[test]
fn sync_config_roundtrip_and_validation() {
    let tmp = TempDir::new().unwrap();
    let path = tmp.path().join("wallpaper-sync.toml");

    let cfg = WallpaperSyncConfig {
        enabled: true,
        source: WallpaperSyncSource::Wallhaven,
        wallhaven_query: "nature".to_string(),
        wallhaven_sorting: WallhavenSorting::Toplist,
        wallhaven_category: WallhavenCategory::General,
        wallhaven_min_resolution: WallhavenMinResolution::Fhd1080p,
        custom_url: String::new(),
        allow_insecure_http: false,
        download_dir: tmp.path().join("walls"),
        images_per_day: 4,
        retention_days: 14,
    };
    save_sync_config(&path, &cfg).unwrap();
    let loaded = load_sync_config(&path).unwrap();
    assert_eq!(loaded, cfg);

    // Wallhaven with empty query is valid even when enabled.
    let mut empty_query = cfg.clone();
    empty_query.wallhaven_query.clear();
    assert!(empty_query.validate().is_ok());
    assert!(empty_query.validate_for_sync().is_ok());

    // Custom requires http/https URL when enabled or syncing, but may be empty when disabled.
    let custom_disabled = WallpaperSyncConfig {
        enabled: false,
        source: WallpaperSyncSource::Custom,
        custom_url: String::new(),
        allow_insecure_http: false,
        download_dir: tmp.path().join("walls"),
        ..Default::default()
    };
    assert!(custom_disabled.validate().is_ok());
    assert!(custom_disabled.validate_for_sync().is_err());

    let custom_ok = WallpaperSyncConfig {
        enabled: true,
        source: WallpaperSyncSource::Custom,
        custom_url: "https://example.com/wall.jpg".to_string(),
        download_dir: tmp.path().join("walls"),
        ..Default::default()
    };
    assert!(custom_ok.validate().is_ok());

    let custom_http_denied = WallpaperSyncConfig {
        enabled: true,
        source: WallpaperSyncSource::Custom,
        custom_url: "http://example.com/wall.jpg".to_string(),
        allow_insecure_http: false,
        download_dir: tmp.path().join("walls"),
        ..Default::default()
    };
    assert!(custom_http_denied.validate().is_err());

    let custom_http_allowed = WallpaperSyncConfig {
        allow_insecure_http: true,
        ..custom_http_denied
    };
    assert!(custom_http_allowed.validate().is_ok());

    let mut custom_missing = custom_ok.clone();
    custom_missing.custom_url.clear();
    assert!(custom_missing.validate().is_err());

    let mut bad = cfg.clone();
    bad.images_per_day = 0;
    assert!(bad.validate().is_err());

    let mut bad2 = cfg.clone();
    bad2.retention_days = 400;
    assert!(bad2.validate().is_err());
}

#[test]
fn wallhaven_url_builder() {
    let cfg = WallpaperSyncConfig::default();
    assert_eq!(
        build_wallhaven_api_url(&cfg, 1),
        "https://wallhaven.cc/api/v1/search?purity=100&ratios=landscape&categories=100&sorting=toplist&topRange=1M&atleast=1920x1080&page=1"
    );

    let custom_filters = WallpaperSyncConfig {
        wallhaven_query: "mountain sunset".to_string(),
        wallhaven_sorting: WallhavenSorting::Latest,
        wallhaven_category: WallhavenCategory::All,
        wallhaven_min_resolution: WallhavenMinResolution::Any,
        ..Default::default()
    };
    assert_eq!(
        build_wallhaven_api_url(&custom_filters, 2),
        "https://wallhaven.cc/api/v1/search?purity=100&ratios=landscape&categories=111&sorting=date_added&q=mountain+sunset&page=2"
    );
}

#[test]
fn wallhaven_api_sync_pagination_and_deduplication() {
    let tmp = TempDir::new().unwrap();
    let dir = tmp.path().join("walls");
    let cfg = WallpaperSyncConfig {
        enabled: false,
        source: WallpaperSyncSource::Wallhaven,
        wallhaven_query: "nature".to_string(),
        wallhaven_sorting: WallhavenSorting::Toplist,
        wallhaven_category: WallhavenCategory::General,
        wallhaven_min_resolution: WallhavenMinResolution::Fhd1080p,
        custom_url: String::new(),
        allow_insecure_http: false,
        download_dir: dir.clone(),
        images_per_day: 2,
        retention_days: 7,
    };

    let page1_json = serde_json::json!({
        "data": [
            { "path": "https://w.wallhaven.cc/full/aa/wallhaven-1.jpg" },
            { "path": "https://w.wallhaven.cc/full/aa/wallhaven-2.png" },
            { "path": "https://w.wallhaven.cc/full/aa/wallhaven-3.jpg" }
        ],
        "meta": { "current_page": 1, "last_page": 2 }
    })
    .to_string()
    .into_bytes();

    let page2_json = serde_json::json!({
        "data": [
            { "path": "https://w.wallhaven.cc/full/aa/wallhaven-2.png" },
            { "path": "https://w.wallhaven.cc/full/aa/wallhaven-4.jpg" }
        ],
        "meta": { "current_page": 2, "last_page": 2 }
    })
    .to_string()
    .into_bytes();

    let space_json = serde_json::json!({
        "data": [
            { "path": "https://w.wallhaven.cc/full/bb/wallhaven-5.jpg" }
        ],
        "meta": { "current_page": 1, "last_page": 1 }
    })
    .to_string()
    .into_bytes();

    let space_cfg = WallpaperSyncConfig {
        wallhaven_query: "space".to_string(),
        ..cfg.clone()
    };

    let client = MockHttpClient::new(vec![
        (
            "https://wallhaven.cc/api/v1/search?purity=100&ratios=landscape&categories=100&sorting=toplist&topRange=1M&atleast=1920x1080&q=nature&page=1",
            "application/json",
            page1_json,
        ),
        (
            "https://wallhaven.cc/api/v1/search?purity=100&ratios=landscape&categories=100&sorting=toplist&topRange=1M&atleast=1920x1080&q=nature&page=2",
            "application/json",
            page2_json,
        ),
        (
            "https://wallhaven.cc/api/v1/search?purity=100&ratios=landscape&categories=100&sorting=toplist&topRange=1M&atleast=1920x1080&q=space&page=1",
            "application/json",
            space_json,
        ),
        (
            "https://w.wallhaven.cc/full/aa/wallhaven-1.jpg",
            "image/jpeg",
            fake_jpeg(),
        ),
        (
            "https://w.wallhaven.cc/full/aa/wallhaven-2.png",
            "image/png",
            fake_png(),
        ),
        (
            "https://w.wallhaven.cc/full/aa/wallhaven-4.jpg",
            "image/jpeg",
            fake_jpeg(),
        ),
        (
            "https://w.wallhaven.cc/full/bb/wallhaven-5.jpg",
            "image/jpeg",
            fake_jpeg(),
        ),
    ]);

    let now = Utc::now();
    let report1 = run_sync_with_client(&cfg, &client, now).unwrap();
    assert_eq!(report1.downloaded.len(), 2);
    assert_eq!(report1.skipped_duplicates, 0);

    let report2 = run_sync_with_client(&cfg, &client, now).unwrap();
    assert_eq!(report2.downloaded.len(), 1);
    assert_eq!(report2.skipped_duplicates, 1);

    // Changing query resets next_page back to 1.
    let report3 = run_sync_with_client(&space_cfg, &client, now).unwrap();
    assert_eq!(report3.downloaded.len(), 1);
    let state = WallpaperSyncState::load(&dir).unwrap();
    assert_eq!(
        state.last_wallhaven_target.as_deref(),
        Some("q=space|s=toplist|c=general|r=1080p")
    );
    assert_eq!(state.next_page, 1);
}

#[test]
fn html_og_image_extraction_and_direct_download() {
    let html = r#"
        <html><head>
          <meta property="og:image:width" content="1200">
          <meta property="og:image" content="/assets/hero.png?v=1&amp;size=lg">
        </head></html>
    "#;
    let urls = extract_meta_image_urls(html, "https://example.com/gallery/view", false);
    assert_eq!(
        urls,
        vec!["https://example.com/assets/hero.png?v=1&size=lg".to_string()]
    );

    let mixed_html = r#"
        <html><head>
          <meta property="og:image" content="http://insecure.example.com/a.jpg">
          <meta property="twitter:image" content="https://secure.example.com/b.jpg">
        </head></html>
    "#;
    assert_eq!(
        extract_meta_image_urls(mixed_html, "https://example.com/", false),
        vec!["https://secure.example.com/b.jpg".to_string()]
    );
    assert_eq!(
        extract_meta_image_urls(mixed_html, "https://example.com/", true),
        vec![
            "http://insecure.example.com/a.jpg".to_string(),
            "https://secure.example.com/b.jpg".to_string()
        ]
    );

    let tmp = TempDir::new().unwrap();
    let cfg = WallpaperSyncConfig {
        source: WallpaperSyncSource::Custom,
        custom_url: "https://example.com/gallery/view".to_string(),
        download_dir: tmp.path().join("walls"),
        images_per_day: 1,
        retention_days: 7,
        ..Default::default()
    };
    let client = MockHttpClient::new(vec![
        (
            "https://example.com/gallery/view",
            "text/html",
            html.as_bytes().to_vec(),
        ),
        (
            "https://example.com/assets/hero.png?v=1&size=lg",
            "image/png",
            fake_png(),
        ),
    ]);
    let report = run_sync_with_client(&cfg, &client, Utc::now()).unwrap();
    assert_eq!(report.downloaded.len(), 1);
    assert!(report.downloaded[0].to_string_lossy().ends_with(".png"));
}

#[test]
fn retention_cleanup_preserves_untracked_files() {
    let tmp = TempDir::new().unwrap();
    let dir = tmp.path().join("walls");
    fs::create_dir_all(&dir).unwrap();

    let personal = dir.join("my-family-photo.jpg");
    fs::write(&personal, fake_jpeg()).unwrap();

    let old_managed = dir.join("linome-20200101-000000-aaaaaaaa.jpg");
    fs::write(&old_managed, fake_jpeg()).unwrap();

    let fresh_managed = dir.join("linome-20261221-000000-bbbbbbbb.jpg");
    fs::write(&fresh_managed, fake_jpeg()).unwrap();

    let now = DateTime::parse_from_rfc3339("2026-12-22T12:00:00Z")
        .unwrap()
        .with_timezone(&Utc);

    let mut state = WallpaperSyncState {
        next_page: 1,
        last_wallhaven_target: None,
        downloaded_urls: Vec::new(),
        entries: vec![
            SyncedFile {
                filename: "linome-20200101-000000-aaaaaaaa.jpg".to_string(),
                source_url: "https://example.com/old.jpg".to_string(),
                downloaded_at: "2020-01-01T00:00:00Z".to_string(),
            },
            SyncedFile {
                filename: "linome-20261221-000000-bbbbbbbb.jpg".to_string(),
                source_url: "https://example.com/fresh.jpg".to_string(),
                downloaded_at: "2026-12-21T00:00:00Z".to_string(),
            },
        ],
    };

    let deleted = prune_expired(&dir, &mut state, 7, now);
    assert_eq!(deleted, vec![old_managed.clone()]);
    assert!(!old_managed.exists());
    assert!(fresh_managed.exists());
    assert!(personal.exists());
    assert_eq!(state.entries.len(), 1);
}

#[test]
fn systemd_unit_rendering() {
    let svc = render_systemd_service(Path::new("/home/user/.local/bin/linome")).unwrap();
    assert!(svc.contains("ExecStart=\"/home/user/.local/bin/linome\" wallpaper sync"));
    assert!(render_systemd_service(Path::new("linome")).is_err());
    assert!(render_systemd_service(Path::new("/usr/bin/linome\r\n")).is_err());
    let timer = render_systemd_timer();
    assert!(timer.contains("OnCalendar=daily"));
    assert!(timer.contains("Persistent=true"));
}

#[test]
fn resolve_linome_cli_path_priority() {
    let tmp = TempDir::new().unwrap();
    let sys_dir = tmp.path().join("usr/bin");
    let home_dir = tmp.path().join("home/user");
    let local_bin_dir = home_dir.join(".local/bin");
    let path_bin_dir = tmp.path().join("custom/bin");
    fs::create_dir_all(&sys_dir).unwrap();
    fs::create_dir_all(&local_bin_dir).unwrap();
    fs::create_dir_all(&path_bin_dir).unwrap();

    let sys_exe = sys_dir.join("linome-gui");
    let sys_cli = sys_dir.join("linome");
    let local_cli = local_bin_dir.join("linome");
    let path_cli = path_bin_dir.join("linome");
    fs::write(&sys_exe, "").unwrap();
    fs::write(&sys_cli, "").unwrap();
    fs::write(&local_cli, "").unwrap();
    fs::write(&path_cli, "").unwrap();

    // 1. Sibling of current_exe wins over ~/.local/bin/linome
    assert_eq!(
        resolve_linome_cli_path_from(
            Some(sys_exe.clone()),
            Some(home_dir.clone()),
            &sys_cli,
            None
        )
        .unwrap(),
        sys_cli
    );

    // 2. Without sibling, ~/.local/bin/linome wins over system_bin
    let other_exe = tmp.path().join("opt/linome-gui");
    assert_eq!(
        resolve_linome_cli_path_from(
            Some(other_exe.clone()),
            Some(home_dir.clone()),
            &sys_cli,
            None
        )
        .unwrap(),
        local_cli
    );

    // 3. Without sibling or ~/.local/bin/linome, system_bin is used
    let empty_home = tmp.path().join("empty_home");
    assert_eq!(
        resolve_linome_cli_path_from(
            Some(other_exe.clone()),
            Some(empty_home.clone()),
            &sys_cli,
            None
        )
        .unwrap(),
        sys_cli
    );

    // 4. Searches PATH when standard locations are absent
    assert_eq!(
        resolve_linome_cli_path_from(
            Some(other_exe.clone()),
            Some(empty_home.clone()),
            &tmp.path().join("missing/linome"),
            Some(path_bin_dir.as_os_str())
        )
        .unwrap(),
        path_cli
    );

    // 5. Errors when no absolute binary path is found
    assert!(resolve_linome_cli_path_from(
        Some(other_exe),
        Some(empty_home),
        &tmp.path().join("missing/linome"),
        None
    )
    .is_err());
}

#[test]
fn ssrf_and_url_validation_blocks_unsafe_targets() {
    use std::net::IpAddr;

    for blocked in [
        "127.0.0.1",
        "10.0.0.1",
        "172.16.0.1",
        "192.168.1.1",
        "169.254.169.254",
        "100.64.0.1",
        "0.0.0.0",
        "::1",
        "fc00::1",
        "fe80::1",
        "::ffff:127.0.0.1",
    ] {
        let ip: IpAddr = blocked.parse().unwrap();
        assert!(is_blocked_ip(ip), "expected {blocked} to be blocked");
    }
    assert!(!is_blocked_ip("93.184.216.34".parse().unwrap()));

    for bad_url in [
        "http://93.184.216.34/a.jpg",
        "https://127.0.0.1/a.jpg",
        "https://[::1]/a.jpg",
        "https://169.254.169.254/latest/meta-data/",
        "https://10.0.0.1/a.jpg",
        "https://172.16.0.1/a.jpg",
        "https://192.168.1.1/a.jpg",
        "https://[fc00::1]/a.jpg",
        "https://[fe80::1]/a.jpg",
        "https://[::ffff:127.0.0.1]/a.jpg",
        "https://localhost/a.jpg",
        "https://sub.localhost/a.jpg",
        "file:///etc/passwd",
        "ftp://93.184.216.34/a.jpg",
        "https://user:pass@93.184.216.34/a.jpg",
    ] {
        assert!(
            validate_outbound_url(bad_url, false).is_err(),
            "expected {bad_url} to be rejected"
        );
    }

    assert!(validate_outbound_url("http://93.184.216.34/a.jpg", true).is_ok());
    assert!(validate_outbound_url("https://93.184.216.34/a.jpg", false).is_ok());
}

#[test]
fn wallhaven_api_response_ignores_http_urls() {
    let body = serde_json::json!({
        "data": [
            { "path": "http://w.wallhaven.cc/full/aa/insecure.jpg" },
            { "path": "https://w.wallhaven.cc/full/aa/secure.jpg" }
        ],
        "meta": { "last_page": 3 }
    })
    .to_string()
    .into_bytes();

    let (urls, last_page) = parse_wallhaven_api_response(&body).unwrap();
    assert_eq!(urls, vec!["https://w.wallhaven.cc/full/aa/secure.jpg"]);
    assert_eq!(last_page, 3);
}
