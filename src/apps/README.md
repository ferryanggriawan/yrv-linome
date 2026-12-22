# `src/apps` Workspace Guide

Virtual Cargo workspace (`src/apps/Cargo.toml`, Rust edition 2021) for `yrv-linome`.

## Workspace Overview

| Crate | Package | Binary | Purpose |
| --- | --- | --- | --- |
| `core/` | `linome-core` | — (library) | Shared domain logic, `SettingsStore` abstraction, GSettings backend, presets, backups, systemd timers, and embedded GNOME Shell extension assets. Pure Rust. |
| `cli/` | `linome-cli` | `linome` | `clap`-based CLI delegating all operations to `LinomeService`. Pure Rust. |
| `gui/` | `linome-gui` | `linome-gui` | GTK4 (`>= 4.10`) + Libadwaita (`>= 1.4`) + Relm4 (`0.9`) desktop app delegating to `LinomeService`. |

`linome-core` and `linome-cli` do not require GTK4/Libadwaita development headers.

## Directory Structure

```text
src/apps/
├── Cargo.toml                  # Virtual workspace manifest
├── Cargo.lock
├── core/
│   ├── Cargo.toml
│   ├── assets/extensions/
│   │   └── linome-tray-group@yrv/
│   │       ├── extension.js
│   │       ├── metadata.json
│   │       └── stylesheet.css
│   └── src/
│       ├── lib.rs              # Module declarations, re-exports, test_support::seed_store()
│       ├── service.rs          # LinomeService<S: SettingsStore> facade
│       ├── error.rs            # LinomeError (thiserror) and Result<T>
│       ├── paths.rs            # XDG dirs (com.yrv.linome) and resolve_system_binary()
│       ├── snapshot.rs         # DesktopSnapshot, validate_id(), list_toml_stems()
│       ├── backend/            # SettingsStore trait, GSettingsCliStore, MemorySettingsStore
│       └── <feature>/          # mod.rs, service.rs, tests.rs (+ domain helper files)
├── cli/
│   ├── Cargo.toml
│   └── src/
│       ├── main.rs             # Parses router::Cli, builds LinomeService::system()
│       ├── router.rs           # Cli, Commands enum, execute() dispatch
│       ├── output.rs           # Shared output formatting helpers
│       └── <feature>/          # mod.rs, controller.rs, tests.rs
└── gui/
    ├── Cargo.toml
    └── src/
        ├── main.rs             # RelmApp::new("com.yrv.linome").run::<App>(())
        ├── app.rs              # Page enum, App shell, sidebar NavigationSplitView, toast overlay
        └── <feature>/          # mod.rs, view.rs, tests.rs
```

Per-feature modules follow a symmetric layout: `service.rs` in `core`, `controller.rs` in `cli`, and `view.rs` in `gui`, each paired with `mod.rs` and `tests.rs`.

## Architecture & Data Flow

```mermaid
flowchart LR
    CLI["cli (router::execute)"] --> SVC["core (LinomeService&lt;S&gt;)"]
    GUI["gui (app::App -> *View)"] --> SVC
    SVC --> STORE["SettingsStore"]
    STORE --> GS["GSettingsCliStore (/usr/bin/gsettings)"]
    STORE --> MEM["MemorySettingsStore (tests)"]
    SVC --> SNAP["DesktopSnapshot (TOML)"]
    SNAP --> PM["PresetManager"]
    SNAP --> BM["BackupManager"]
```

- **CLI**: `cli/src/main.rs` parses `router::Cli` (global `--json` flag + `Commands` enum), creates `LinomeService::system()`, and calls `router::execute(cli, &service)` which dispatches to `<feature>::controller::run`.
- **GUI**: `gui/src/main.rs` launches `RelmApp::new("com.yrv.linome")` with `app::App`. The `Page` enum drives the `adw::NavigationSplitView` sidebar and `gtk4::Stack` containing 9 Relm4 `Controller<*View>` components (`ShellView`, `AppearanceView`, `WindowsView`, `WallpaperView`, `FontsView`, `NotificationsView`, `StartupView`, `PresetView`, `BackupView`). Child views emit toast messages forwarded to `AppMsg::ShowToast` and handle `AppMsg::ReloadAll`.
- **Core**: `LinomeService<S: SettingsStore>` (`core/src/service.rs`) is the single facade for all domain operations. Production uses `GSettingsCliStore` (`/usr/bin/gsettings`); tests inject `MemorySettingsStore` (`core/src/backend/store.rs`), commonly seeded with `core::test_support::seed_store()`.
- **Snapshots, Presets & Backups**: `DesktopSnapshot` (`core/src/snapshot.rs`) aggregates `wallpaper`, `appearance`, `fonts`, `notifications`, and optional `shell` / `windows` as TOML for `PresetManager` and `BackupManager`. `LinomeService::apply_preset` automatically saves a `pre-<name>` backup before applying a preset.

## Feature-to-Module Matrix

