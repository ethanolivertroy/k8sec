#!/usr/bin/env bash
set -euo pipefail

# Build Kube-Kats Field Manual for WebAssembly (WebGPU + WebGL2 fallback) into apps/kube-kats/dist/web/
# Ready to preview locally or deploy to Cloudflare Workers Static Assets (kats.k8sec.dev).
#
# Prerequisites:
#   rustup target add wasm32-unknown-unknown
#   cargo install wasm-bindgen-cli --version <version in Cargo.lock> --locked
#   (optional) brew install binaryen   # provides wasm-opt for smaller downloads

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
APP_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
REPO_ROOT="$(cd "$APP_DIR/../.." && pwd)"
cd "$REPO_ROOT"

OUT_DIR="${1:-$APP_DIR/dist/web}"
ARTIFACT="$REPO_ROOT/target/wasm32-unknown-unknown/release/kube_kats.wasm"

echo "==> Checking wasm-bindgen CLI version against Cargo.lock..."
WB_VER="$(python3 -c '
import sys, tomllib
pkgs = tomllib.load(open(sys.argv[1], "rb"))["package"]
print(next((p["version"] for p in pkgs if p["name"] == "wasm-bindgen"), ""))
' "$REPO_ROOT/Cargo.lock")"

if ! command -v wasm-bindgen >/dev/null 2>&1; then
    echo "Error: wasm-bindgen CLI not found." >&2
    if [[ -n "$WB_VER" ]]; then
        echo "Install with: cargo install wasm-bindgen-cli --version $WB_VER --locked" >&2
    fi
    exit 2
fi

if [[ -n "$WB_VER" && "$(wasm-bindgen --version)" != "wasm-bindgen $WB_VER" ]]; then
    echo "Error: wasm-bindgen mismatch (have $(wasm-bindgen --version), lockfile needs $WB_VER)." >&2
    echo "Install with: cargo install wasm-bindgen-cli --version $WB_VER --locked" >&2
    exit 2
fi

echo "==> Building wasm32-unknown-unknown release..."
export CARGO_PROFILE_RELEASE_OPT_LEVEL="${CARGO_PROFILE_RELEASE_OPT_LEVEL:-s}"
export CARGO_PROFILE_RELEASE_LTO="${CARGO_PROFILE_RELEASE_LTO:-thin}"
export CARGO_PROFILE_RELEASE_CODEGEN_UNITS="${CARGO_PROFILE_RELEASE_CODEGEN_UNITS:-1}"
export CARGO_PROFILE_RELEASE_DEBUG=0
export CARGO_PROFILE_RELEASE_STRIP=debuginfo
export RUSTFLAGS="${RUSTFLAGS:-} -C link-arg=-zstack-size=2097152 --remap-path-prefix=$HOME=/home --remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo"

cargo build -p kube-kats --lib --target wasm32-unknown-unknown --release

if [[ ! -f "$ARTIFACT" ]]; then
    echo "Error: expected WASM artifact missing at $ARTIFACT" >&2
    exit 1
fi

rm -rf "$OUT_DIR"
mkdir -p "$OUT_DIR"

echo "==> Running wasm-bindgen..."
wasm-bindgen --target web --out-dir "$OUT_DIR" --out-name app --remove-name-section "$ARTIFACT"

if command -v wasm-opt >/dev/null 2>&1; then
    WOPT_VER="$(wasm-opt --version | sed -n 's/.*version \([0-9]*\).*/\1/p' | head -n 1)"
    if [[ -n "$WOPT_VER" && "$WOPT_VER" -ge 121 ]]; then
        echo "==> Optimizing WASM with wasm-opt (version $WOPT_VER) -Oz..."
        wasm-opt -Oz \
            --enable-bulk-memory \
            --enable-nontrapping-float-to-int \
            --enable-sign-ext \
            --enable-reference-types \
            --enable-exception-handling \
            "$OUT_DIR/app_bg.wasm" -o "$OUT_DIR/app_bg.opt.wasm"
        mv "$OUT_DIR/app_bg.opt.wasm" "$OUT_DIR/app_bg.wasm"
    else
        echo "Note: skipping wasm-opt (found version '${WOPT_VER:-unknown}'; requires binaryen >= 121 for wasm-bindgen externref tables)."
    fi
else
    echo "Note: wasm-opt not found (skipping extra size optimization)."
fi

echo "==> Verifying __wbindgen_externrefs table export integrity..."
python3 - "$OUT_DIR/app_bg.wasm" <<'PY'
import sys

