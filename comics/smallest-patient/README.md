# The Smallest Patient · Cell to Cluster (KCSA Edition)

A personal KCSA study manga for Ethan Troy built around one continuous overnight clinical shift (22:00–06:00) comparing a living human cell (**Pip**) side by side with a Kubernetes cluster (`pip-ward`).

## Coverage

- **6 official KCSA domains** covering **all 43 Linux Foundation / CNCF competencies** (14% / 22% / 22% / 16% / 16% / 10%).
- **30 bespoke full-colour manga pages** including a dedicated **Cell vs. Cluster Anatomy Map** and Ethan’s University of Maryland **VDAC / Ceramide bilayer** chapter (*The Second Door*).
- **2-column Side-by-Side Cell ↔ Kubernetes tables** with explicit *"Where the analogy stops"* exam guardrails in every chapter.
- **50 weighted KCSA practice exam questions** (7 / 11 / 11 / 8 / 8 / 5) hitting every single competency at least once, paired with a separate Answer Key, weighted scorecard, clickable 43-topic Skills Index, and 55 primary sources.

## Download & Social Preview Decks

- **Kobo Libra Colour (checked in):** [Colour `.fxl.kepub.epub`](books/smallest-patient-kcsa-colour.fxl.kepub.epub) · [Monochrome `.fxl.kepub.epub`](books/smallest-patient-kcsa-mono.fxl.kepub.epub)
- **Social preview decks (checked in):** [14-slide LinkedIn Carousel PDF](social/Smallest-Patient-LinkedIn-Carousel.pdf) · [LinkedIn Caption](social/LinkedIn-Caption.txt) · [20-image X Contact Sheet](social/Smallest-Patient-Order.png) · [X Caption](social/X-Caption.txt) · [X Alt Text](social/X-Alt-Text.txt)

## Build & Verify

```bash
uv run comics/smallest-patient/build.py --cbz
uv run comics/smallest-patient/build_social.py --publish-tracked
cd comics/dist/smallest-patient && sha256sum --check SHA256SUMS
```

Full build outputs (Kobo EPUBs, interactive PDFs, CBZs, `Reading-companion.md`, `SOURCES.md`, and the 20-image X ZIP package) are written to the gitignored `comics/dist/smallest-patient/` directory.
