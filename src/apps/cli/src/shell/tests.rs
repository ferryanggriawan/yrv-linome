use clap::Parser;

use crate::router::{Cli, Commands};
use crate::shell::controller::ShellAction;

#[test]
fn parse_shell_get_and_set() {
    let get = Cli::try_parse_from(["linome", "shell", "get"]).unwrap();
    assert!(matches!(
        get.command,
        Commands::Shell {
            action: ShellAction::Get
        }
    ));

    let set = Cli::try_parse_from([
        "linome",
        "shell",
        "set",
        "--layout",
        "taskbar",
        "--style-enable",
        "true",
        "--opacity",
        "0.75",
        "--corner-radius",
        "12",
        "--taskbar-position",
        "bottom",
        "--taskbar-size",
        "44",
    ])
    .unwrap();
    match set.command {
        Commands::Shell {
            action: ShellAction::Set(args),
        } => {
            assert_eq!(args.layout.as_deref(), Some("taskbar"));
            assert_eq!(args.style_enable, Some(true));
            assert_eq!(args.opacity, Some(0.75));
            assert_eq!(args.corner_radius, Some(12));
            assert_eq!(args.taskbar_position.as_deref(), Some("bottom"));
            assert_eq!(args.taskbar_size, Some(44));
        }
        _ => panic!("unexpected command"),
    }
}

#[test]
fn parse_shell_tray_group_flags() {
    let tray = Cli::try_parse_from([
        "linome",
        "shell",
        "set",
        "--tray-group",
        "true",
        "--tray-group-mode",
        "inline",
        "--tray-pinned",
        "slack,claude",
        "--tray-drawer-padding",
        "12",
        "--tray-icon-padding",
        "10",
        "--tray-drawer-columns",
        "4",
    ])
    .unwrap();
    match tray.command {
        Commands::Shell {
            action: ShellAction::Set(args),
        } => {
            assert_eq!(args.tray_group, Some(true));
            assert_eq!(args.tray_group_mode.as_deref(), Some("inline"));
            assert_eq!(args.tray_pinned.as_deref(), Some("slack,claude"));
            assert_eq!(args.tray_drawer_padding, Some(12));
            assert_eq!(args.tray_icon_padding, Some(10));
            assert_eq!(args.tray_drawer_columns, Some(4));
        }
        _ => panic!("unexpected command"),
    }
}
