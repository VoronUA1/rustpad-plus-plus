#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
UNINSTALL=0
if [[ "$(id -u)" -eq 0 ]]; then
  PREFIX="/usr/local"
else
  PREFIX="${HOME}/.local"
fi

while [[ $# -gt 0 ]]; do
  case "$1" in
    --prefix)
      PREFIX="$2"
      shift 2
      ;;
    --uninstall)
      UNINSTALL=1
      shift
      ;;
    -h|--help)
      echo "Usage: ./install.sh [--prefix <dir>] [--uninstall]"
      exit 0
      ;;
    *)
      echo "Unknown option: $1" >&2
      exit 1
      ;;
  esac
done

BIN_DIR="${PREFIX}/bin"
SHARE_DIR="${PREFIX}/share/rustpad-plus-plus"
APP_DIR="${PREFIX}/share/applications"
ICON_PNG_DIR="${PREFIX}/share/icons/hicolor/256x256/apps"
ICON_SVG_DIR="${PREFIX}/share/icons/hicolor/scalable/apps"

if [[ "${UNINSTALL}" -eq 1 ]]; then
  rm -f "${BIN_DIR}/rustpad-plus-plus" "${BIN_DIR}/rustpad-plus-plus.old"
  rm -rf "${SHARE_DIR}"
  rm -f "${APP_DIR}/rustpad-plus-plus.desktop"
  rm -f "${ICON_PNG_DIR}/rustpad-plus-plus.png" "${ICON_SVG_DIR}/rustpad-plus-plus.svg"
  echo "Uninstalled Rustpad++ from ${PREFIX}"
  exit 0
fi

mkdir -p "${BIN_DIR}" "${SHARE_DIR}/locales" "${APP_DIR}" "${ICON_PNG_DIR}" "${ICON_SVG_DIR}"
install -m 755 "${SCRIPT_DIR}/rustpad-plus-plus" "${BIN_DIR}/rustpad-plus-plus"
install -m 644 "${SCRIPT_DIR}/locales/"*.json "${SHARE_DIR}/locales/"
install -m 644 "${SCRIPT_DIR}/icon.png" "${ICON_PNG_DIR}/rustpad-plus-plus.png"
install -m 644 "${SCRIPT_DIR}/icon.svg" "${ICON_SVG_DIR}/rustpad-plus-plus.svg"
sed "s|^Exec=rustpad-plus-plus|Exec=${BIN_DIR}/rustpad-plus-plus|" "${SCRIPT_DIR}/rustpad-plus-plus.desktop" > "${APP_DIR}/rustpad-plus-plus.desktop"
chmod 644 "${APP_DIR}/rustpad-plus-plus.desktop"

if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database -q "${APP_DIR}" || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
  gtk-update-icon-cache -q -t -f "${PREFIX}/share/icons/hicolor" || true
fi

echo "Installed Rustpad++ to ${BIN_DIR}/rustpad-plus-plus"
if [[ ":${PATH}:" != *":${BIN_DIR}:"* ]]; then
  echo "Note: add ${BIN_DIR} to your PATH to launch 'rustpad-plus-plus' from the terminal."
fi
