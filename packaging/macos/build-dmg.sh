#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="${ROOT_DIR:-$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)}"
VERSION="${VERSION:-$(sed -nE 's/^version[[:space:]]*=[[:space:]]*"([^"]+)"/\1/p' "${ROOT_DIR}/Cargo.toml" | head -n 1)}"
ARCH_LABEL="${ARCH_LABEL:-arm64}"
TARGET="${TARGET:-$(if [[ "${ARCH_LABEL}" == "x64" ]]; then echo "x86_64-apple-darwin"; else echo "aarch64-apple-darwin"; fi)}"
BIN_PATH="${BIN_PATH:-${ROOT_DIR}/target/${TARGET}/release/rustpad-plus-plus}"
OUT_DIR="${OUT_DIR:-${ROOT_DIR}/dist}"

if [[ ! -f "${BIN_PATH}" ]]; then
  echo "Error: compiled binary not found at ${BIN_PATH}" >&2
  exit 1
fi

mkdir -p "${OUT_DIR}"
WORK_DIR="$(mktemp -d)"
trap 'rm -rf "${WORK_DIR}"' EXIT

APP_DIR="${WORK_DIR}/stage/Rustpad++.app"
mkdir -p "${APP_DIR}/Contents/MacOS" "${APP_DIR}/Contents/Resources/locales"

cp "${BIN_PATH}" "${APP_DIR}/Contents/MacOS/rustpad-plus-plus"
chmod 755 "${APP_DIR}/Contents/MacOS/rustpad-plus-plus"

cp "${ROOT_DIR}/locales/"*.json "${APP_DIR}/Contents/Resources/locales/"
cp "${ROOT_DIR}/LICENSE" "${APP_DIR}/Contents/Resources/LICENSE"
cp "${ROOT_DIR}/packaging/macos/Info.plist" "${APP_DIR}/Contents/Info.plist"

if [[ -x /usr/libexec/PlistBuddy ]]; then
  /usr/libexec/PlistBuddy -c "Set :CFBundleShortVersionString ${VERSION}" "${APP_DIR}/Contents/Info.plist"
  /usr/libexec/PlistBuddy -c "Set :CFBundleVersion ${VERSION}" "${APP_DIR}/Contents/Info.plist"
else
  sed -i '' -E "s|<string>[0-9]+\.[0-9]+\.[0-9]+[^<]*</string>|<string>${VERSION}</string>|g" "${APP_DIR}/Contents/Info.plist"
fi

ICONSET_DIR="${WORK_DIR}/icon.iconset"
mkdir -p "${ICONSET_DIR}"
for size in 16 32 128 256 512; do
  sips -z "${size}" "${size}" "${ROOT_DIR}/build/icon.png" --out "${ICONSET_DIR}/icon_${size}x${size}.png" >/dev/null
  double=$((size * 2))
  sips -z "${double}" "${double}" "${ROOT_DIR}/build/icon.png" --out "${ICONSET_DIR}/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "${ICONSET_DIR}" -o "${APP_DIR}/Contents/Resources/icon.icns"

if command -v codesign >/dev/null 2>&1; then
  codesign --force --deep --sign - "${APP_DIR}"
fi

DMG_STAGE="${WORK_DIR}/dmg"
mkdir -p "${DMG_STAGE}"
cp -R "${APP_DIR}" "${DMG_STAGE}/Rustpad++.app"
ln -s /Applications "${DMG_STAGE}/Applications"

DMG_OUT="${OUT_DIR}/rustpad-plus-plus-${VERSION}-macos-${ARCH_LABEL}.dmg"
rm -f "${DMG_OUT}"
hdiutil create \
  -volname "Rustpad++ ${VERSION}" \
  -srcfolder "${DMG_STAGE}" \
  -ov \
  -format UDZO \
  "${DMG_OUT}"

TAR_OUT="${OUT_DIR}/rustpad-plus-plus-${VERSION}-macos-${ARCH_LABEL}.tar.gz"
tar -czf "${TAR_OUT}" -C "${WORK_DIR}/stage" "Rustpad++.app"

echo "Built macOS packages:"
echo "  ${DMG_OUT}"
echo "  ${TAR_OUT}"
