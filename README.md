# k8sec.dev

> Visual, hands-on tools, study workbenches, and art for mastering Kubernetes security.

**k8sec** is a polyglot + Rust monorepo housing open-source Kubernetes security learning apps, visual atlases, CLI utilities, and shared datasets/art powering [**k8sec.dev**](https://k8sec.dev).

![Kube-Kats Field Manual — Daylight Study Path](apps/kube-kats/docs/screenshots/learn.png)

---

## Projects in This Monorepo

| Project | Path | Type | Status | Domain / Release |
| --- | --- | --- | --- | --- |
| **Kube-Kats Field Manual** | [`apps/kube-kats`](apps/kube-kats/README.md) | Native GPU Desktop + WebAssembly App (Rust / Rune) | Live (`v0.1.0`) | `kats.k8sec.dev` · `kube-kats/v*` |
| **k8sec Comics** | [The Smallest Patient · Cell to Cluster](comics/smallest-patient/README.md) & [Flight 43](comics/kcsa/README.md) | Two complete KCSA study manga series covering all 43 competencies with practice exams and source notes | Complete | [Smallest Patient Kobo](comics/smallest-patient/books/) · [Flight 43 Kobo](comics/kcsa/books/) · [Library](comics/README.md) |
| **Shared Datasets & Kube-Kat Art** | [`shared/`](shared/README.md) | Enriched KCSA JSON bank + Kube-Kat manga artwork | Active | Reused across apps & web |
| **Security Tools & Labs** | [`tools/`](tools/README.md) | Standalone CLIs, scanners, interactive drills & fun experiments | Ready for projects | Per-tool release tags |

---

## Repository Layout

```text
k8sec/
├── Cargo.toml                     # Root Rust workspace & shared [patch.crates-io] / profiles
├── Cargo.lock                     # Unified lockfile for all Rust workspace members
├── .github/workflows/
│   ├── ci.yml                     # Path-filtered PR & main CI
│   └── release-kube-kats.yml      # Independent per-app release pipeline
├── apps/
│   └── kube-kats/                 # Visual Kubernetes security study app (KCSA track: 310 drills, Mermaid, Atlas, Comics, AI Tutor)
├── comics/
│   └── kcsa/                      # "Learn KCSA Security: The Manga Way" (style guide, scripts, pages, HTML/PDF/EPUB/CBZ builds)
├── shared/
│   ├── art/kube-kat/              # Kube-Kat papercraft-manga panels & mascot portraits
│   └── datasets/kcsa/             # 310 enriched KCSA questions + build script
├── tools/                         # Future CLIs, cluster scanners, CKS labs & fun utilities
└── docs/                          # Monorepo conventions, domain map & roadmap
```

---

## Quick Start

### Run Kube-Kats Field Manual (Desktop)

```sh
# One-line macOS / Linux installer (from GitHub Releases)
curl -fsSL https://raw.githubusercontent.com/ethanolivertroy/k8sec/main/apps/kube-kats/scripts/install.sh | sh

# Or run from source
cargo run --release -p kube-kats

# Run all workspace tests (validates all 310 questions, comics & Mermaid diagrams)
cargo test --workspace
```

See [`apps/kube-kats/README.md`](apps/kube-kats/README.md) for macOS `.dmg`, Homebrew Cask, Windows, WebAssembly/Cloudflare Workers instructions, keyboard shortcuts, and BYO AI Tutor setup.

---

## Domain & Hosting Architecture (`k8sec.dev`)

- `k8sec.dev` — Brand hub & directory (planned)
- `kats.k8sec.dev` — Kube-Kats Field Manual WebGPU/WebGL2 app (Cloudflare Workers Static Assets)
- `kcsa.k8sec.dev` — Former address of the app (it launched as "KCSA Field Manual"); forwards to `kats.k8sec.dev` and carries saved progress across
- Kube-Kats is meant to cover Kubernetes security broadly. KCSA is the first track; CKS and further tracks are planned inside the same app.
- Other apps & tools get their own subdomain and independent release tags.

---

## Cutting Per-App Releases

Each app and tool releases independently using prefixed Git tags:

```sh
# Release Kube-Kats Field Manual
git tag -a kube-kats/v0.2.0 -m "Kube-Kats Field Manual v0.2.0"
git push origin kube-kats/v0.2.0
```

Tagging `kube-kats/v*` runs the test suite, builds macOS (arm64 + x64 `.dmg`/`.tar.gz`), Linux x64, Windows x64, and the WebAssembly bundle, and publishes a GitHub Release with `CHECKSUMS.txt`.

The website is separate from releases: Cloudflare Workers Builds deploys `kats.k8sec.dev` on every push to `main` that touches the app (see [`apps/kube-kats/scripts/cloudflare-build.sh`](apps/kube-kats/scripts/cloudflare-build.sh)).

## License

MIT
