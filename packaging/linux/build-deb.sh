#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="${ROOT_DIR:-$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)}"
VERSION="${VERSION:-$(sed -nE 's/^version[[:space:]]*=[[:space:]]*"([^"]+)"/\1/p' "${ROOT_DIR}/Cargo.toml" | head -n 1)}"
DEB_ARCH="${DEB_ARCH:-amd64}"
TARGET="${TARGET:-$(if [[ "${DEB_ARCH}" == "arm64" ]]; then echo "aarch64-unknown-linux-gnu"; else echo "x86_64-unknown-linux-gnu"; fi)}"
BIN_PATH="${BIN_PATH:-${ROOT_DIR}/target/${TARGET}/release/rustpad-plus-plus}"
OUT_DIR="${OUT_DIR:-${ROOT_DIR}/dist}"

if [[ ! -f "${BIN_PATH}" ]]; then
  echo "Error: compiled binary not found at ${BIN_PATH}" >&2
  exit 1
fi

mkdir -p "${OUT_DIR}"
WORK_DIR="$(mktemp -d)"
trap 'rm -rf "${WORK_DIR}"' EXIT

PKG_ROOT="${WORK_DIR}/rustpad-plus-plus_${VERSION}_${DEB_ARCH}"
mkdir -p \
  "${PKG_ROOT}/DEBIAN" \
  "${PKG_ROOT}/usr/bin" \
  "${PKG_ROOT}/usr/share/rustpad-plus-plus/locales" \
  "${PKG_ROOT}/usr/share/applications" \
  "${PKG_ROOT}/usr/share/icons/hicolor/256x256/apps" \
  "${PKG_ROOT}/usr/share/icons/hicolor/scalable/apps" \
  "${PKG_ROOT}/usr/share/doc/rustpad-plus-plus"

install -m 755 "${BIN_PATH}" "${PKG_ROOT}/usr/bin/rustpad-plus-plus"
install -m 644 "${ROOT_DIR}/locales/"*.json "${PKG_ROOT}/usr/share/rustpad-plus-plus/locales/"
install -m 644 "${ROOT_DIR}/packaging/linux/rustpad-plus-plus.desktop" "${PKG_ROOT}/usr/share/applications/rustpad-plus-plus.desktop"
install -m 644 "${ROOT_DIR}/build/icon.png" "${PKG_ROOT}/usr/share/icons/hicolor/256x256/apps/rustpad-plus-plus.png"
install -m 644 "${ROOT_DIR}/build/icon.svg" "${PKG_ROOT}/usr/share/icons/hicolor/scalable/apps/rustpad-plus-plus.svg"
install -m 644 "${ROOT_DIR}/LICENSE" "${PKG_ROOT}/usr/share/doc/rustpad-plus-plus/copyright"

INSTALLED_SIZE="$(du -sk "${PKG_ROOT}/usr" | awk '{print $1}')"

cat > "${PKG_ROOT}/DEBIAN/control" <<EOF
Package: rustpad-plus-plus
Version: ${VERSION}
Section: devel
Priority: optional
Architecture: ${DEB_ARCH}
Installed-Size: ${INSTALLED_SIZE}
Depends: git, libfontconfig1, libx11-6, libx11-xcb1, libxcb1, libxkbcommon0, libxkbcommon-x11-0, libvulkan1, libasound2t64 | libasound2
Maintainer: Baris Kisir <bariskisir@gmail.com>
Homepage: https://github.com/bariskisir/rustpad-plus-plus
Description: Cross-platform text editor
 Rustpad++ is a fast desktop text editor for code and plain text.
EOF

cat > "${PKG_ROOT}/DEBIAN/postinst" <<'EOF'
#!/bin/sh
set -e
if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database -q /usr/share/applications || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
  gtk-update-icon-cache -q -t -f /usr/share/icons/hicolor || true
fi
EOF
chmod 755 "${PKG_ROOT}/DEBIAN/postinst"

cat > "${PKG_ROOT}/DEBIAN/postrm" <<'EOF'
#!/bin/sh
set -e
if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database -q /usr/share/applications || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
  gtk-update-icon-cache -q -t -f /usr/share/icons/hicolor || true
fi
EOF
chmod 755 "${PKG_ROOT}/DEBIAN/postrm"

DEB_OUT="${OUT_DIR}/rustpad-plus-plus-${VERSION}-linux-${DEB_ARCH}.deb"
dpkg-deb --root-owner-group --build "${PKG_ROOT}" "${DEB_OUT}"
echo "Built Debian package: ${DEB_OUT}"