| Feature | `core` | `cli` | `gui` | Key Symbols & Extra Files |
| --- | --- | --- | --- | --- |
| `appearance` | `core/src/appearance/` | `cli/src/appearance/` | `gui/src/appearance/` | `AppearanceConfig`, `ColorScheme`, `AccentColor`; extra: `discovery.rs`, `theme_files.rs` (theme discovery & GTK/icon/cursor file sync) |
| `backup` | `core/src/backup/` | `cli/src/backup/` | `gui/src/backup/` | `BackupManager`, `DEFAULT_MAX_BACKUPS` |
| `fonts` | `core/src/fonts/` | `cli/src/fonts/` | `gui/src/fonts/` | `FontsConfig` |
| `list` | uses `core/src/appearance/discovery.rs` | `cli/src/list/` | — (CLI-only) | `ListKind` (lists installed GTK, icon, cursor, and shell themes) |
| `notifications` | `core/src/notifications/` | `cli/src/notifications/` | `gui/src/notifications/` | `NotificationsConfig` |
| `preset` | `core/src/preset/` | `cli/src/preset/` | `gui/src/preset/` | `PresetManager`, `DesktopSnapshot` |
| `setup` | `core/src/setup/` | `cli/src/setup/` | via `gui/src/shell/` | `SetupStatus`, `SetupReport`, `RevertReport` (GNOME extension setup/check/revert) |
| `shell` | `core/src/shell/` | `cli/src/shell/` | `gui/src/shell/` | `ShellConfig`, `ShellLayout`, `TrayGroupConfig`, `EXT_LINOME_TRAY_GROUP`; extra: `style_css.rs`, `tray_group.rs`, `types.rs` |
| `startup` | `core/src/startup/` | `cli/src/startup/` | `gui/src/startup/` | `StartupApp`, `DesktopAppInfo`, `CustomStartupRequest` (`~/.config/autostart`); extra: `types.rs` |
| `status` | uses `LinomeService::snapshot` | `cli/src/status/` | — (CLI-only) | Prints current `DesktopSnapshot` (human-readable or `--json`) |
| `wallpaper` | `core/src/wallpaper/` | `cli/src/wallpaper/` | `gui/src/wallpaper/` | `WallpaperConfig`, `PictureOption`, `WallpaperRotateConfig`, `WallpaperSyncConfig`, systemd user timers; extra: `rotate.rs`, `sync.rs`, `wallhaven.rs` |
| `windows` | `core/src/windows/` | `cli/src/windows/` | `gui/src/windows/` | `WindowsConfig`, `TitlebarAction`, `ButtonPlacement`, `FocusMode`; extra: `types.rs` |

## Conventions

- **Errors**: `core/src/error.rs` defines `LinomeError` (`thiserror`) and `pub type Result<T>`. `cli` wraps errors with `anyhow::Result` at the binary boundary.
- **Paths & binaries**: `core/src/paths.rs` resolves XDG directories via `ProjectDirs::from("com", "yrv", "linome")` (`~/.config/linome`, `~/.local/share/linome`). System binaries are resolved via `paths::resolve_system_binary()`, which prefers `/usr/bin/<name>` before falling back to `PATH`.
- **ID validation**: `snapshot::validate_id()` restricts preset and backup names to `[A-Za-z0-9_-]` to prevent path traversal.
- **Bundled assets**: `core/assets/extensions/linome-tray-group@yrv/` (`metadata.json`, `extension.js`, `stylesheet.css`, dual-licensed `MIT OR GPL-2.0-or-later`) is embedded at compile time via `include_str!` in `core/src/shell/tray_group.rs`.
- **Testing**: `core` and `cli` tests run headless using `MemorySettingsStore` and `tempfile`. Use `LinomeService::with_dirs` and `with_sync_home_dir` to isolate filesystem side effects.

## Checklist: Adding a New Feature

1. **`core`**:
   - Create `core/src/<feature>/{mod.rs,service.rs,tests.rs}`.
   - Declare `pub mod <feature>;` and re-export key types in `core/src/lib.rs`.
   - Add facade methods on `LinomeService` in `core/src/service.rs`.
   - If snapshotted, add an optional `#[serde(default, skip_serializing_if = "Option::is_none")]` field to `DesktopSnapshot` in `core/src/snapshot.rs` and update `snapshot()` / `apply_snapshot()`.
2. **`cli`**:
   - Create `cli/src/<feature>/{mod.rs,controller.rs,tests.rs}`.
   - Declare `mod <feature>;` in `cli/src/main.rs`.
   - Add the `Commands` variant and dispatch arm in `cli/src/router.rs`.
3. **`gui`**:
   - Create `gui/src/<feature>/{mod.rs,view.rs,tests.rs}`.
   - Declare `mod <feature>;` in `gui/src/main.rs`.
   - Wire `Page`, `App`, `init()`, `view!`, and `AppMsg::ReloadAll` in `gui/src/app.rs`.
4. **Docs**:
   - Update this file (`src/apps/README.md`) and update root `README.md` if user-facing CLI or features change.

## Build, Test & Lint Commands

Run from the repository root:

```bash
# Test pure-Rust crates (no GTK4/Libadwaita headers required)
cargo test --manifest-path src/apps/Cargo.toml -p linome-core -p linome-cli

# Check full workspace (requires GTK4/Libadwaita dev headers)
cargo check --manifest-path src/apps/Cargo.toml --workspace

# Build full workspace
cargo build --manifest-path src/apps/Cargo.toml --workspace

# Format and lint
cargo fmt --manifest-path src/apps/Cargo.toml --all -- --check
cargo clippy --manifest-path src/apps/Cargo.toml --workspace --all-targets
```
