# Tools & Experiments

Home for standalone **k8sec.dev** CLIs, Kubernetes security scanners, CKS/KCSA terminal drills, and fun utilities.

## Adding a New Tool

- **Rust tool**: Create `tools/<tool-name>/Cargo.toml` and add `"tools/<tool-name>"` to `members` in the root [`Cargo.toml`](../Cargo.toml).
- **Go / TypeScript / Python tool**: Create `tools/<tool-name>/` with its own manifest (`go.mod`, `package.json`, or `pyproject.toml`) and add a path-filtered job in [`.github/workflows/ci.yml`](../.github/workflows/ci.yml).
- **Independent releases**: Give each publishable tool its own release workflow triggered on `<tool-name>/v*` tags.
