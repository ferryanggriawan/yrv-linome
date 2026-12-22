#!/usr/bin/env bash
set -euo pipefail

PURGE_DATA=false
REVERT_EXTENSIONS=false
AUTO_YES=false

usage() {
  cat <<'EOF'
Usage: uninstall.sh [OPTIONS]

Options:
      --purge              Remove user config and data directories (config, presets, backups, synced wallpapers).
      --revert-extensions  Disable appindicatorsupport@rgcjonas.gmail.com and re-enable ubuntu-appindicators@ubuntu.com if present.
  -y, --yes                Automatically confirm prompts (e.g., --purge).
  -h, --help               Show this help message and exit.
EOF
}

while [ "$#" -gt 0 ]; do
  case "$1" in
    --purge)
      PURGE_DATA=true
      ;;
    --revert-extensions)
      REVERT_EXTENSIONS=true
      ;;
    -y|--yes)
      AUTO_YES=true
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

confirm_action() {
  local prompt="$1"
  if [ "${AUTO_YES}" = true ]; then
    return 0
  fi
  if [ ! -t 0 ]; then
    echo "Error: cannot prompt for confirmation in non-interactive mode. Re-run with --yes." >&2
    return 1
  fi
  local reply=""
  read -r -p "${prompt} [y/N] " reply
  case "${reply}" in
    y|Y|yes|YES) return 0 ;;
    *) return 1 ;;
  esac
}

rm -f \
  "${HOME}/.local/bin/linome" \
  "${HOME}/.local/bin/linome-gui" \
  "${HOME}/.local/share/applications/linome.desktop" \
  "${HOME}/.local/share/icons/hicolor/scalable/apps/linome.svg"

cleanup_systemd_units() {
  local systemd_user_dir="${XDG_CONFIG_HOME:-${HOME}/.config}/systemd/user"
  local units=(
    "linome-wallpaper-sync.timer"
    "linome-wallpaper-sync.service"
    "linome-wallpaper-rotate.timer"
    "linome-wallpaper-rotate.service"
  )
  local removed_unit=false

  for unit in "${units[@]}"; do
    if command -v systemctl >/dev/null 2>&1; then
      systemctl --user disable --now "${unit}" >/dev/null 2>&1 || true
    fi
    if [ -f "${systemd_user_dir}/${unit}" ]; then
      rm -f "${systemd_user_dir}/${unit}"
      removed_unit=true
    fi
  done

  if [ "${removed_unit}" = true ] && command -v systemctl >/dev/null 2>&1; then
    systemctl --user daemon-reload >/dev/null 2>&1 || true
  fi
}

cleanup_tray_group_extension() {
  local uuid="linome-tray-group@yrv"
  if command -v gnome-extensions >/dev/null 2>&1; then
    gnome-extensions disable "${uuid}" >/dev/null 2>&1 || true
  fi
  rm -rf "${HOME}/.local/share/gnome-shell/extensions/${uuid}"
}

cleanup_managed_shell_theme() {
  local theme_name="Linome-Shell"
  local user_theme_uuid="user-theme@gnome-shell-extensions.gcampax.github.com"
  local schema="org.gnome.shell.extensions.user-theme"
  local schemadir=""
  local current=""

  if command -v gsettings >/dev/null 2>&1; then
    if [ -d "${HOME}/.local/share/gnome-shell/extensions/${user_theme_uuid}/schemas" ]; then
      schemadir="${HOME}/.local/share/gnome-shell/extensions/${user_theme_uuid}/schemas"
    elif [ -d "/usr/share/gnome-shell/extensions/${user_theme_uuid}/schemas" ]; then
      schemadir="/usr/share/gnome-shell/extensions/${user_theme_uuid}/schemas"
    fi

    if [ -n "${schemadir}" ]; then
      current="$(gsettings --schemadir "${schemadir}" get "${schema}" name 2>/dev/null || true)"
      if [ "${current}" = "'${theme_name}'" ]; then
        gsettings --schemadir "${schemadir}" set "${schema}" name '' >/dev/null 2>&1 || true
      fi
    else
      current="$(gsettings get "${schema}" name 2>/dev/null || true)"
      if [ "${current}" = "'${theme_name}'" ]; then
        gsettings set "${schema}" name '' >/dev/null 2>&1 || true
      fi
    fi
  fi

  rm -rf "${HOME}/.local/share/themes/${theme_name}"
}

revert_third_party_extensions() {
  if [ "${REVERT_EXTENSIONS}" != true ]; then
    return 0
  fi

  local ubuntu_ext="ubuntu-appindicators@ubuntu.com"
  local appindicator_ext="appindicatorsupport@rgcjonas.gmail.com"

  if ! command -v gnome-extensions >/dev/null 2>&1; then
    echo "Skipping extension revert: gnome-extensions not found."
    return 0
  fi

  gnome-extensions disable "${appindicator_ext}" >/dev/null 2>&1 || true
  if [ -d "/usr/share/gnome-shell/extensions/${ubuntu_ext}" ] || gnome-extensions info "${ubuntu_ext}" >/dev/null 2>&1; then
    gnome-extensions enable "${ubuntu_ext}" >/dev/null 2>&1 || true
    echo "Disabled ${appindicator_ext} and re-enabled ${ubuntu_ext}."
  else
    echo "Disabled ${appindicator_ext} (${ubuntu_ext} is not installed)."
  fi
}

purge_user_data() {
  if [ "${PURGE_DATA}" != true ]; then
    return 0
  fi

  local config_dir="${XDG_CONFIG_HOME:-${HOME}/.config}/linome"
  local data_dir="${XDG_DATA_HOME:-${HOME}/.local/share}/linome"

  if [ -e "${config_dir}" ] || [ -e "${data_dir}" ]; then
    echo "The following user directories will be permanently deleted:"
    [ -e "${config_dir}" ] && echo "  ${config_dir}"
    [ -e "${data_dir}" ] && echo "  ${data_dir}"
    if confirm_action "Permanently delete Linome user config and data?"; then
      rm -rf "${config_dir}" "${data_dir}"
      echo "Removed Linome user config and data directories."
    else
      if [ ! -t 0 ] && [ "${AUTO_YES}" != true ]; then
        exit 1
      fi
      echo "Skipped removing user config and data."
    fi
  else
    echo "No Linome user config or data directories found."
  fi
}

cleanup_systemd_units
cleanup_tray_group_extension
cleanup_managed_shell_theme
revert_third_party_extensions
purge_user_data

echo "Uninstalled linome binaries, desktop assets, systemd units, bundled extension, and managed shell theme."
if [ "${PURGE_DATA}" = false ]; then
  echo "User config and data were kept. Run with --purge to remove them."
fi
