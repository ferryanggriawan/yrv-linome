# AGENTS.md

## Repository Map

- `src/apps/` — Rust workspace (`linome-core`, `linome-cli`, `linome-gui`). **Read [src/apps/README.md](src/apps/README.md) first** before scanning or editing application code.
- `deploy/` — local install/uninstall/package-build scripts (`deploy/scripts/`) and desktop entry/icon (`deploy/desktop/`).
- `packaging/` — `nfpm` configs (`nfpm.yaml`, `nfpm-opensuse.yaml`) and Arch `PKGBUILD` (`packaging/arch/`).

## Key Commands

Run from the repository root:

```bash
# Pure-Rust tests (no GTK4/Libadwaita headers required)
cargo test --manifest-path src/apps/Cargo.toml -p linome-core -p linome-cli

# Full workspace checks (requires GTK4/Libadwaita dev headers)
cargo check --manifest-path src/apps/Cargo.toml --workspace
cargo fmt --manifest-path src/apps/Cargo.toml --all -- --check
cargo clippy --manifest-path src/apps/Cargo.toml --workspace --all-targets
```

## Documentation Maintenance

- Update `src/apps/README.md` whenever adding, removing, or renaming a crate, feature module, or primary entry point under `src/apps/`.
- Keep all markdown documentation concise, direct, and in English.
