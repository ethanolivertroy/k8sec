#!/usr/bin/env bash
set -euo pipefail

# Build and package "KCSA Field Manual.app" and a drag-to-Applications .dmg on macOS.
#
# Usage:
#   ./apps/kcsa-field-manual/scripts/package-macos.sh [--skip-build] [--install] [--tar] [--target <rust-triple>]
#
# Environment variables:
#   MAC_APP_SIGN   Optional codesign identity (e.g. "Developer ID Application: ...").
#                  Defaults to ad-hoc signing ("-") for local sharing.

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
APP_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
REPO_ROOT="$(cd "$APP_DIR/../.." && pwd)"
cd "$REPO_ROOT"

APP_NAME="KCSA Field Manual"
BUNDLE_ID="dev.k8sec.kcsa-field-manual"
PKG_NAME="kcsa-workbench"
BIN_NAME="kcsa-workbench"
ICON_SRC="$REPO_ROOT/shared/art/kube-cat/cat_guide.png"

SKIP_BUILD=false
INSTALL_LOCAL=false
MAKE_TAR=false
TARGET_TRIPLE=""

while [[ $# -gt 0 ]]; do
    case "$1" in
        --skip-build) SKIP_BUILD=true; shift ;;
        --install) INSTALL_LOCAL=true; shift ;;
        --tar) MAKE_TAR=true; shift ;;
        --target) TARGET_TRIPLE="$2"; shift 2 ;;
        -h|--help)
            sed -n '3,12p' "$0"
            exit 0
            ;;
        *) echo "Unknown argument: $1" >&2; exit 1 ;;
    esac
done

VERSION="$(sed -n 's/^version = "\([^"]*\)"/\1/p' "$APP_DIR/Cargo.toml" | head -n 1)"
VERSION="${VERSION:-0.1.0}"

if [[ -n "$TARGET_TRIPLE" ]]; then
    BIN_PATH="$REPO_ROOT/target/$TARGET_TRIPLE/release/$BIN_NAME"
    case "$TARGET_TRIPLE" in
        aarch64-*) ARCH_LABEL="arm64" ;;
        x86_64-*)  ARCH_LABEL="x64" ;;
        *)         ARCH_LABEL="$TARGET_TRIPLE" ;;
    esac
else
    BIN_PATH="$REPO_ROOT/target/release/$BIN_NAME"
    case "$(uname -m)" in
        arm64|aarch64) ARCH_LABEL="arm64" ;;
        x86_64)        ARCH_LABEL="x64" ;;
        *)             ARCH_LABEL="$(uname -m)" ;;
    esac
fi

if [[ "$SKIP_BUILD" != true ]]; then
    echo "==> Building release binary ($ARCH_LABEL)..."
    if [[ -n "$TARGET_TRIPLE" ]]; then
        cargo build --release -p "$PKG_NAME" --bin "$BIN_NAME" --target "$TARGET_TRIPLE"
    else
        cargo build --release -p "$PKG_NAME" --bin "$BIN_NAME"
    fi
fi

if [[ ! -f "$BIN_PATH" ]]; then
    echo "Error: compiled binary not found at $BIN_PATH" >&2
    exit 1
fi

DIST_DIR="$APP_DIR/dist"
APP_BUNDLE="$DIST_DIR/$APP_NAME.app"
ICONSET_DIR="$DIST_DIR/icon.iconset"
ICNS_PATH="$DIST_DIR/icon.icns"

mkdir -p "$DIST_DIR"
rm -rf "$APP_BUNDLE" "$ICONSET_DIR" "$ICNS_PATH"

echo "==> Generating macOS .icns app icon from $ICON_SRC..."
mkdir -p "$ICONSET_DIR"
for size in 16 32 128 256 512; do
    double=$((size * 2))
    sips -z "$size" "$size" "$ICON_SRC" --out "$ICONSET_DIR/icon_${size}x${size}.png" >/dev/null
    sips -z "$double" "$double" "$ICON_SRC" --out "$ICONSET_DIR/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$ICONSET_DIR" -o "$ICNS_PATH"
rm -rf "$ICONSET_DIR"

echo "==> Assembling $APP_BUNDLE..."
mkdir -p "$APP_BUNDLE/Contents/MacOS" "$APP_BUNDLE/Contents/Resources"
cp "$BIN_PATH" "$APP_BUNDLE/Contents/MacOS/$BIN_NAME"
chmod +x "$APP_BUNDLE/Contents/MacOS/$BIN_NAME"
cp "$ICNS_PATH" "$APP_BUNDLE/Contents/Resources/icon.icns"

cat > "$APP_BUNDLE/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key>
    <string>$APP_NAME</string>
    <key>CFBundleDisplayName</key>
    <string>$APP_NAME</string>
    <key>CFBundleIdentifier</key>
    <string>$BUNDLE_ID</string>
    <key>CFBundleExecutable</key>
    <string>$BIN_NAME</string>
    <key>CFBundleIconFile</key>
    <string>icon</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleShortVersionString</key>
    <string>$VERSION</string>
    <key>CFBundleVersion</key>
    <string>$VERSION</string>
    <key>LSMinimumSystemVersion</key>
    <string>13.0</string>
    <key>LSApplicationCategoryType</key>
    <string>public.app-category.education</string>
    <key>NSHighResolutionCapable</key>
    <true/>
</dict>
</plist>
PLIST

SIGN_ID="${MAC_APP_SIGN:--}"
echo "==> Signing bundle with identity: $SIGN_ID"
if [[ "$SIGN_ID" == "-" ]]; then
    codesign --force --deep --sign - "$APP_BUNDLE"
else
    codesign --force --deep --options runtime --timestamp --sign "$SIGN_ID" "$APP_BUNDLE"
fi
codesign --verify --verbose=2 "$APP_BUNDLE"

DMG_NAME="KCSA-Field-Manual-${VERSION}-macos-${ARCH_LABEL}.dmg"
DMG_PATH="$DIST_DIR/$DMG_NAME"
STAGING_DIR="$DIST_DIR/.dmg-staging"
rm -rf "$STAGING_DIR" "$DMG_PATH"
mkdir -p "$STAGING_DIR"
cp -R "$APP_BUNDLE" "$STAGING_DIR/"
ln -s /Applications "$STAGING_DIR/Applications"

echo "==> Creating DMG installer: $DMG_PATH"
hdiutil create \
    -volname "$APP_NAME" \
    -srcfolder "$STAGING_DIR" \
    -ov \
    -format UDZO \
    "$DMG_PATH" >/dev/null
rm -rf "$STAGING_DIR"

if [[ "$MAKE_TAR" == true ]]; then
    TAR_PATH="$DIST_DIR/KCSA-Field-Manual-${VERSION}-macos-${ARCH_LABEL}.tar.gz"
    echo "==> Creating release archive: $TAR_PATH"
    tar -C "$DIST_DIR" -czf "$TAR_PATH" "$APP_NAME.app"
fi

if [[ "$INSTALL_LOCAL" == true ]]; then
    mkdir -p "$HOME/Applications"
    rm -rf "$HOME/Applications/$APP_NAME.app"
    cp -R "$APP_BUNDLE" "$HOME/Applications/"
    echo "==> Installed to $HOME/Applications/$APP_NAME.app"
fi

echo ""
echo "Done! Built artifacts:"
ls -lh "$APP_BUNDLE/Contents/MacOS/$BIN_NAME" "$DMG_PATH"
