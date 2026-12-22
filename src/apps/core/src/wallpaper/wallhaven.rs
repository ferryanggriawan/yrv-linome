use std::collections::HashSet;
use std::fmt;
use std::io::Read;
use std::net::{IpAddr, Ipv4Addr, ToSocketAddrs};
use std::str::FromStr;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use url::{Host, Url};

use super::sync::{WallpaperSyncConfig, MAX_IMAGE_BYTES};
use crate::error::{LinomeError, Result};

const MAX_REDIRECTS: usize = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum WallpaperSyncSource {
    #[default]
    Wallhaven,
    Custom,
}

impl fmt::Display for WallpaperSyncSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Wallhaven => "wallhaven",
            Self::Custom => "custom",
        };
        f.write_str(s)
    }
}

impl FromStr for WallpaperSyncSource {
    type Err = LinomeError;

    fn from_str(s: &str) -> Result<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "wallhaven" => Ok(Self::Wallhaven),
            "custom" => Ok(Self::Custom),
            other => Err(LinomeError::Validation(format!(
                "invalid wallpaper sync source '{other}' (expected 'wallhaven' or 'custom')"
            ))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum WallhavenSorting {
    #[default]
    Toplist,
    Latest,
    Random,
    Favorites,
}

impl WallhavenSorting {
    pub fn api_value(&self) -> &'static str {
        match self {
            Self::Toplist => "toplist",
            Self::Latest => "date_added",
            Self::Random => "random",
            Self::Favorites => "favorites",
        }
    }
}

impl fmt::Display for WallhavenSorting {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Toplist => "toplist",
            Self::Latest => "latest",
            Self::Random => "random",
            Self::Favorites => "favorites",
        };
        f.write_str(s)
    }
}

impl FromStr for WallhavenSorting {
    type Err = LinomeError;

    fn from_str(s: &str) -> Result<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "toplist" => Ok(Self::Toplist),
            "latest" | "date_added" | "date-added" => Ok(Self::Latest),
            "random" => Ok(Self::Random),
            "favorites" => Ok(Self::Favorites),
            other => Err(LinomeError::Validation(format!(
                "invalid Wallhaven sorting '{other}' (expected 'toplist', 'latest', 'random', or 'favorites')"
            ))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum WallhavenCategory {
    #[default]
    General,
    Anime,
    People,
    All,
}

impl WallhavenCategory {
    pub fn api_value(&self) -> &'static str {
        match self {
            Self::General => "100",
            Self::Anime => "010",
            Self::People => "001",
            Self::All => "111",
        }
    }
}

impl fmt::Display for WallhavenCategory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::General => "general",
            Self::Anime => "anime",
            Self::People => "people",
            Self::All => "all",
        };
        f.write_str(s)
    }
}

impl FromStr for WallhavenCategory {
    type Err = LinomeError;

    fn from_str(s: &str) -> Result<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "general" => Ok(Self::General),
            "anime" => Ok(Self::Anime),
            "people" => Ok(Self::People),
            "all" => Ok(Self::All),
            other => Err(LinomeError::Validation(format!(
                "invalid Wallhaven category '{other}' (expected 'general', 'anime', 'people', or 'all')"
            ))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum WallhavenMinResolution {
    #[serde(rename = "any")]
    Any,
    #[default]
    #[serde(rename = "1080p")]
    Fhd1080p,
    #[serde(rename = "1440p")]
    Qhd1440p,
    #[serde(rename = "4k")]
    Uhd4k,
}

impl WallhavenMinResolution {
    pub fn api_value(&self) -> Option<&'static str> {
        match self {
            Self::Any => None,
            Self::Fhd1080p => Some("1920x1080"),
            Self::Qhd1440p => Some("2560x1440"),
            Self::Uhd4k => Some("3840x2160"),
        }
    }
}

impl fmt::Display for WallhavenMinResolution {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Any => "any",
            Self::Fhd1080p => "1080p",
            Self::Qhd1440p => "1440p",
            Self::Uhd4k => "4k",
        };
        f.write_str(s)
    }
}

