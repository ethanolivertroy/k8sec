# KCSA Manga Style Guide

Visual bible for **Learn KCSA Security: The Manga Way** — inspired by classic Japanese indie tech dojinshi / zines (pastel sky-blue wavy-framed covers paired with crisp black-and-white halftone manga interiors and technical reference columns).

---

## 1. Cast & Character Design

### Kube-Kat (The Security Mentor)
- **Origin:** Adapted from `k8sec`'s mascot (`shared/art/kube-kat/cat_guide.png`) into ultra-clean, high-expressiveness B&W indie manga linework.
- **Silhouette:** Round, chubby white chibi cat standing ~knee-to-waist height next to Sora (or perched on a laptop/whiteboard).
- **Signature features:**
  - Pure white body with clean, slightly playful black ink outline
  - Tiny solid black dot eyes, cute `:3` or open `v` cat mouth, 3 short whiskers per cheek
  - Small stubby paws, short rounded tail
  - **Teal/dark-toned security officer peaked cap** with a tiny shield emblem (rendered in dark halftone/screentone grey on B&W pages, muted teal `#3E7C7B` + gold badge `#E3B448` on color covers)
  - Optional mini shield prop when demonstrating defense layers
- **Personality:** Enthusiastic, theatrical, slightly mischievous mentor who bursts through windows/terminals (`RATTLE!!`, `DOOOM!`) whenever someone commits a security sin, yet genuinely celebrates every hardened manifest.

### Sora (The Engineer Learner)
- **Origin:** Original human protagonist for `k8sec` comics.
- **Silhouette:** Relatable junior-to-mid DevOps/platform engineer in light chibi-manga proportions (~3.5–4 heads tall).
- **Signature features:**
  - Messy short-to-chin-length dark hair (shaded with ink highlights) and thin round glasses
  - Cozy crewneck hoodie/sweater shaded with **Ben-Day halftone screentone dots**
  - Laptop with a cute miniature Kubernetes wheel/shield sticker on the lid
- **Personality:** Eager, sharp, occasionally overconfident (`:latest` in prod!), hilariously dramatic when paged at 2 AM, and ecstatic (`CLICK CLACK!`) when security concepts click.

### Recurring Personified Security Metaphors
- **Container Cubes:** Tiny cute square boxes with simple faces (smiling when non-root/distroless, sweating when bloated or running as `root`).
- **Pod Capsules:** Little rounded capsules or spacecraft carrying 1–2 Container Cubes.
- **The Cluster Gremlin (Attacker):** A goofy, mischievous masked shadow-imp in a beanie/bandana trying to sneak past open Cloud walls, reach EC2 instance metadata, or pry open `root` containers — always thwarted with slapstick `BONK!` / `CLANG!` energy.

---

## 2. Page Format & Visual Grammar

### Canvas & Orientation
- **Orientation:** Portrait (`3:4` page ratio, e.g., `1200×1600` px or `1536×2048` px normalized during build).
- **Reading Direction:** Left-to-right, top-to-bottom (English tech manga convention).

### Front & Back Covers (Full Color)
- **Palette:** Pastel sky-blue background (`#B8DFF8`), crisp white hand-drawn wavy inner frame border, warm sunny yellow (`#FFE066`) subtitle & scalloped speech bubble, subtle yellow Ben-Day halftone dots in the bottom 2-panel teaser strip.
- **Title Treatment:** Large bold white rounded sans-serif with dark ink outline (`Learn KCSA Security`) paired with bright yellow outlined subtitle (`the Manga Way`) and an Issue pill badge.
- **Back Cover:** Matching sky-blue frame with a white dotted rounded box, cat-head bullet points (`Recommended for engineers who...`), the issue roadmap with domain weights, and playful Kube-Kat doodles.

### Interior Manga Pages (Monochrome Black & White)
- **Color Palette:** Strictly **black ink, pure white, flat neutral grey, and crisp Ben-Day halftone screentone dot patterns**. No stray color tints inside B&W chapters!
- **Top Page Header:** Clean, centered uppercase sans-serif topic banner at the top margin (e.g., `THE 4C'S OF CLOUD NATIVE SECURITY`).
- **Panel Layout:** 4 to 5 panels per page with crisp, thick uniform black rectangular borders, generous white gutters/margins, and occasional diagonal split or dramatic black-background impact panel with radial focus/speedlines.
- **Speech Bubbles & SFX:**
  - Smooth white oval bubbles for normal dialogue, jagged spiky bubbles for shock/alerts, scalloped cloud bubbles for thoughts or big takeaways.
  - Clean uppercase hand-lettered/comic sans-serif lettering; **bold** key security terms (`CLOUD`, `CLUSTER`, `CONTAINER`, `CODE`).
  - Dynamic hand-lettered SFX: `CLICK CLACK!`, `RATTLE!!`, `DOOOM!`, `CLANG!`, `BONK!`, `WHOOOSH!`.
- **Technical Inserts:** Dark monospace terminal boxes and light-grey YAML manifest callouts embedded directly into panels, annotated with hand-drawn arrows, circles, and Kube-Kat pointers.

### Security columns

- Frame the pages with a dashed line and a halftone header. Reuse an expression from the character sheet. Leave white space between cases.
- Keep questions on one page and explanations after the page turn. Include a reference for each answer. The pilot has six original cases and a field notes page between the questions and answers.
- Typeset exact values, YAML and answer keys from editable sources. Check line breaks, indentation and terminology in the final PNG and exported books. See [the column renderer](../../tools/render_security_column.py).

## 3. Technical review

Check the [pilot evidence](issue-01-four-cs/fact-check.md) and [question review](../../docs/research/kcsa-security-review.md) before reusing a claim. Link current primary documentation when adding new material.

1. **The 4Cs.** Show how Cloud, Cluster, Container and Code interact. A second control can limit harm while a flaw in the first still needs fixing.
2. **Linux security contexts.** Both Pod and container settings can specify `runAsNonRoot`, `runAsUser` and `seccompProfile`. Container values take precedence where they overlap. Set `readOnlyRootFilesystem`, `allowPrivilegeEscalation` and `capabilities` on individual containers.
3. **Image evidence.** A digest identifies content. Check signatures against the expected key or identity and issuer. Verify trusted provenance for build details. Restrict registry writers and protect release tags separately.
4. **Assumptions.** Name the provider, enforcement mode, network implementation or version when the answer depends on them. Separate an alert from proof of compromise.
5. **Exam scope.** Use official domain percentages as weights only. Say which topics the story teaches and describe original exercises as practice.
