#!/usr/bin/env bash
set -euo pipefail

AUTO_YES=false
SKIP_DEPS=false
CLI_ONLY=false

usage() {
  cat <<'EOF'
Usage: install.sh [OPTIONS]

Options:
  -y, --yes       Automatically confirm installing missing system packages and Rust (rustup).
      --no-deps   Skip automatic system package and Rust (rustup) checks/installation.
      --cli-only  Build and install linome CLI only (skip GTK4/Libadwaita deps and linome-gui).
  -h, --help      Show this help message and exit.
EOF
}

while [ "$#" -gt 0 ]; do
  case "$1" in
    -y|--yes)
      AUTO_YES=true
      ;;
    --no-deps)
      SKIP_DEPS=true
      ;;
    --cli-only)
      CLI_ONLY=true
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      echo "Error: unknown option: $1" >&2
      usage >&2
      exit 1
      ;;
  esac
  shift
done

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
BIN_DIR="${HOME}/.local/bin"
APP_DIR="${HOME}/.local/share/applications"
ICON_DIR="${HOME}/.local/share/icons/hicolor/scalable/apps"

confirm_action() {
  local prompt="$1"
  if [ "${AUTO_YES}" = true ]; then
    return 0
  fi
  if [ ! -t 0 ]; then
    echo "Error: cannot prompt for confirmation in non-interactive mode. Re-run with --yes (or --no-deps)." >&2
    return 1
  fi
  local reply=""
  read -r -p "${prompt} [y/N] " reply
  case "${reply}" in
    y|Y|yes|YES) return 0 ;;
    *) return 1 ;;
  esac
}

run_privileged() {
  if [ "${EUID:-$(id -u)}" -eq 0 ]; then
    "$@"
  elif command -v sudo >/dev/null 2>&1; then
    sudo "$@"
  else
    echo "Error: sudo is not available and root privileges are required to run: $*" >&2
    return 1
  fi
}

ensure_system_deps() {
  if [ "${SKIP_DEPS}" = true ]; then
    return 0
  fi

  local need_install=false
  if ! command -v curl >/dev/null 2>&1; then
    need_install=true
  fi
  if ! command -v cc >/dev/null 2>&1 && ! command -v gcc >/dev/null 2>&1; then
    need_install=true
  fi
  if ! command -v pkg-config >/dev/null 2>&1; then
    need_install=true
  fi
  if [ "${CLI_ONLY}" = false ] && ! pkg-config --exists gtk4 libadwaita-1 2>/dev/null; then
    need_install=true
  fi

  if [ "${need_install}" = false ]; then
    return 0
  fi

  local pkg_mgr=""
  local pkgs=()
  local display_cmd=""

  if command -v apt-get >/dev/null 2>&1; then
    pkg_mgr="apt-get"
    pkgs=(curl build-essential pkg-config)
    if [ "${CLI_ONLY}" = false ]; then
      pkgs+=(libgtk-4-dev libadwaita-1-dev)
    fi
    display_cmd="sudo apt-get update && sudo apt-get install -y ${pkgs[*]}"
  elif command -v dnf >/dev/null 2>&1; then
    pkg_mgr="dnf"
    pkgs=(curl gcc pkgconf-pkg-config)
    if [ "${CLI_ONLY}" = false ]; then
      pkgs+=(gtk4-devel libadwaita-devel)
    fi
    display_cmd="sudo dnf install -y ${pkgs[*]}"
  elif command -v pacman >/dev/null 2>&1; then
    pkg_mgr="pacman"
    pkgs=(curl base-devel pkgconf)
    if [ "${CLI_ONLY}" = false ]; then
      pkgs+=(gtk4 libadwaita)
    fi
    display_cmd="sudo pacman -S --needed --noconfirm ${pkgs[*]}"
  elif command -v zypper >/dev/null 2>&1; then
    pkg_mgr="zypper"
    pkgs=(curl gcc pkg-config)
    if [ "${CLI_ONLY}" = false ]; then
      pkgs+=(gtk4-devel libadwaita-devel)
    fi
    display_cmd="sudo zypper --non-interactive install ${pkgs[*]}"
  else
    echo "Error: missing required build dependencies and no supported package manager found (apt-get, dnf, pacman, zypper)." >&2
    if [ "${CLI_ONLY}" = true ]; then
      echo "Please install: curl, a C compiler, pkg-config." >&2
    else
      echo "Please install: curl, a C compiler, pkg-config, and GTK4 + Libadwaita development headers." >&2
    fi
    exit 1
  fi

  echo "Missing system build dependencies detected."
  echo "Will run: ${display_cmd}"
  if ! confirm_action "Install missing system dependencies now?"; then
    echo "Installation aborted. To install dependencies manually, run:" >&2
    echo "  ${display_cmd}" >&2
    exit 1
  fi

  case "${pkg_mgr}" in
    apt-get)
      run_privileged apt-get update && run_privileged apt-get install -y "${pkgs[@]}"
      ;;
    dnf)
      run_privileged dnf install -y "${pkgs[@]}"
      ;;
    pacman)
      run_privileged pacman -S --needed --noconfirm "${pkgs[@]}"
      ;;
    zypper)
      run_privileged zypper --non-interactive install "${pkgs[@]}"
      ;;
  esac
}