impl FromStr for WallhavenMinResolution {
    type Err = LinomeError;

    fn from_str(s: &str) -> Result<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "any" => Ok(Self::Any),
            "1080p" | "1920x1080" => Ok(Self::Fhd1080p),
            "1440p" | "2560x1440" => Ok(Self::Qhd1440p),
            "4k" | "2160p" | "3840x2160" => Ok(Self::Uhd4k),
            other => Err(LinomeError::Validation(format!(
                "invalid Wallhaven minimum resolution '{other}' (expected 'any', '1080p', '1440p', or '4k')"
            ))),
        }
    }
}


#[derive(Debug, Clone)]
pub struct HttpResponse {
    pub content_type: String,
    pub body: Vec<u8>,
}

pub trait HttpClient {
    fn get(&self, url: &str, headers: &[(&str, &str)]) -> Result<HttpResponse>;
}

/// Returns `true` if `ip` belongs to a loopback, private, link-local, or otherwise non-public range.
pub fn is_blocked_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => is_blocked_ipv4(v4),
        IpAddr::V6(v6) => {
            if let Some(v4) = v6.to_ipv4_mapped() {
                return is_blocked_ipv4(v4);
            }
            let seg0 = v6.segments()[0];
            let is_ula = (seg0 & 0xfe00) == 0xfc00;
            let is_link_local = (seg0 & 0xffc0) == 0xfe80;
            let is_site_local = (seg0 & 0xffc0) == 0xfec0;
            v6.is_loopback()
                || v6.is_unspecified()
                || v6.is_multicast()
                || is_ula
                || is_link_local
                || is_site_local
        }
    }
}

fn is_blocked_ipv4(v4: Ipv4Addr) -> bool {
    let octets = v4.octets();
    let is_cgnat = octets[0] == 100 && (octets[1] & 0b1100_0000) == 64;
    v4.is_loopback()
        || v4.is_private()
        || v4.is_link_local()
        || v4.is_unspecified()
        || v4.is_multicast()
        || v4.is_broadcast()
        || v4.is_documentation()
        || is_cgnat
}

/// Validates an outbound HTTP(S) URL against scheme, embedded credentials, and SSRF targets.
pub fn validate_outbound_url(raw: &str, allow_http: bool) -> Result<Url> {
    let parsed =
        Url::parse(raw).map_err(|e| LinomeError::Validation(format!("invalid URL '{raw}': {e}")))?;

    match parsed.scheme() {
        "https" => {}
        "http" if allow_http => {}
        "http" => {
            return Err(LinomeError::Validation(format!(
                "insecure http:// URL blocked ({raw}); enable allow_insecure_http to permit it"
            )));
        }
        other => {
            return Err(LinomeError::Validation(format!(
                "unsupported URL scheme '{other}' in '{raw}'"
            )));
        }
    }

    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err(LinomeError::Validation(format!(
            "URL must not contain embedded credentials: {raw}"
        )));
    }

    match parsed.host() {
        Some(Host::Ipv4(v4)) => {
            if is_blocked_ip(IpAddr::V4(v4)) {
                return Err(LinomeError::Validation(format!(
                    "blocked non-public IP address '{v4}' in URL '{raw}'"
                )));
            }
        }
        Some(Host::Ipv6(v6)) => {
            if is_blocked_ip(IpAddr::V6(v6)) {
                return Err(LinomeError::Validation(format!(
                    "blocked non-public IP address '{v6}' in URL '{raw}'"
                )));
            }
        }
        Some(Host::Domain(domain)) => {
            let lower = domain.to_ascii_lowercase();
            if lower == "localhost" || lower.ends_with(".localhost") {
                return Err(LinomeError::Validation(format!(
                    "blocked localhost URL '{raw}'"
                )));
            }
            let port = parsed.port_or_known_default().unwrap_or(443);
            let addrs = (domain, port)
                .to_socket_addrs()
                .map_err(|e| LinomeError::Http(format!("DNS resolution failed for {domain}: {e}")))?;
            let mut saw_any = false;
            for addr in addrs {
                saw_any = true;
                if is_blocked_ip(addr.ip()) {
                    return Err(LinomeError::Validation(format!(
                        "blocked non-public IP '{}' resolved for '{domain}'",
                        addr.ip()
                    )));
                }
            }
            if !saw_any {
                return Err(LinomeError::Http(format!(
                    "no IP addresses resolved for '{domain}'"
                )));
            }
        }
        None => {
            return Err(LinomeError::Validation(format!(
                "URL is missing a host: {raw}"
            )));
        }
    }

    Ok(parsed)
}

