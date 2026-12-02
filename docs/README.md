# k8sec.dev Docs & Conventions

## Domain Map

| Hostname | Purpose | Source Path |
| --- | --- | --- |
| `k8sec.dev` | Main brand hub & project directory | `apps/site` *(planned)* |
| `kats.k8sec.dev` | Kube-Kats Field Manual (WebGPU/WebGL2) | `apps/kube-kats` |
| `kcsa.k8sec.dev` | Former address; forwards to `kats.k8sec.dev` | `apps/kube-kats` |

Kube-Kats Field Manual launched as "KCSA Field Manual". KCSA is now its first track; CKS and further Kubernetes security tracks are planned inside the same app.

## Versioning & Releases

- Each app or tool uses independent prefixed tags: `<project-slug>/v<semver>` (for example `kube-kats/v0.2.0`).
- CI in `.github/workflows/ci.yml` uses `paths:` filters so edits to one app don't block or rebuild unrelated projects.
- Shared datasets and artwork live in `shared/` so desktop apps, web apps, and CLI tools stay in sync.
