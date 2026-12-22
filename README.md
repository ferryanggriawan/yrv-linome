# yrv-linome

GNOME desktop appearance customizer built as a Rust workspace under `src/apps/`.
It provides a shared core library (`linome-core`), a CLI (`linome`), and a GTK4/Libadwaita GUI (`linome-gui`).

## Features

- Wallpaper management for light and dark schemes, folder rotation, and automated sync (Wallhaven or custom URL)
- Appearance customization: color scheme, accent color, GTK, icon, cursor, and shell themes
- Window management (GNOME Tweaks parity): titlebar actions, titlebar buttons and placement, click actions, focus mode, auto-raise, and reset to defaults
- Font selection and text scaling
- Notification banner and lock-screen toggles
- Startup applications management (`~/.config/autostart`): add installed apps, add custom commands, enable/disable toggle, and remove
- GNOME Shell layout, panel/dock/taskbar configuration, and bundled `linome-tray-group@yrv` extension
- TOML presets for saving and applying full desktop setups
- Automatic desktop state backups with restore support

## Requirements & Compatibility

### Minimum Requirements (Pre-Built Packages)

- **Architecture:** `x86_64` (`amd64`)
- **GLIBC:** `>= 2.34` (built with `GLIBC_2.39` weak symbol; Ubuntu 24.04+ recommended)
- **GUI runtime:** GTK `>= 4.10`, Libadwaita `>= 1.4`
- **Desktop:** GNOME Shell `45–51` (for full features and the bundled `linome-tray-group@yrv` extension)

### Distribution Support

| Distribution | Minimum Version | Package / Method |
| --- | --- | --- |
| Ubuntu | 24.04 LTS+ | `.deb` |
| Debian | 13 (Trixie)+ / Testing / Sid | `.deb` |
| Fedora | 39+ (41+ for accent color) | `.rpm` |
| RHEL / Rocky / AlmaLinux | 10+ | `.rpm` |
| openSUSE | Tumbleweed, Slowroll, Leap 16+ | `.opensuse.<arch>.rpm` |
| Arch Linux & derivatives | Rolling (GNOME) | `.pkg.tar.zst` / `PKGBUILD` |
| Other distros (NixOS, Gentoo, Void, etc.) | GNOME with GTK `>= 4.10`, Libadwaita `>= 1.4` | Build from source |

### Notes

- Native GNOME `accent-color` requires GNOME `47+` (not available on Ubuntu 24.04 / GNOME 46).
- Pre-built packages target `x86_64` with `glibc`; ARM64 (`aarch64`) and `musl`-based distros (e.g., Alpine) must build from source.
- openSUSE uses a dedicated `linome-*.opensuse.<arch>.rpm` package with openSUSE dependency names (`glib2-tools`, `libgtk-4-1`, `libadwaita-1-0`); if `zypper` still fails on older or custom setups, build from source via `./deploy/scripts/install.sh`.
- Older distros lacking GTK `4.10+` / Libadwaita `1.4+` (e.g., Ubuntu 18.04/22.04, Debian 12, RHEL 9, openSUSE Leap 15.x) cannot install or build the GUI; only the CLI can be attempted from source via `./deploy/scripts/install.sh --cli-only` with limited GNOME feature support.

## Installation