#[derive(Debug, Default, Clone, Copy)]
pub struct UreqHttpClient {
    allow_insecure_http: bool,
}

impl UreqHttpClient {
    pub fn new(allow_insecure_http: bool) -> Self {
        Self {
            allow_insecure_http,
        }
    }
}

impl HttpClient for UreqHttpClient {
    fn get(&self, url: &str, headers: &[(&str, &str)]) -> Result<HttpResponse> {
        let agent = ureq::AgentBuilder::new()
            .timeout_connect(Duration::from_secs(15))
            .timeout_read(Duration::from_secs(30))
            .redirects(0)
            .user_agent("linome/0.1")
            .build();

        let mut current_url = url.to_string();
        for hop in 0..=MAX_REDIRECTS {
            let parsed = validate_outbound_url(&current_url, self.allow_insecure_http)?;

            let mut req = agent.get(parsed.as_str());
            for (k, v) in headers {
                req = req.set(k, v);
            }

            let resp = req
                .call()
                .map_err(|e| LinomeError::Http(format!("GET {parsed}: {e}")))?;

            let status = resp.status();
            if matches!(status, 301 | 302 | 303 | 307 | 308) {
                if hop == MAX_REDIRECTS {
                    return Err(LinomeError::Http(format!(
                        "too many redirects fetching {url}"
                    )));
                }
                let location = resp.header("location").ok_or_else(|| {
                    LinomeError::Http(format!("redirect {status} missing Location header from {parsed}"))
                })?;
                let next = parsed.join(location).map_err(|e| {
                    LinomeError::Http(format!("invalid redirect Location '{location}' from {parsed}: {e}"))
                })?;
                current_url = next.to_string();
                continue;
            }

            let content_type = resp.content_type().to_ascii_lowercase();
            let mut body = Vec::new();
            let mut reader = resp.into_reader().take(MAX_IMAGE_BYTES + 1);
            reader
                .read_to_end(&mut body)
                .map_err(|e| LinomeError::Http(format!("reading response from {parsed}: {e}")))?;

            if body.len() as u64 > MAX_IMAGE_BYTES {
                return Err(LinomeError::Http(format!(
                    "response from {parsed} exceeds max allowed size ({MAX_IMAGE_BYTES} bytes)"
                )));
            }

            return Ok(HttpResponse { content_type, body });
        }

        Err(LinomeError::Http(format!(
            "too many redirects fetching {url}"
        )))
    }
}

pub fn build_wallhaven_api_url(cfg: &WallpaperSyncConfig, page: u32) -> String {
    let mut params = vec![
        "purity=100".to_string(),
        "ratios=landscape".to_string(),
        format!("categories={}", cfg.wallhaven_category.api_value()),
        format!("sorting={}", cfg.wallhaven_sorting.api_value()),
    ];
    if cfg.wallhaven_sorting == WallhavenSorting::Toplist {
        params.push("topRange=1M".to_string());
    }
    if let Some(res) = cfg.wallhaven_min_resolution.api_value() {
        params.push(format!("atleast={res}"));
    }
    let q = cfg.wallhaven_query.trim();
    if !q.is_empty() {
        params.push(format!("q={}", percent_encode_query(q)));
    }
    params.push(format!("page={}", page.max(1)));
    format!("https://wallhaven.cc/api/v1/search?{}", params.join("&"))
}

fn percent_encode_query(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for byte in s.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char);
            }
            b' ' => out.push('+'),
            b => {
                out.push('%');
                out.push_str(&format!("{b:02X}"));
            }
        }
    }
    out
}

