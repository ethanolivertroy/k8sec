# Shared Assets & Datasets

Reusable content shared across **k8sec.dev** apps, tools, and web properties.

## Structure

- [`art/kube-cat/`](art/kube-cat/) — Custom papercraft-manga Kube-Cat mascot portraits (`cat_guide.png`, `cat_panic.png`, `cat_victory.png`) and 10 two-panel Kubernetes security comic strips (`comic_*.png`).
- [`datasets/kcsa/`](datasets/kcsa/) — The enriched 310-question KCSA study bank (`questions.json`) with Mermaid architecture diagrams, hardened YAML diffs, key takeaways, and Atlas chapter links, plus `build_question_bank.mjs`.
- Every live question includes named primary references in `sources`, displayed under **Official References** in the app's YAML Diff/deep-dive view. These references are preserved during regeneration.
- [`datasets/kcsa/question-candidates.json`](datasets/kcsa/question-candidates.json) — 84 additional practice questions with answers and learning objectives, kept separate from the app bank.

## Contributing Content

- **Adding questions**: Update `datasets/kcsa/questions.json` (or regenerate via `node shared/datasets/kcsa/build_question_bank.mjs`) and run `cargo test --workspace` to verify every Mermaid diagram and comic mapping compiles cleanly.
- **Preserving fact-check corrections**: `datasets/kcsa/question-corrections.json` stores reviewed field replacements for the original exports. The generator checks each original question and source ID before applying them. Keep this file in sync when revising a corrected live question; use `KCSA_OUTPUT_FILE` to verify regeneration without replacing the live bank. Evidence and review limits are recorded in [`docs/research/kcsa-security-review.md`](../docs/research/kcsa-security-review.md).
- **Adding Kube-Cat strips**: Drop new PNGs into `art/kube-cat/` and register them in whichever apps consume them (e.g., `apps/kcsa-field-manual/src/art.rs` and `src/memes.rs`).
