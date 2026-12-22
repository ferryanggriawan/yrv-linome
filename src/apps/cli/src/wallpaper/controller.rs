use std::path::PathBuf;

use anyhow::Result;
use clap::Subcommand;
use linome_core::{
    LinomeService, PictureOption, RotationOrder, SettingsStore, WallhavenCategory,
    WallhavenMinResolution, WallhavenSorting, WallpaperSyncSource,
};

use crate::output::print_json;

#[derive(Debug, Subcommand)]
pub enum WallpaperAction {
    Get,
    Set {
        /// Set both light and dark wallpaper to the same image path or URI
        #[arg(long)]
        image: Option<String>,
        #[arg(long)]
        light: Option<String>,
        #[arg(long)]
        dark: Option<String>,
        #[arg(long)]
        mode: Option<String>,
    },
    /// Download new wallpapers from the configured source URL and prune expired files
    Sync,
    /// Show or update automated wallpaper sync configuration
    SyncConfig {
        #[arg(long)]
        enable: Option<bool>,
        /// Active wallpaper sync source: wallhaven or custom
        #[arg(long)]
        source: Option<String>,
        /// Wallhaven search query (optional)
        #[arg(long)]
        query: Option<String>,
        /// Wallhaven sorting: toplist, latest, random, or favorites
        #[arg(long)]
        sorting: Option<String>,
        /// Wallhaven category: general, anime, people, or all
        #[arg(long)]
        category: Option<String>,
        /// Wallhaven minimum resolution: any, 1080p, 1440p, or 4k
        #[arg(long)]
        min_resolution: Option<String>,
        /// Custom URL for direct image or HTML og:image extraction
        #[arg(long)]
        url: Option<String>,
        /// Allow unencrypted http:// custom URLs (not recommended)
        #[arg(long)]
        allow_insecure_http: Option<bool>,
        #[arg(long)]
        dir: Option<String>,
        #[arg(long)]
        per_day: Option<u32>,
        #[arg(long)]
        retention_days: Option<u32>,
    },
    /// Apply the next wallpaper from the configured rotation folder
    Rotate,
    /// Show or update automated wallpaper rotation configuration
    RotateConfig {
        #[arg(long)]
        enable: Option<bool>,
        #[arg(long)]
        folder: Option<String>,
        #[arg(long)]
        interval: Option<u32>,
        /// Rotation order: random or sequential
        #[arg(long)]
        order: Option<String>,
    },
}

pub fn run<S: SettingsStore>(
    action: WallpaperAction,
    service: &LinomeService<S>,
    json: bool,
) -> Result<()> {
    match action {
        WallpaperAction::Get => {
            let wp = service.get_wallpaper()?;
            if json {
                return print_json(&wp);
            }
            println!("light: {}", wp.picture_uri);
            println!("dark:  {}", wp.picture_uri_dark);
            println!("mode:  {}", wp.picture_options);
            Ok(())
        }
        WallpaperAction::Set {
            image,
            light,
            dark,
            mode,
        } => {
            let mut wp = service.get_wallpaper()?;
            if let Some(img) = image {
                wp.picture_uri = img.clone();
                wp.picture_uri_dark = img;
            }
            if let Some(l) = light {
                wp.picture_uri = l;
            }
            if let Some(d) = dark {
                wp.picture_uri_dark = d;
            }
            if let Some(m) = mode {
                wp.picture_options = m.parse::<PictureOption>()?;
            }
            service.set_wallpaper(&wp)?;
            if json {
                return print_json(&wp);
            }
            println!("Updated wallpaper settings.");
            Ok(())
        }
        WallpaperAction::Sync => {
            let report = service.run_wallpaper_sync()?;
            if json {
                return print_json(&report);
            }
            println!(
                "Downloaded {} wallpaper(s), deleted {} expired file(s).",
                report.downloaded.len(),
                report.deleted.len()
            );
            Ok(())
        }
        WallpaperAction::SyncConfig {
            enable,
            source,
            query,
            sorting,
            category,
            min_resolution,
            url,
            allow_insecure_http,
            dir,
            per_day,
            retention_days,
        } => {
            let mut cfg = service.get_wallpaper_sync_config()?;
            let mut modified = false;
            if let Some(v) = enable {
                cfg.enabled = v;
                modified = true;
            }
            if let Some(v) = source {
                cfg.source = v.parse::<WallpaperSyncSource>()?;
                modified = true;
            }
            if let Some(v) = query {
                cfg.wallhaven_query = v;
                modified = true;
            }
            if let Some(v) = sorting {
                cfg.wallhaven_sorting = v.parse::<WallhavenSorting>()?;
                modified = true;
            }
            if let Some(v) = category {
                cfg.wallhaven_category = v.parse::<WallhavenCategory>()?;
                modified = true;
            }
            if let Some(v) = min_resolution {
                cfg.wallhaven_min_resolution = v.parse::<WallhavenMinResolution>()?;
                modified = true;
            }
            if let Some(v) = url {
                cfg.custom_url = v;
                modified = true;
            }
            if let Some(v) = allow_insecure_http {
                cfg.allow_insecure_http = v;
                modified = true;
            }
            if let Some(v) = dir {
                cfg.download_dir = PathBuf::from(v);
                modified = true;
            }
            if let Some(v) = per_day {
                cfg.images_per_day = v;
                modified = true;
            }
            if let Some(v) = retention_days {
                cfg.retention_days = v;
                modified = true;
            }
            if modified {
                service.save_wallpaper_sync_config(&cfg)?;
            }
            if json {
                return print_json(&cfg);
            }
            println!("enabled:        {}", cfg.enabled);
            println!("source:         {}", cfg.source);
            println!("query:          {}", cfg.wallhaven_query);
            println!("sorting:        {}", cfg.wallhaven_sorting);
            println!("category:       {}", cfg.wallhaven_category);
            println!("min-resolution: {}", cfg.wallhaven_min_resolution);
            println!("custom-url:     {}", cfg.custom_url);
            println!("allow-http:     {}", cfg.allow_insecure_http);
            println!("dir:            {}", cfg.download_dir.display());
            println!("per-day:        {}", cfg.images_per_day);
            println!("retention-days: {}", cfg.retention_days);
            Ok(())
        }
        WallpaperAction::Rotate => {
            let chosen = service.rotate_wallpaper()?;
            if json {
                return print_json(&serde_json::json!({
                    "applied": chosen.to_string_lossy(),
                }));
            }
            println!("Applied rotated wallpaper: {}", chosen.display());
            Ok(())
        }
        WallpaperAction::RotateConfig {
            enable,
            folder,
            interval,
            order,
        } => {
            let mut cfg = service.get_wallpaper_rotate_config()?;
            let mut modified = false;
            if let Some(v) = enable {
                cfg.enabled = v;
                modified = true;
            }
            if let Some(v) = folder {
                cfg.folder = PathBuf::from(v);
                modified = true;
            }
            if let Some(v) = interval {
                cfg.interval_minutes = v;
                modified = true;
            }
            if let Some(v) = order {
                cfg.order = v.parse::<RotationOrder>()?;
                modified = true;
            }
            if modified {
                service.save_wallpaper_rotate_config(&cfg)?;
            }
            if json {
                return print_json(&cfg);
            }
            println!("enabled:  {}", cfg.enabled);
            println!("folder:   {}", cfg.folder.display());
            println!("interval: {}m", cfg.interval_minutes);
            println!("order:    {}", cfg.order);
            Ok(())
        }
    }
}
