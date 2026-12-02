#!/usr/bin/env bash
set -euo pipefail

# Build command for Cloudflare Workers Builds (the Git-connected deploy of kats.k8sec.dev).
#
# Workers Builds settings for the `kube-kats` Worker:
#   Root directory:  apps/kube-kats
#   Build command:   bash scripts/cloudflare-build.sh
#   Deploy command:  npx wrangler deploy
#
# The build image has Node and Python but no Rust toolchain, wasm-bindgen or
# Binaryen, so this script installs them and then runs build-web.sh. It also
# works on a developer machine, where it skips whatever is already installed.

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/../../.." && pwd)"

BINARYEN_VERSION=133
BINARYEN_SHA256=2dc9c7813f5375db93d96ead4b78222fcc3e2677bbb832297af4797782a37489

# Checksums of the prebuilt wasm-bindgen CLI (x86_64-unknown-linux-musl), by version.
# A version missing from this list is compiled from crates.io instead, which is
# slower (a few minutes) but needs no entry here.
wasm_bindgen_sha256() {
    case "$1" in
        0.2.130) echo 9687f3bb551b9f66f37ed32a40d7913a00f7962db653054e56857bc306c3227f ;;
        *) echo "" ;;
    esac
}

TOOLS_DIR="${KUBE_KATS_TOOLS_DIR:-$HOME/.cache/kube-kats-build-tools}"
mkdir -p "$TOOLS_DIR/bin"
export PATH="$TOOLS_DIR/bin:$HOME/.cargo/bin:$PATH"

fetch_verified() { # url sha256 destination
    curl --proto '=https' --tlsv1.2 -fsSL --retry 3 -o "$3" "$1"
    echo "$2  $3" | sha256sum -c - >/dev/null || {
        echo "Error: checksum mismatch for $1" >&2
        exit 1
    }
}

echo "==> Rust toolchain"
if ! command -v cargo >/dev/null 2>&1; then
    curl --proto '=https' --tlsv1.2 -fsSL https://sh.rustup.rs \
        | sh -s -- -y --profile minimal --default-toolchain stable --no-modify-path
fi
if command -v rustup >/dev/null 2>&1; then
    rustup target add wasm32-unknown-unknown
fi
cargo --version

echo "==> wasm-bindgen CLI"
WB_VER="$(python3 -c '
import sys, tomllib
pkgs = tomllib.load(open(sys.argv[1], "rb"))["package"]
print(next(p["version"] for p in pkgs if p["name"] == "wasm-bindgen"))
' "$REPO_ROOT/Cargo.lock")"
if [[ "$(wasm-bindgen --version 2>/dev/null || true)" != "wasm-bindgen $WB_VER" ]]; then
    WB_SHA="$(wasm_bindgen_sha256 "$WB_VER")"
    if [[ -n "$WB_SHA" && "$(uname -sm)" == "Linux x86_64" ]]; then
        WB_NAME="wasm-bindgen-$WB_VER-x86_64-unknown-linux-musl"
        fetch_verified "https://github.com/wasm-bindgen/wasm-bindgen/releases/download/$WB_VER/$WB_NAME.tar.gz" \
            "$WB_SHA" "$TOOLS_DIR/wasm-bindgen.tar.gz"
        tar -xzf "$TOOLS_DIR/wasm-bindgen.tar.gz" -C "$TOOLS_DIR"
        install -m 755 "$TOOLS_DIR/$WB_NAME/wasm-bindgen" "$TOOLS_DIR/bin/wasm-bindgen"
        rm -rf "$TOOLS_DIR/wasm-bindgen.tar.gz" "${TOOLS_DIR:?}/$WB_NAME"
    else
        cargo install wasm-bindgen-cli --version "$WB_VER" --locked --root "$TOOLS_DIR"
    fi
fi
wasm-bindgen --version

echo "==> Binaryen (wasm-opt)"
if [[ "$(wasm-opt --version 2>/dev/null || true)" != *"version $BINARYEN_VERSION"* ]]; then
    if [[ "$(uname -sm)" == "Linux x86_64" ]]; then
        fetch_verified "https://github.com/WebAssembly/binaryen/releases/download/version_$BINARYEN_VERSION/binaryen-version_$BINARYEN_VERSION-x86_64-linux.tar.gz" \
            "$BINARYEN_SHA256" "$TOOLS_DIR/binaryen.tar.gz"
        tar -xzf "$TOOLS_DIR/binaryen.tar.gz" -C "$TOOLS_DIR" "binaryen-version_$BINARYEN_VERSION/bin/wasm-opt"
        install -m 755 "$TOOLS_DIR/binaryen-version_$BINARYEN_VERSION/bin/wasm-opt" "$TOOLS_DIR/bin/wasm-opt"
        rm -rf "$TOOLS_DIR/binaryen.tar.gz" "${TOOLS_DIR:?}/binaryen-version_$BINARYEN_VERSION"
    else
        echo "Note: install Binaryen $BINARYEN_VERSION yourself on this platform; continuing without wasm-opt." >&2
    fi
fi
wasm-opt --version || true

exec "$SCRIPT_DIR/build-web.sh" "$@"
