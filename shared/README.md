# Shared Assets & Datasets

Reusable content shared across **k8sec.dev** apps, tools, and web properties.

## Structure

- [`art/kube-cat/`](art/kube-cat/) — Custom papercraft-manga Kube-Cat mascot portraits (`cat_guide.png`, `cat_panic.png`, `cat_victory.png`) and 10 two-panel Kubernetes security comic strips (`comic_*.png`).
- [`datasets/kcsa/`](datasets/kcsa/) — The enriched 310-question KCSA study bank (`questions.json`) with Mermaid architecture diagrams, hardened YAML diffs, key takeaways, and Atlas chapter links, plus `build_question_bank.mjs`.

## Contributing Content

- **Adding questions**: Update `datasets/kcsa/questions.json` (or regenerate via `node shared/datasets/kcsa/build_question_bank.mjs`) and run `cargo test --workspace` to verify every Mermaid diagram and comic mapping compiles cleanly.
- **Adding Kube-Cat strips**: Drop new PNGs into `art/kube-cat/` and register them in whichever apps consume them (e.g., `apps/kcsa-field-manual/src/art.rs` and `src/memes.rs`).
