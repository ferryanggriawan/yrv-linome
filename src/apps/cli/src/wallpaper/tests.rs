use clap::Parser;

use crate::router::{Cli, Commands};
use crate::wallpaper::controller::WallpaperAction;

#[test]
fn parse_wallpaper_set() {
    let cli = Cli::try_parse_from([
        "linome",
        "wallpaper",
        "set",
        "--light",
        "/tmp/a.jpg",
        "--mode",
        "zoom",
    ])
    .unwrap();
    match cli.command {
        Commands::Wallpaper {
            action:
                WallpaperAction::Set {
                    image,
                    light,
                    dark,
                    mode,
                },
        } => {
            assert_eq!(image, None);
            assert_eq!(light.as_deref(), Some("/tmp/a.jpg"));
            assert_eq!(dark, None);
            assert_eq!(mode.as_deref(), Some("zoom"));
        }
        _ => panic!("unexpected command"),
    }
}

#[test]
fn parse_wallpaper_sync_config_wallhaven_and_custom() {
    let wallhaven = Cli::try_parse_from([
        "linome",
        "wallpaper",
        "sync-config",
        "--source",
        "wallhaven",
        "--query",
        "nature",
        "--sorting",
        "toplist",
        "--category",
        "general",
        "--min-resolution",
        "1080p",
    ])
    .unwrap();
    match wallhaven.command {
        Commands::Wallpaper {
            action:
                WallpaperAction::SyncConfig {
                    source,
                    query,
                    sorting,
                    category,
                    min_resolution,
                    ..
                },
        } => {
            assert_eq!(source.as_deref(), Some("wallhaven"));
            assert_eq!(query.as_deref(), Some("nature"));
            assert_eq!(sorting.as_deref(), Some("toplist"));
            assert_eq!(category.as_deref(), Some("general"));
            assert_eq!(min_resolution.as_deref(), Some("1080p"));
        }
        _ => panic!("unexpected command"),
    }

    let custom = Cli::try_parse_from([
        "linome",
        "wallpaper",
        "sync-config",
        "--source",
        "custom",
        "--url",
        "https://example.com/wall.jpg",
        "--allow-insecure-http",
        "true",
    ])
    .unwrap();
    match custom.command {
        Commands::Wallpaper {
            action:
                WallpaperAction::SyncConfig {
                    source,
                    url,
                    allow_insecure_http,
                    ..
                },
        } => {
            assert_eq!(source.as_deref(), Some("custom"));
            assert_eq!(url.as_deref(), Some("https://example.com/wall.jpg"));
            assert_eq!(allow_insecure_http, Some(true));
        }
        _ => panic!("unexpected command"),
    }
}

#[test]
fn parse_wallpaper_rotate_and_config() {
    let rotate = Cli::try_parse_from(["linome", "wallpaper", "rotate"]).unwrap();
    assert!(matches!(
        rotate.command,
        Commands::Wallpaper {
            action: WallpaperAction::Rotate
        }
    ));

    let cfg = Cli::try_parse_from([
        "linome",
        "wallpaper",
        "rotate-config",
        "--enable",
        "true",
        "--interval",
        "15",
        "--order",
        "sequential",
    ])
    .unwrap();
    match cfg.command {
        Commands::Wallpaper {
            action:
                WallpaperAction::RotateConfig {
                    enable,
                    interval,
                    order,
                    ..
                },
        } => {
            assert_eq!(enable, Some(true));
            assert_eq!(interval, Some(15));
            assert_eq!(order.as_deref(), Some("sequential"));
        }
        _ => panic!("unexpected command"),
    }
}
