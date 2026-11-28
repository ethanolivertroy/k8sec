# k8sec.dev

> Visual, hands-on tools, study workbenches, and art for mastering Kubernetes security.

**k8sec** is a polyglot + Rust monorepo housing open-source Kubernetes security learning apps, visual atlases, CLI utilities, and shared datasets/art powering [**k8sec.dev**](https://k8sec.dev).

![KCSA Field Manual — Daylight Study Path](apps/kcsa-field-manual/docs/screenshots/learn.png)

---

## Projects in This Monorepo

| Project | Path | Type | Status | Domain / Release |
| --- | --- | --- | --- | --- |
| **KCSA Field Manual** | [`apps/kcsa-field-manual`](apps/kcsa-field-manual/README.md) | Native GPU Desktop + WebAssembly App (Rust / Rune) | Live (`v0.1.0`) | `kcsa.k8sec.dev` · `kcsa-field-manual/v*` |
| **Shared Datasets & Kube-Cat Art** | [`shared/`](shared/README.md) | Enriched KCSA JSON bank + Kube-Cat manga artwork | Active | Reused across apps & web |
| **Security Tools & Labs** | [`tools/`](tools/README.md) | Standalone CLIs, scanners, interactive drills & fun experiments | Ready for projects | Per-tool release tags |

---

## Repository Layout

```text
k8sec/
├── Cargo.toml                     # Root Rust workspace & shared [patch.crates-io] / profiles
├── Cargo.lock                     # Unified lockfile for all Rust workspace members
├── .github/workflows/
│   ├── ci.yml                     # Path-filtered PR & main CI
│   └── release-kcsa-field-manual.yml  # Independent per-app release pipeline
├── apps/
│   └── kcsa-field-manual/         # Visual KCSA study app (310 drills, Mermaid, Atlas, Comics, AI Tutor)
├── shared/
│   ├── art/kube-cat/              # Kube-Cat papercraft-manga panels & mascot portraits
│   └── datasets/kcsa/             # 310 enriched KCSA questions + build script
├── tools/                         # Future CLIs, cluster scanners, CKS labs & fun utilities
└── docs/                          # Monorepo conventions, domain map & roadmap
```

---

## Quick Start

### Run KCSA Field Manual (Desktop)

```sh
# One-line macOS / Linux installer (from GitHub Releases)
curl -fsSL https://raw.githubusercontent.com/ethanolivertroy/k8sec/main/apps/kcsa-field-manual/scripts/install.sh | sh

# Or run from source
cargo run --release -p kcsa-workbench

# Run all workspace tests (validates all 310 questions, comics & Mermaid diagrams)
cargo test --workspace
```

See [`apps/kcsa-field-manual/README.md`](apps/kcsa-field-manual/README.md) for macOS `.dmg`, Homebrew Cask, Windows, WebAssembly/Cloudflare Workers instructions, keyboard shortcuts, and BYO AI Tutor setup.

---

## Domain & Hosting Architecture (`k8sec.dev`)

- `k8sec.dev` — Brand hub & directory (planned)
- `kcsa.k8sec.dev` — KCSA Field Manual WebGPU/WebGL2 app (Cloudflare Workers Static Assets)
- Future apps & tools get their own subdomain (`cks.k8sec.dev`, `comics.k8sec.dev`, etc.) and independent release tags.

---

## Cutting Per-App Releases

Each app and tool releases independently using prefixed Git tags:

```sh
# Release KCSA Field Manual
git tag -a kcsa-field-manual/v0.2.0 -m "KCSA Field Manual v0.2.0"
git push origin kcsa-field-manual/v0.2.0
```

Tagging `kcsa-field-manual/v*` runs the test suite, builds macOS (arm64 + x64 `.dmg`/`.tar.gz`), Linux x64, Windows x64, and the WebAssembly bundle, publishes a GitHub Release with `CHECKSUMS.txt`, and deploys to Cloudflare Workers when `CLOUDFLARE_API_TOKEN` is set.

## License

MIT
