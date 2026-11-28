# KCSA Field Manual

> A visual, papercraft-styled study workbench for the **Linux Foundation Kubernetes and Cloud Native Security Associate (KCSA)** exam — powered by GPU-rendered Mermaid diagrams, hardened YAML diffs, an interactive Architecture Atlas, Kube-Cat manga comics, and an optional BYO AI Tutor.

Built in Rust with [Rune](https://github.com/anomalyco/rune) for native macOS, Linux, Windows, and WebAssembly (WebGPU / WebGL2).

![KCSA Field Manual — Daylight Study Path](docs/screenshots/learn.png)

---

## Highlights

- **310 KCSA Practice Questions** across all **6 official exam domains** and **47 subdomains**, weighted to match the real KCSA blueprint.
- **Visual Understanding on Every Single Question**:
  - **GPU-Rendered Mermaid Diagrams** showing the exact control-plane, admission, network, or supply-chain flow.
  - **Kube-Cat Manga 2-Panel Strips** mapped to every drill question so concepts stick (inspired by *Learn Kubernetes the Manga Way*).
  - **Hardened YAML Diffs & Deep Dives** linking directly into the 8-chapter **Architecture Atlas**.
- **Multiple Study Modes**:
  - **Field Path** — bite-sized subdomain lessons prioritizing unmastered concepts.
  - **Practice Lab** — custom domain & question-count sessions + Weak-Spot Drills.
  - **Realistic 60-Question Timed Exam** — 90-minute countdown, flagged-question review screen, and domain-by-domain score breakdown.
  - **Comics & Memes Gallery** — browse all 10 custom Kube-Cat security strips in full view.
- **Daylight Cardstock & Midnight Blueprint Themes** — warm papercraft light mode and crisp navy-blueprint dark mode.
- **Optional BYO AI Tutor** — connect OpenAI, Anthropic Claude, Google Gemini, or local **Ollama** right inside any question for interactive follow-ups and custom Mermaid explanations.
- **100% Local Persistence** — mastery stats, streaks, theme preference, and AI settings stay on your machine (or browser `localStorage` on web).

| Drill + Kube-Cat Comic | Midnight Blueprint Mode |
| --- | --- |
| ![Drill with Kube-Cat Comic](docs/screenshots/drill-comic.png) | ![Midnight Blueprint Theme](docs/screenshots/night.png) |

| Architecture Atlas | Kube-Cat Comics Gallery |
| --- | --- |
| ![Architecture Atlas](docs/screenshots/atlas.png) | ![Comics Gallery](docs/screenshots/comics.png) |

---

## Install & Run

### 1. macOS `.dmg` (Recommended for Mac)

Download the latest `KCSA-Field-Manual-*-macos-arm64.dmg` (Apple Silicon) or `macos-x64.dmg` (Intel) from [**GitHub Releases**](https://github.com/ethanolivertroy/k8s-security-kcsa/releases), open it, and drag **KCSA Field Manual** into **Applications**.

> **Note on unsigned community builds:** If macOS Gatekeeper warns that the app is from an unidentified developer, right-click the app and choose **Open**, or run:
> ```sh
> xattr -dr com.apple.quarantine "/Applications/KCSA Field Manual.app"
> ```

### 2. One-Line Installer (macOS & Linux)

```sh
curl -fsSL https://raw.githubusercontent.com/ethanolivertroy/k8s-security-kcsa/main/scripts/install.sh | sh
```

### 3. Homebrew Cask (macOS)

Once a tap is published (template included in [packaging/homebrew/kcsa-field-manual.rb](packaging/homebrew/kcsa-field-manual.rb)):

```sh
brew tap ethanolivertroy/tap
brew install --cask kcsa-field-manual
```

### 4. Windows

Download `KCSA-Field-Manual-*-windows-x64.zip` from [**GitHub Releases**](https://github.com/ethanolivertroy/k8s-security-kcsa/releases), unzip, and run `kcsa-workbench.exe`.

### 5. Run in Browser (WebAssembly / Cloudflare Workers)

You can compile and host the full app as a zero-install WebGPU / WebGL2 web app on Cloudflare Workers Static Assets:

```sh
# Prerequisites (requires rustup)
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked  # match Cargo.lock

# Build static bundle into dist/web/
./scripts/build-web.sh

# Preview locally or deploy to Cloudflare Workers
npx wrangler dev
npx wrangler deploy
```

### 6. Build From Source (Native)

```sh
git clone https://github.com/ethanolivertroy/k8s-security-kcsa.git
cd k8s-security-kcsa

# Run directly
cargo run --release

# Or build a signed/ad-hoc macOS .app + .dmg locally
./scripts/package-macos.sh
# Add --install to also copy into ~/Applications
./scripts/package-macos.sh --install
```

---

## Keyboard Shortcuts (In Drills & Exams)

| Key | Action |
| --- | --- |
| `1` – `5` | Select answer choice A–E |
| `Enter` | Check answer / Advance to next question |
| `C` | Toggle Kube-Cat Comic strip zoom |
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

## Expanding the Question Bank & Comics

Contributions of new KCSA / Kubernetes security questions, diagrams, and comics are welcome!

1. **Question Bank**: Questions live in [`data/questions.json`](data/questions.json) (generated/enriched via [`scripts/build_question_bank.mjs`](scripts/build_question_bank.mjs)). Each entry includes `domain`, `subdomain`, `question`, `options`, `correct_answers`, `explanation`, `diagram_mermaid`, `yaml_fix`, and `atlas_chapter_id`.
2. **Comics & Art**: Add PNG artwork under [`assets/art/`](assets/art/) and register its topic mapping in [`src/memes.rs`](src/memes.rs) and [`src/art.rs`](src/art.rs).
3. **Verify Everything**: Run `cargo test` to validate that every question, comic mapping, Mermaid diagram, and Architecture Atlas chapter renders cleanly in both Daylight and Midnight themes:

```sh
cargo test
```

---

## Cutting a Release

Tagging a release automatically triggers [`.github/workflows/release.yml`](.github/workflows/release.yml) to build macOS (arm64 + x64 `.dmg`/`.tar.gz`), Linux x64, Windows x64, and the WebAssembly bundle (plus auto-deploying to Cloudflare Workers if `CLOUDFLARE_API_TOKEN` is set in repository secrets):

```sh
git tag v0.1.0
git push origin v0.1.0
```

## License

MIT
