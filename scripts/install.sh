#!/bin/sh
set -eu

# KCSA Field Manual one-line installer for macOS & Linux.
# Usage:
#   curl -fsSL https://raw.githubusercontent.com/ethanolivertroy/k8s-security-kcsa/main/scripts/install.sh | sh

REPO="ethanolivertroy/k8s-security-kcsa"
APP_NAME="KCSA Field Manual"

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

echo "==> Fetching latest KCSA Field Manual release..."
TAG="$(curl -fsSL "https://api.github.com/repos/$REPO/releases/latest" \
    | sed -n 's/.*"tag_name"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p' | head -n 1)"

if [ -z "$TAG" ]; then
    echo "Error: could not determine latest release tag from GitHub." >&2
    exit 1
fi

VERSION="${TAG#v}"
ASSET="KCSA-Field-Manual-${VERSION}-${PLATFORM}-${ARCH_LABEL}.tar.gz"
URL="https://github.com/$REPO/releases/download/${TAG}/${ASSET}"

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
    # Remove quarantine bit if present on unsigned/ad-hoc community builds
    xattr -dr com.apple.quarantine "$DEST_DIR/$APP_NAME.app" 2>/dev/null || true
    echo ""
    echo "Installed '$APP_NAME.app' to $DEST_DIR"
    echo "Launch with: open \"$DEST_DIR/$APP_NAME.app\""
else
    DEST_DIR="${HOME}/.local/bin"
    mkdir -p "$DEST_DIR"
    mv "$TMP_DIR/kcsa-workbench" "$DEST_DIR/kcsa-workbench"
    chmod +x "$DEST_DIR/kcsa-workbench"
    echo ""
    echo "Installed 'kcsa-workbench' to $DEST_DIR/kcsa-workbench"
    case ":${PATH}:" in
        *":$DEST_DIR:"*) ;;
        *) echo "Add $DEST_DIR to your PATH to run 'kcsa-workbench' from anywhere." ;;
    esac
fi