data = open(sys.argv[1], "rb").read()
assert data[:4] == b"\x00asm", "invalid wasm magic"
i = 8
def uleb(b, pos):
    v = s = 0
    while True:
        byte = b[pos]; pos += 1
        v |= (byte & 0x7f) << s
        if not (byte & 0x80):
            return v, pos
        s += 7

tables = []
externref_export_idx = None
while i < len(data):
    sec_id = data[i]; i += 1
    sec_len, i = uleb(data, i)
    end = i + sec_len
    if sec_id == 4:
        cnt, p = uleb(data, i)
        for _ in range(cnt):
            et = data[p]; p += 1
            flags = data[p]; p += 1
            _, p = uleb(data, p)
            if flags & 1:
                _, p = uleb(data, p)
            tables.append(et)
    elif sec_id == 7:
        cnt, p = uleb(data, i)
        for _ in range(cnt):
            nlen, p = uleb(data, p)
            name = data[p:p+nlen].decode("utf-8", "replace"); p += nlen
            kind = data[p]; p += 1
            idx, p = uleb(data, p)
            if kind == 1 and name == "__wbindgen_externrefs":
                externref_export_idx = idx
    i = end

if externref_export_idx is not None:
    et = tables[externref_export_idx]
    if et != 0x6f:
        sys.exit(
            f"ERROR: __wbindgen_externrefs exports table[{externref_export_idx}] with type {hex(et)} "
            f"(expected 0x6f externref). Upgrade binaryen/wasm-opt!"
        )
    print(f"Verified __wbindgen_externrefs -> table[{externref_export_idx}] (externref)")
PY

echo "==> Copying Rune web Inter font faces..."
RUNE_FONT_DIR="$(cargo metadata --format-version 1 --filter-platform wasm32-unknown-unknown | python3 -c '
import json, os, sys
m = json.load(sys.stdin)
for p in m["packages"]:
    if p["name"] == "rune":
        d = os.path.join(os.path.dirname(p["manifest_path"]), "assets", "web")
        if os.path.isdir(d):
            print(d)
            sys.exit(0)
')"
if [[ -n "$RUNE_FONT_DIR" ]]; then
    for face in Inter-Regular.ttf Inter-Medium.ttf Inter-SemiBold.ttf; do
        [[ -f "$RUNE_FONT_DIR/$face" ]] && cp "$RUNE_FONT_DIR/$face" "$OUT_DIR/"
    done
fi

cp "$REPO_ROOT/shared/art/kube-kat/cat_guide.jpg" "$OUT_DIR/favicon.jpg"
WASM_HASH="$(python3 -c 'import hashlib,sys; print(hashlib.sha256(open(sys.argv[1],"rb").read()).hexdigest()[:10])' "$OUT_DIR/app_bg.wasm")"

