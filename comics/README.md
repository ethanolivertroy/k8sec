# k8sec Comics

**[Read the 12-page KCSA pilot](kcsa/issue-01-four-cs/README.md)** · [Series roadmap](kcsa/README.md) · [Fact check](kcsa/issue-01-four-cs/fact-check.md)

Kube-Kat and Sora investigate a production alert in *The 4Cs of Cloud Native Security*. The story ends with six practice questions, a Linux Pod example and explanations. The HTML reader lets you answer each question and check its source. Reading and practice work offline. The source links need internet access.

## Build the reader and books

Use Python 3.10+ and Pillow 10+ from the repository root. The artwork and typeset pages are included.

```sh
python3 tools/build_comics.py
```

With [uv](https://docs.astral.sh/uv/), you can also run `uv run --with 'pillow>=10' tools/build_comics.py`.

Open `comics/dist/index.html` for the shelf. The issue folder under `comics/dist/kcsa/issue-01-four-cs/` contains the reader, its pages, a PDF, a fixed-layout EPUB 3 and a CBZ with ComicInfo metadata. Copy the whole folder to move the reader. Each ebook is self-contained. Generated files stay out of Git.

Use **1** for single pages, **2** for spreads, **3** to scroll, **D** to switch themes and arrow keys to turn pages. **Quiz** opens the practice questions without losing your place.

## Update the study pages

Edit [quiz.json](kcsa/issue-01-four-cs/quiz.json) for the questions, choices, answers and citations, or [pod.yaml](kcsa/issue-01-four-cs/pod.yaml) for the illustrative Linux Pod. The printed quiz and HTML use the same quiz file. Regenerate the printed pages before building after any changes to those sources.

```sh
python3 tools/render_security_column.py
python3 tools/build_comics.py
```

The optional typesetter uses the Linux font paths in [render_security_column.py](../tools/render_security_column.py). Debian packages are `fonts-quicksand`, `fonts-lato`, `fonts-freefont-ttf` and `fonts-dejavu-core`. Adjust the paths on other systems. Inspect pages 9–11 after editing and check the [source notes](kcsa/issue-01-four-cs/fact-check.md) before publishing.

## Add an issue

1. Create a directory at `comics/<series>/<issue>/` and use the [pilot manifest](kcsa/issue-01-four-cs/issue.json) as a template. Omit the optional `quiz` field if there is no interactive quiz.
2. Number pages consecutively from 1. Include the portrait PNGs, a script and evidence for technical claims. The [KCSA style guide](kcsa/STYLE_GUIDE.md) describes the covers, panels and study pages.
3. Build from the repository root and check the shelf, reader, page order and downloads.
