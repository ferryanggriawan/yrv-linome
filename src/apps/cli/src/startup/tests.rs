use std::fs;

use clap::Parser;
use linome_core::{LinomeService, MemorySettingsStore};
use tempfile::TempDir;

use crate::router::{Cli, Commands};

use super::controller::{self, StartupAction};

fn test_service(tmp: &TempDir) -> LinomeService<MemorySettingsStore> {
    let apps_dir = tmp.path().join(".local/share/applications");
    fs::create_dir_all(&apps_dir).unwrap();
    fs::write(
        apps_dir.join("notes.desktop"),
        "[Desktop Entry]\nType=Application\nName=Notes App\nExec=notes\nComment=Take notes\n",
    )
    .unwrap();
    LinomeService::with_dirs(
        MemorySettingsStore::new(),
        tmp.path().join("presets"),
        tmp.path().join("backups"),
    )
    .with_sync_home_dir(tmp.path().to_path_buf())
}

#[test]
fn startup_cli_full_lifecycle() {
    let tmp = TempDir::new().unwrap();
    let service = test_service(&tmp);

    controller::run(StartupAction::List, &service, false).unwrap();
    controller::run(
        StartupAction::Available {
            search: Some("notes".to_string()),
        },
        &service,
        false,
    )
    .unwrap();

    controller::run(
        StartupAction::Add {
            id: "notes.desktop".to_string(),
        },
        &service,
        false,
    )
    .unwrap();
    assert_eq!(service.list_startup_apps().unwrap().len(), 1);

    controller::run(
        StartupAction::Disable {
            id: "notes.desktop".to_string(),
        },
        &service,
        false,
    )
    .unwrap();
    assert!(!service.list_startup_apps().unwrap()[0].enabled);

    controller::run(
        StartupAction::Enable {
            id: "notes".to_string(),
        },
        &service,
        true,
    )
    .unwrap();
    assert!(service.list_startup_apps().unwrap()[0].enabled);

    controller::run(
        StartupAction::AddCustom {
            name: "Ping Script".to_string(),
            exec: "/usr/bin/true".to_string(),
            comment: Some("Test script".to_string()),
        },
        &service,
        false,
    )
    .unwrap();
    assert_eq!(service.list_startup_apps().unwrap().len(), 2);

    controller::run(
        StartupAction::Remove {
            id: "notes".to_string(),
        },
        &service,
        false,
    )
    .unwrap();
    assert_eq!(service.list_startup_apps().unwrap().len(), 1);
}

#[test]
fn parse_startup_cli_commands() {
    let list = Cli::try_parse_from(["linome", "startup", "list"]).unwrap();
    assert!(matches!(
        list.command,
        Commands::Startup {
            action: StartupAction::List
        }
    ));

    let available =
        Cli::try_parse_from(["linome", "startup", "available", "--search", "firefox"]).unwrap();
    match available.command {
        Commands::Startup {
            action: StartupAction::Available { search },
        } => assert_eq!(search.as_deref(), Some("firefox")),
        _ => panic!("unexpected command"),
    }

    let add = Cli::try_parse_from(["linome", "startup", "add", "firefox.desktop"]).unwrap();
    match add.command {
        Commands::Startup {
            action: StartupAction::Add { id },
        } => assert_eq!(id, "firefox.desktop"),
        _ => panic!("unexpected command"),
    }

    let add_custom = Cli::try_parse_from([
        "linome",
        "startup",
        "add-custom",
        "--name",
        "My Script",
        "--exec",
        "/usr/bin/echo hi",
        "--comment",
        "Example",
    ])
    .unwrap();
    match add_custom.command {
        Commands::Startup {
            action:
                StartupAction::AddCustom {
                    name,
                    exec,
                    comment,
                },
        } => {
            assert_eq!(name, "My Script");
            assert_eq!(exec, "/usr/bin/echo hi");
            assert_eq!(comment.as_deref(), Some("Example"));
        }
        _ => panic!("unexpected command"),
    }

    let enable = Cli::try_parse_from(["linome", "startup", "enable", "my-script.desktop"]).unwrap();
    match enable.command {
        Commands::Startup {
            action: StartupAction::Enable { id },
        } => assert_eq!(id, "my-script.desktop"),
        _ => panic!("unexpected command"),
    }

    let disable =
        Cli::try_parse_from(["linome", "startup", "disable", "my-script.desktop"]).unwrap();
    match disable.command {
        Commands::Startup {
            action: StartupAction::Disable { id },
        } => assert_eq!(id, "my-script.desktop"),
        _ => panic!("unexpected command"),
    }

    let remove = Cli::try_parse_from(["linome", "startup", "remove", "my-script.desktop"]).unwrap();
    match remove.command {
        Commands::Startup {
            action: StartupAction::Remove { id },
        } => assert_eq!(id, "my-script.desktop"),
        _ => panic!("unexpected command"),
    }
}

#[test]
fn startup_errors_on_missing_id() {
    let tmp = TempDir::new().unwrap();
    let service = test_service(&tmp);

    let remove_err = controller::run(
        StartupAction::Remove {
            id: "missing.desktop".to_string(),
        },
        &service,
        false,
    );
    assert!(remove_err.is_err());

    let enable_err = controller::run(
        StartupAction::Enable {
            id: "missing.desktop".to_string(),
        },
        &service,
        false,
    );
    assert!(enable_err.is_err());
}
