#!/bin/sh
set -eu

# Kube-Kats Field Manual (k8sec.dev) one-line installer for macOS & Linux.
# Usage:
#   curl -fsSL https://raw.githubusercontent.com/ethanolivertroy/k8sec/main/apps/kube-kats/scripts/install.sh | sh

REPO="ethanolivertroy/k8sec"

OS="$(uname -s)"
ARCH="$(uname -m)"

case "$OS" in
    Darwin) PLATFORM="macos" ;;
    Linux)  PLATFORM="linux" ;;
    *)
        echo "Unsupported OS: $OS. Download a release binary from https://github.com/$REPO/releases" >&2
        exit 1
        ;;
esac

case "$ARCH" in
    arm64|aarch64) ARCH_LABEL="arm64" ;;
    x86_64|amd64)  ARCH_LABEL="x64" ;;
    *)
        echo "Unsupported architecture: $ARCH" >&2
        exit 1
        ;;
esac

echo "==> Fetching latest Kube-Kats Field Manual release..."
# Prefer per-app tag `kube-kats/v*`. Releases cut before the rename used
# `kcsa-field-manual/v*` or plain `v*` tags (e.g. v0.1.0) and the old names.
RELEASES_JSON="$(curl -fsSL "https://api.github.com/repos/$REPO/releases?per_page=20")"
TAGS="$(printf '%s' "$RELEASES_JSON" \
    | sed -n 's/.*"tag_name"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p')"
TAG="$(printf '%s\n' "$TAGS" | grep -E '^kube-kats/v[0-9]' | head -n 1 || true)"
if [ -z "$TAG" ]; then
    TAG="$(printf '%s\n' "$TAGS" | grep -E '^(kcsa-field-manual/v|v)[0-9]' | head -n 1 || true)"
fi

if [ -z "$TAG" ]; then
    echo "Error: could not determine latest release tag from GitHub." >&2
    exit 1
fi

case "$TAG" in
    kube-kats/*)
        APP_NAME="Kube-Kats Field Manual"
        ASSET_PREFIX="Kube-Kats-Field-Manual"
        BIN_NAME="kube-kats"
        ;;
    *)
        APP_NAME="KCSA Field Manual"
        ASSET_PREFIX="KCSA-Field-Manual"
        BIN_NAME="kcsa-workbench"
        ;;
esac

VERSION="${TAG#kube-kats/}"
VERSION="${VERSION#kcsa-field-manual/}"
VERSION="${VERSION#v}"
ASSET="${ASSET_PREFIX}-${VERSION}-${PLATFORM}-${ARCH_LABEL}.tar.gz"
TAG_ENCODED="$(printf '%s' "$TAG" | sed 's|/|%2F|g')"
URL="https://github.com/$REPO/releases/download/${TAG_ENCODED}/${ASSET}"

TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT

echo "==> Downloading $ASSET ($TAG)..."
curl -fL "$URL" -o "$TMP_DIR/$ASSET"

tar -xzf "$TMP_DIR/$ASSET" -C "$TMP_DIR"

if [ "$PLATFORM" = "macos" ]; then
    DEST_DIR="/Applications"
    if [ ! -w "$DEST_DIR" ]; then
        DEST_DIR="$HOME/Applications"
        mkdir -p "$DEST_DIR"
    fi
    rm -rf "$DEST_DIR/$APP_NAME.app"
    mv "$TMP_DIR/$APP_NAME.app" "$DEST_DIR/$APP_NAME.app"
    xattr -dr com.apple.quarantine "$DEST_DIR/$APP_NAME.app" 2>/dev/null || true
    echo ""
    echo "Installed '$APP_NAME.app' to $DEST_DIR"
    echo "Launch with: open \"$DEST_DIR/$APP_NAME.app\""
else
    DEST_DIR="${HOME}/.local/bin"
    mkdir -p "$DEST_DIR"
    mv "$TMP_DIR/$BIN_NAME" "$DEST_DIR/$BIN_NAME"
    chmod +x "$DEST_DIR/$BIN_NAME"
    echo ""
    echo "Installed '$BIN_NAME' to $DEST_DIR/$BIN_NAME"
    case ":${PATH}:" in
        *":$DEST_DIR:"*) ;;
        *) echo "Add $DEST_DIR to your PATH to run '$BIN_NAME' from anywhere." ;;
    esac
fi