Pre-built packages (`.deb`, `.rpm`, and `.pkg.tar.zst`) are available on [GitHub Releases](https://github.com/ferryanggriawan/yrv-linome/releases). Each package bundles both `linome` (CLI) and `linome-gui` (GTK4/Libadwaita GUI), along with the desktop entry, icon, and license files.

### Debian / Ubuntu

```bash
sudo apt install ./linome_*.deb
```

### Fedora / RHEL

```bash
sudo dnf install ./linome-*.rpm
```

### openSUSE

```bash
sudo zypper install ./linome-*.opensuse.*.rpm
```

### Arch Linux

Install the pre-built package:

```bash
sudo pacman -U ./linome-*.pkg.tar.zst
```

Or build and install from the `PKGBUILD`:

```bash
cd packaging/arch && makepkg -si
```

### From Source (Local Install)

```bash
./deploy/scripts/install.sh
```

`deploy/scripts/install.sh` detects missing system build dependencies (`apt-get`, `dnf`, `pacman`, `zypper`) and Rust (`rustup`), prompting before installation. Available flags: `--yes` (auto-confirm prompts), `--no-deps` (skip dependency checks/installation), `--cli-only` (build only `linome` CLI), and `--help`.

Binaries install to `~/.local/bin/`, the desktop entry to `~/.local/share/applications/`, and the icon to `~/.local/share/icons/hicolor/scalable/apps/`.

### Post-Install Setup

> **Note:** Packages and `deploy/scripts/install.sh` only install binaries and desktop assets (they do not download GNOME extensions). Configure supported GNOME Shell extensions (`appindicatorsupport@rgcjonas.gmail.com`, `user-theme@gnome-shell-extensions.gcampax.github.com`, `dash-to-dock@micxgx.gmail.com`, and `dash-to-panel@jderose9.github.com`) at runtime via `linome setup` or the `Shell` page in `linome-gui`. Log out and back in for newly installed extensions to take effect on Wayland.

## Uninstallation

### Debian / Ubuntu

```bash
sudo apt remove linome
```

### Fedora / RHEL

```bash
sudo dnf remove linome
```

### openSUSE

```bash
sudo zypper remove linome
```

### Arch Linux

```bash
sudo pacman -Rns linome
```

### From Source (Local Install)

```bash
./deploy/scripts/uninstall.sh
```

`deploy/scripts/uninstall.sh` removes binaries, desktop assets, systemd user units, the bundled extension, and the managed `Linome-Shell` theme while preserving user config and data. Available flags: `--purge` (remove config/data), `--revert-extensions` (disable `appindicatorsupport@rgcjonas.gmail.com` and re-enable `ubuntu-appindicators@ubuntu.com` if present), `--yes`, and `--help`.

### Cleaning Up Runtime Files and User Data

System package managers do not remove per-user runtime files or config/data. Run these commands after uninstalling via `apt`, `dnf`, `zypper`, or `pacman` to clean them up manually:

```bash
# Stop and remove systemd user units
systemctl --user disable --now \
  linome-wallpaper-sync.timer linome-wallpaper-sync.service \
  linome-wallpaper-rotate.timer linome-wallpaper-rotate.service 2>/dev/null || true
rm -f ~/.config/systemd/user/linome-wallpaper-{sync,rotate}.{timer,service}
systemctl --user daemon-reload

# Remove bundled extension and managed shell theme
gnome-extensions disable linome-tray-group@yrv 2>/dev/null || true
rm -rf ~/.local/share/gnome-shell/extensions/linome-tray-group@yrv ~/.local/share/themes/Linome-Shell

# Optional: remove user config, presets, backups, and synced wallpapers
rm -rf ~/.config/linome ~/.local/share/linome
```

## CLI Examples

```bash
linome status --json
linome wallpaper set --light ~/Pictures/day.jpg --dark ~/Pictures/night.jpg --mode zoom
linome appearance set --color-scheme prefer-dark --accent teal
linome windows get
linome windows set --placement left --minimize-button true --center-new-windows true
linome windows reset
linome fonts set --scale 1.0
linome notifications set --banners true --lock-screen false
linome startup list
linome startup available --search firefox
linome startup add firefox.desktop
linome startup add-custom --name "My Script" --exec "/usr/bin/echo hi" --comment "Example"
linome startup disable my-script.desktop
linome startup remove my-script.desktop
linome list themes
linome preset save my-setup
linome preset apply my-setup
linome backup list
linome backup restore <backup-id>
linome setup --check
linome setup
linome setup --revert
```

## Development

For workspace architecture, feature-to-module mapping, and contributor conventions, see [src/apps/README.md](src/apps/README.md).

### Prerequisites

Install build dependencies for your distribution:

- **Debian / Ubuntu:**
  ```bash
  sudo apt-get update && sudo apt-get install -y curl build-essential pkg-config libgtk-4-dev libadwaita-1-dev
  ```
- **Fedora / RHEL:**
  ```bash
  sudo dnf install -y curl gcc pkgconf-pkg-config gtk4-devel libadwaita-devel
  ```
- **openSUSE:**
  ```bash
  sudo zypper install curl gcc pkg-config gtk4-devel libadwaita-devel
  ```
- **Arch Linux:**
  ```bash
  sudo pacman -S --needed curl base-devel pkgconf gtk4 libadwaita
  ```

Install Rust via `rustup`:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

`linome-core` and `linome-cli` are pure Rust and do not require GTK4/Libadwaita development headers.

### Build and Test

All Cargo commands use the virtual workspace at `src/apps/Cargo.toml`:

```bash
# Test pure-Rust crates
cargo test --manifest-path src/apps/Cargo.toml -p linome-core -p linome-cli

# Build entire workspace (requires GTK4/Libadwaita headers)
cargo build --manifest-path src/apps/Cargo.toml --workspace

# Run CLI from source
cargo run --manifest-path src/apps/Cargo.toml -p linome-cli -- status --json

# Run GUI from source
cargo run --manifest-path src/apps/Cargo.toml -p linome-gui
```

### Packaging

The `linome` package (defined under `packaging/nfpm.yaml`, with openSUSE RPM dependencies under `packaging/nfpm-opensuse.yaml`) bundles both the CLI (`/usr/bin/linome`) and GTK4/Libadwaita GUI (`/usr/bin/linome-gui`), along with the desktop entry, icon, and license files.

Build `.deb`, `.rpm` (both Fedora/RHEL and openSUSE `.opensuse.<arch>.rpm`), and `.pkg.tar.zst` packages locally with [nfpm](https://nfpm.goreleaser.com/):

```bash
./deploy/scripts/build-packages.sh
```

Available flags: `--formats <csv>` (default `deb,rpm,archlinux`), `--skip-build`, `--release <num>`, `--output <dir>` (default `dist`), and `--help`. `ARCH`, `MAINTAINER`, and `RELEASE` can also be overridden via environment variables. Old `linome*` packages in the output directory are cleaned automatically before each build.

For Arch Linux (AUR), the `PKGBUILD` is provided at `packaging/arch/PKGBUILD`.

## Contributing

Contributions are welcome. See [CONTRIBUTING.md](CONTRIBUTING.md) for development setup and submission guidelines, [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) for community expectations, and [SECURITY.md](SECURITY.md) for vulnerability reporting.

## License

Dual-licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT License ([LICENSE-MIT](LICENSE-MIT))

at your option.

The bundled GNOME Shell extension under `src/apps/core/assets/extensions/linome-tray-group@yrv` is dual-licensed under `MIT OR GPL-2.0-or-later`.