echo "==> Writing papercraft index.html (cache-busted ?v=$WASM_HASH) and Cloudflare _headers..."
cat > "$OUT_DIR/index.html" <<HTML
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width,initial-scale=1,maximum-scale=1,user-scalable=no,viewport-fit=cover">
  <meta name="color-scheme" content="light dark">
  <link rel="icon" type="image/jpeg" href="./favicon.jpg">
  <title>Kube-Kats Field Manual — k8sec.dev</title>
  <script>
    // This app used to be "KCSA Field Manual" at kcsa.k8sec.dev. Visitors to the old
    // address are forwarded to kats.k8sec.dev and their study progress comes along.
    // (Unquoted heredoc: keep this block free of dollar signs and backticks.)
    (function () {
      var OLD_HOST = 'kcsa.k8sec.dev', NEW_ORIGIN = 'https://kats.k8sec.dev';
      var OLD_KEY = 'kcsa_field_manual_state_v1', NEW_KEY = 'kube_kats_state_v1', TAG = '#carry=';
      function pick(saved) {
        // Only progress and theme travel. AI provider settings and API keys never go into a URL,
        // and a crafted link can therefore never point the AI tutor at someone else's endpoint.
        if (!saved || typeof saved.progress !== 'object' || saved.progress === null) return null;
        var out = { progress: saved.progress };
        if (typeof saved.dark_mode === 'boolean') out.dark_mode = saved.dark_mode;
        return out;
      }
      try {
        if (location.hostname === OLD_HOST) {
          window.kkMoving = true;
          var carry = '';
          try {
            var kept = pick(JSON.parse(localStorage.getItem(NEW_KEY) || localStorage.getItem(OLD_KEY) || 'null'));
            if (kept) carry = TAG + encodeURIComponent(JSON.stringify(kept));
          } catch (e) {}
          location.replace(NEW_ORIGIN + location.pathname + location.search + carry);
          return;
        }
        if (location.hash.indexOf(TAG) === 0) {
          var incoming = null;
          try { incoming = pick(JSON.parse(decodeURIComponent(location.hash.slice(TAG.length)))); } catch (e) {}
          // Never overwrite progress that already exists at this address.
          if (incoming && !localStorage.getItem(NEW_KEY)) localStorage.setItem(NEW_KEY, JSON.stringify(incoming));
          history.replaceState(null, '', location.pathname + location.search);
        }
      } catch (e) {}
    })();
  </script>
  <style>
    :root {
      --paper: #efe0c2;
      --card: #f4ead6;
      --ink: #5a3a28;
      --muted: #7a5c46;
      --teal: #3f7673;
    }
    html, body {
      margin: 0;
      width: 100%;
      height: 100%;
      overflow: hidden;
      overscroll-behavior: none;
      touch-action: none;
      background: var(--paper);
      color: var(--ink);
      font-family: Georgia, "Times New Roman", serif;
    }
    #loader {
      position: fixed;
      inset: 0;
      display: flex;
      align-items: center;
      justify-content: center;
      padding: 24px;
      background: var(--paper);
      z-index: 10;
    }
    .card {
      max-width: 440px;
      padding: 28px 32px;
      background: var(--card);
      border: 1.5px solid #cbb692;
      border-radius: 12px;
      box-shadow: 0 4px 0 #d5c2a0, 0 12px 28px rgba(90, 58, 40, 0.14);
      text-align: center;
    }
    .badge {
      display: inline-block;
      padding: 4px 10px;
      border-radius: 6px;
      background: var(--teal);
      color: #f9f3e6;
      font: 600 11px/1.2 system-ui, -apple-system, sans-serif;
      letter-spacing: 0.1em;
      text-transform: uppercase;
      margin-bottom: 12px;
    }
    h1 {
      margin: 0 0 8px;
      font-size: 24px;
      font-weight: 700;
    }
    p {
      margin: 0;
      font-size: 14px;
      line-height: 1.5;
      color: var(--muted);
    }
    .err {
      color: #9b3022;
      font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
      font-size: 12px;
      margin-top: 12px;
      text-align: left;
      white-space: pre-wrap;
    }
  </style>
</head>
<body>
  <div id="loader">
    <div class="card">
      <div class="badge">k8sec.dev · Kubernetes Security Atlas</div>
      <h1>Kube-Kats Field Manual</h1>
      <p id="status">Unfolding 310 KCSA drills, diagrams &amp; Kube-Kat comics…</p>
      <div id="error" class="err" hidden></div>
    </div>
  </div>
  <script type="module">
    import init from './app.js?v=${WASM_HASH}';
    const status = document.getElementById('status');
    const errorEl = document.getElementById('error');
    const loader = document.getElementById('loader');
    if (window.kkMoving) {
      status.textContent = 'We moved to kats.k8sec.dev. Taking you there…';
    } else try {
      const hasWebGpu = Boolean(navigator.gpu);
      const canvas = document.createElement('canvas');
      const hasWebGl2 = Boolean(canvas.getContext('webgl2'));
      if (!hasWebGpu && !hasWebGl2) {
        throw new Error('This browser lacks WebGPU and WebGL2. Please use a modern Chrome, Edge, Safari, or Firefox, or install the native desktop app from https://github.com/ethanolivertroy/k8sec/releases.');
      }
      await init({ module_or_path: './app_bg.wasm?v=${WASM_HASH}' });
      loader.remove();
    } catch (err) {
      status.textContent = 'Could not start the GPU canvas in this browser.';
      errorEl.hidden = false;
      errorEl.textContent = String(err);
      console.error(err);
    }
  </script>
</body>
</html>
HTML

cat > "$OUT_DIR/_headers" <<'HEADERS'
/app_bg.wasm
  Cache-Control: public, max-age=300, must-revalidate

/app.js
  Cache-Control: public, max-age=300, must-revalidate

/*.ttf
  Cache-Control: public, max-age=31536000, immutable
HEADERS

python3 -c '
import gzip, pathlib, sys
p = pathlib.Path(sys.argv[1])
b = p.read_bytes()
print(f"WASM bundle: {len(b):,} bytes raw, {len(gzip.compress(b, mtime=0)):,} bytes gzip")
' "$OUT_DIR/app_bg.wasm"
echo "Done! Static web bundle ready at: $OUT_DIR"
