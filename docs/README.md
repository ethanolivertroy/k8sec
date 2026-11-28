# k8sec.dev Docs & Conventions

## Domain Map

| Hostname | Purpose | Source Path |
| --- | --- | --- |
| `k8sec.dev` | Main brand hub & project directory | `apps/site` *(planned)* |
| `kcsa.k8sec.dev` | KCSA Field Manual (WebGPU/WebGL2) | `apps/kcsa-field-manual` |
| `cks.k8sec.dev` | CKS hands-on security drills & labs *(planned)* | `apps/cks-lab` *(planned)* |

## Versioning & Releases

- Each app or tool uses independent prefixed tags: `<project-slug>/v<semver>` (for example `kcsa-field-manual/v0.2.0`).
- CI in `.github/workflows/ci.yml` uses `paths:` filters so edits to one app don't block or rebuild unrelated projects.
- Shared datasets and artwork live in `shared/` so desktop apps, web apps, and CLI tools stay in sync.
