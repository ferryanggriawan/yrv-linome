# Contributing to yrv-linome

Thank you for your interest in contributing.

## Repository Layout

The Rust workspace lives under `src/apps/`:

- `src/apps/core` (`linome-core`): shared library, GSettings/dconf backend, presets, backups, wallpaper sync/rotation, and bundled GNOME Shell extension assets
- `src/apps/cli` (`linome-cli`): command-line interface (`linome`)
- `src/apps/gui` (`linome-gui`): GTK4/Libadwaita GUI (`linome-gui`, built with Relm4)
- `deploy/`: install/uninstall scripts, desktop entry, and icon

See [src/apps/README.md](src/apps/README.md) for the full directory structure, feature-to-module matrix, and checklist for adding new features.

## Prerequisites

On Ubuntu 26.04:

```bash
sudo apt update && sudo apt install -y build-essential pkg-config libgtk-4-dev libadwaita-1-dev
```

Install Rust via [rustup](https://rustup.rs/). `linome-core` and `linome-cli` do not require GTK4/Libadwaita headers.

## Development Workflow

Run checks from the repository root:

```bash
# Run tests for pure-Rust crates
cargo test --manifest-path src/apps/Cargo.toml -p linome-core -p linome-cli

# Check the full workspace (requires GTK4/Libadwaita dev headers)
cargo check --manifest-path src/apps/Cargo.toml --workspace

# Format and lint
cargo fmt --manifest-path src/apps/Cargo.toml --all -- --check
cargo clippy --manifest-path src/apps/Cargo.toml --workspace --all-targets
```

## Commits and Pull Requests

- Write commit messages in English using the imperative mood starting with a lowercase letter (for example: `add preset export command`, `fix tray drawer padding`).
- Keep PRs focused, concise, and backed by tests where applicable.
- Update documentation if CLI flags, config formats, or user-visible behavior change.

## Licensing

Unless explicitly stated otherwise, any contribution intentionally submitted for inclusion in this repository is dual-licensed under `MIT OR Apache-2.0`, without any additional terms or conditions. Changes to the bundled GNOME Shell extension under `src/apps/core/assets/extensions/linome-tray-group@yrv` are dual-licensed under `MIT OR GPL-2.0-or-later`.
