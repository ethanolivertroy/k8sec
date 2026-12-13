# Kube-Kats Field Manual

> A visual, papercraft-styled study workbench for **Kubernetes security**, starting with the **Linux Foundation Kubernetes and Cloud Native Security Associate (KCSA)** exam — powered by GPU-rendered Mermaid diagrams, hardened YAML diffs, an interactive Architecture Atlas, Kube-Kat manga comics, and an optional BYO AI Tutor.

Live at [**kats.k8sec.dev**](https://kats.k8sec.dev). Formerly "KCSA Field Manual" at `kcsa.k8sec.dev`; KCSA is the first track, with CKS and more planned.

Part of the [**k8sec.dev**](../../README.md) monorepo. Built in Rust with [Rune](https://github.com/anomalyco/rune) for native macOS, Linux, Windows, and WebAssembly (WebGPU / WebGL2).

![Kube-Kats Field Manual — Daylight Study Path](docs/screenshots/learn.png)

---

## Highlights

- **367 KCSA Practice Questions** across all **6 official exam domains** and **44 blueprint subdomains**, weighted to match the real KCSA blueprint.
- **Visual Understanding on Every Single Question**:
  - **GPU-Rendered Mermaid Diagrams** showing the exact control-plane, admission, network, or supply-chain flow.
  - **Kube-Kat Manga 2-Panel Strips** mapped to every drill question so concepts stick (inspired by *Learn Kubernetes the Manga Way*).
  - **Hardened YAML Diffs & Deep Dives** linking directly into the 8-chapter **Architecture Atlas**.
- **Multiple Study Modes**:
  - **Field Path** — bite-sized subdomain lessons prioritizing unmastered concepts.
  - **Practice Lab** — custom domain & question-count sessions + Weak-Spot Drills.
  - **Realistic 60-Question Timed Exam** — 90-minute countdown, flagged-question review screen, and domain-by-domain score breakdown.
  - **Comics & Memes Gallery** — browse all 10 custom Kube-Kat security strips in full view.
- **Daylight Cardstock & Midnight Blueprint Themes** — warm papercraft light mode and crisp navy-blueprint dark mode.
- **Optional BYO AI Tutor** — connect OpenAI, Anthropic Claude, Google Gemini, or local **Ollama** right inside any question for interactive follow-ups and custom Mermaid explanations.
- **100% Local Persistence** — mastery stats, streaks, theme preference, and AI settings stay on your machine (or browser `localStorage` on web).

| Drill + Kube-Kat Comic | Midnight Blueprint Mode |
| --- | --- |
| ![Drill with Kube-Kat Comic](docs/screenshots/drill-comic.png) | ![Midnight Blueprint Theme](docs/screenshots/night.png) |

| Architecture Atlas | Kube-Kat Comics Gallery |
| --- | --- |
| ![Architecture Atlas](docs/screenshots/atlas.png) | ![Comics Gallery](docs/screenshots/comics.png) |

---

## Install & Run

### 1. macOS `.dmg` (Recommended for Mac)

Download the latest `Kube-Kats-Field-Manual-*-macos-arm64.dmg` (Apple Silicon) or `macos-x64.dmg` (Intel) from [**GitHub Releases**](https://github.com/ethanolivertroy/k8sec/releases), open it, and drag **Kube-Kats Field Manual** into **Applications**.

> **Note on unsigned community builds:** If macOS Gatekeeper warns that the app is from an unidentified developer, right-click the app and choose **Open**, or run:
> ```sh
> xattr -dr com.apple.quarantine "/Applications/Kube-Kats Field Manual.app"
> ```

### 2. One-Line Installer (macOS & Linux)

```sh
curl -fsSL https://raw.githubusercontent.com/ethanolivertroy/k8sec/main/apps/kube-kats/scripts/install.sh | sh
```

### 3. Homebrew Cask (macOS)

Once the `ethanolivertroy/homebrew-tap` repository is published:

```sh
brew tap ethanolivertroy/tap
brew install --cask kube-kats

# Later, upgrade with:
brew upgrade --cask kube-kats
```

Every `kube-kats/v*` release workflow renders `Casks/kube-kats.rb` from `CHECKSUMS.txt` via [`scripts/render-homebrew-cask.sh`](scripts/render-homebrew-cask.sh) (template in [`packaging/homebrew/kube-kats.rb`](packaging/homebrew/kube-kats.rb)) and pushes it to `ethanolivertroy/homebrew-tap` when the `HOMEBREW_TAP_TOKEN` repository secret is set.

### 4. Windows

Download `Kube-Kats-Field-Manual-*-windows-x64.zip` from [**GitHub Releases**](https://github.com/ethanolivertroy/k8sec/releases), unzip, and run `kube-kats.exe`.

### Keeping Desktop Installs Up to Date

Desktop builds automatically check GitHub Releases for newer `kube-kats/v*` versions on launch and show an in-app update banner (you can also check manually under **AI Tutor → Desktop App & Updates**):

- **One-click in-app self-update**: Downloads the matching platform archive (`.tar.gz` on macOS/Linux, `.zip` on Windows), verifies its SHA-256 hash against the release's `CHECKSUMS.txt`, swaps the `.app` bundle or binary safely in place, and lets you restart immediately.
- **Progress stays safe**: Study progress, theme preference, and AI settings live in your OS config folder (`~/Library/Application Support/kube-kats`, `~/.config/kube-kats`, or `%APPDATA%\kube-kats`), never inside the app bundle.
- **Disable automatic startup checks**: Set `KUBE_KATS_NO_UPDATE_CHECK=1` in your environment.

### 5. Run in Browser (WebAssembly / Cloudflare Workers — `kats.k8sec.dev`)

```sh
# Prerequisites (requires rustup)
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked  # match root Cargo.lock

# Build static bundle into apps/kube-kats/dist/web/
./apps/kube-kats/scripts/build-web.sh

# Preview locally
cd apps/kube-kats
npx wrangler dev
```

`kats.k8sec.dev` deploys itself: Cloudflare Workers Builds is connected to this repo and, on every push to `main` that touches `apps/kube-kats`, `shared` or the workspace `Cargo` files, runs `bash scripts/cloudflare-build.sh` followed by `npx wrangler deploy` from `apps/kube-kats`. The build script installs the Rust toolchain, the matching `wasm-bindgen` CLI and Binaryen 133 before calling `build-web.sh`.

### 6. Build From Source (Native)

From the monorepo root:

```sh
# Run directly
cargo run --release -p kube-kats

# Run test suite (all 367 questions, comics & Mermaid diagrams)
cargo test -p kube-kats

# Build a macOS .app + .dmg locally (add --install to copy to ~/Applications)
./apps/kube-kats/scripts/package-macos.sh --install
```

---

## Keyboard Shortcuts (In Drills & Exams)

| Key | Action |
| --- | --- |
| `1` – `5` | Select answer choice A–E |
| `Enter` | Check answer / Advance to next question |
| `C` | Toggle Kube-Kat Comic strip zoom |
| `D` | Zoom the Mermaid architecture diagram |
| `F` | Flag / unflag question for review |
| `Esc` | Close zoom modal |

---

## BYO AI Tutor Setup

Open **AI Tutor** from the top bar, or export an environment variable before launching the desktop app:

- **Anthropic Claude**: `export ANTHROPIC_API_KEY=...`
- **OpenAI**: `export OPENAI_API_KEY=...`
- **Google Gemini**: `export GEMINI_API_KEY=...`
- **Ollama (Free & Local)**: Select **Ollama (Local)** in AI Settings (defaults to `http://localhost:11434/v1/chat/completions`, no API key required).

---

## Expanding Questions & Comics

Shared question banks and Kube-Kat comics live in [`shared/`](../../shared/README.md) so future apps can reuse them:
- Questions: [`shared/datasets/kcsa/questions.json`](../../shared/datasets/kcsa/questions.json)
- Comics & mascots: [`shared/art/kube-kat/`](../../shared/art/kube-kat/) (mapped in [`src/memes.rs`](src/memes.rs) and [`src/art.rs`](src/art.rs))
- Verify after any edits with `cargo test -p kube-kats`.