ensure_rust_toolchain() {
  if [ -f "${HOME}/.cargo/env" ]; then
    # shellcheck disable=SC1091
    . "${HOME}/.cargo/env"
  fi

  if command -v cargo >/dev/null 2>&1; then
    return 0
  fi

  local rustup_cmd="curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs -o <tmp> && sh <tmp> -y"

  if [ "${SKIP_DEPS}" = true ]; then
    echo "Error: cargo is not installed. Install Rust via:" >&2
    echo "  https://rustup.rs" >&2
    exit 1
  fi

  if ! command -v curl >/dev/null 2>&1; then
    echo "Error: curl is required to install Rust via rustup." >&2
    exit 1
  fi

  echo "Rust (cargo) is not installed."
  echo "Will run: ${rustup_cmd}"
  if ! confirm_action "Install Rust toolchain via rustup now?"; then
    echo "Installation aborted. To install Rust manually, visit:" >&2
    echo "  https://rustup.rs" >&2
    exit 1
  fi

  local rustup_tmp=""
  rustup_tmp="$(mktemp)"
  trap 'rm -f "${rustup_tmp:-}"' RETURN
  chmod 700 "${rustup_tmp}"
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs -o "${rustup_tmp}"
  sh "${rustup_tmp}" -y
  rm -f "${rustup_tmp}"
  trap - RETURN

  if [ -f "${HOME}/.cargo/env" ]; then
    # shellcheck disable=SC1091
    . "${HOME}/.cargo/env"
  fi

  if ! command -v cargo >/dev/null 2>&1; then
    echo "Error: rustup completed, but cargo is still not available in PATH." >&2
    exit 1
  fi
}

ensure_system_deps
ensure_rust_toolchain

mkdir -p "${BIN_DIR}" "${APP_DIR}" "${ICON_DIR}"

cargo build --manifest-path "${REPO_ROOT}/src/apps/Cargo.toml" --release -p linome-cli
install -m 755 "${REPO_ROOT}/src/apps/target/release/linome" "${BIN_DIR}/linome"

if [ "${CLI_ONLY}" = true ]; then
  echo "Skipping linome-gui build (--cli-only)."
elif pkg-config --exists gtk4 libadwaita-1 2>/dev/null; then
  cargo build --manifest-path "${REPO_ROOT}/src/apps/Cargo.toml" --release -p linome-gui
  install -m 755 "${REPO_ROOT}/src/apps/target/release/linome-gui" "${BIN_DIR}/linome-gui"
else
  echo "Skipping linome-gui build: gtk4/libadwaita-1 dev headers not found."
fi

install -m 644 "${REPO_ROOT}/deploy/desktop/linome.desktop" "${APP_DIR}/linome.desktop"
install -m 644 "${REPO_ROOT}/deploy/desktop/linome.svg" "${ICON_DIR}/linome.svg"

echo "Installed linome assets to ${BIN_DIR}, ${APP_DIR}, and ${ICON_DIR}."
echo "Tip: Run 'linome setup' (or open Linome GUI -> Shell) to install recommended GNOME Shell extensions."

case ":${PATH}:" in
  *":${BIN_DIR}:"*) ;;
  *)
    echo "Note: ${BIN_DIR} is not in your PATH. Add 'export PATH=\"\${HOME}/.local/bin:\${PATH}\"' to your shell profile."
    ;;
esac