pub fn parse_wallhaven_api_response(body: &[u8]) -> Result<(Vec<String>, u32)> {
    let val: serde_json::Value = serde_json::from_slice(body)
        .map_err(|e| LinomeError::Http(format!("invalid Wallhaven API JSON: {e}")))?;

    let mut urls = Vec::new();
    if let Some(items) = val.get("data").and_then(|v| v.as_array()) {
        for item in items {
            if let Some(u) = item.get("path").and_then(|v| v.as_str()) {
                if u.starts_with("https://") {
                    urls.push(u.to_string());
                }
            }
        }
    }

    let last_page = val
        .get("meta")
        .and_then(|m| m.get("last_page"))
        .and_then(|v| v.as_u64())
        .map(|n| n.max(1) as u32)
        .unwrap_or(1);

    Ok((urls, last_page))
}

/// Detects image format from magic bytes and returns the file extension.
pub fn detect_image_extension(bytes: &[u8]) -> Option<&'static str> {
    if bytes.len() >= 3 && bytes[0] == 0xFF && bytes[1] == 0xD8 && bytes[2] == 0xFF {
        return Some("jpg");
    }
    if bytes.len() >= 8 && &bytes[0..8] == b"\x89PNG\r\n\x1a\n" {
        return Some("png");
    }
    if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return Some("webp");
    }
    None
}

/// Extracts `og:image` and `twitter:image` URLs from an HTML document.
pub fn extract_meta_image_urls(html: &str, base_url: &str, allow_http: bool) -> Vec<String> {
    let mut urls = Vec::new();
    let mut seen = HashSet::new();
    let lower = html.to_ascii_lowercase();
    let mut search_from = 0;

    while let Some(rel_start) = lower[search_from..].find("<meta") {
        let start = search_from + rel_start;
        let Some(rel_end) = lower[start..].find('>') else {
            break;
        };
        let tag = &html[start..=start + rel_end];
        let tag_lower = &lower[start..=start + rel_end];
        search_from = start + rel_end + 1;

        let is_og_or_twitter = tag_lower.contains("og:image") || tag_lower.contains("twitter:image");
        if !is_og_or_twitter {
            continue;
        }
        if tag_lower.contains("og:image:width")
            || tag_lower.contains("og:image:height")
            || tag_lower.contains("og:image:type")
            || tag_lower.contains("og:image:alt")
        {
            continue;
        }

        if let Some(content) = extract_html_attr(tag, "content") {
            let decoded = content.replace("&amp;", "&");
            if let Some(resolved) = resolve_url(base_url, decoded.trim(), allow_http) {
                if seen.insert(resolved.clone()) {
                    urls.push(resolved);
                }
            }
        }
    }

    urls
}

fn extract_html_attr<'a>(tag: &'a str, attr: &str) -> Option<&'a str> {
    let lower = tag.to_ascii_lowercase();
    let needle = format!("{attr}=");
    let idx = lower.find(&needle)?;
    let rest = tag[idx + needle.len()..].trim_start();
    let mut chars = rest.chars();
    let quote = chars.next()?;
    if quote == '"' || quote == '\'' {
        let inner = &rest[quote.len_utf8()..];
        let end = inner.find(quote)?;
        Some(&inner[..end])
    } else {
        let end = rest
            .find(|c: char| c.is_whitespace() || c == '>' || c == '/')
            .unwrap_or(rest.len());
        Some(&rest[..end])
    }
}

fn resolve_url(base: &str, candidate: &str, allow_http: bool) -> Option<String> {
    let trimmed = candidate.trim();
    if trimmed.is_empty() {
        return None;
    }
    let resolved = if let Ok(base_url) = Url::parse(base) {
        base_url.join(trimmed).ok()?
    } else {
        Url::parse(trimmed).ok()?
    };
    let scheme_ok =
        resolved.scheme() == "https" || (allow_http && resolved.scheme() == "http");
    if scheme_ok {
        Some(resolved.to_string())
    } else {
        None
    }
}

