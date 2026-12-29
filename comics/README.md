# k8sec Comics

Two complete, fact-checked KCSA study manga series for Kobo e-readers, PDF, and CBZ:

- **[The Smallest Patient · Cell to Cluster](smallest-patient/README.md):** 114-page KCSA study manga comparing a living human cell side by side with a Kubernetes cluster across all 6 domains, 43 competencies, and 50 weighted practice questions. Download [colour](smallest-patient/books/smallest-patient-kcsa-colour.fxl.kepub.epub) or [black and white](smallest-patient/books/smallest-patient-kcsa-mono.fxl.kepub.epub) for Kobo, or grab the [social preview decks](smallest-patient/social/).
- **[Flight 43 · A KCSA Memory Palace](kcsa/README.md):** Follows Sora and Kube-Kat through six airport security mysteries. Read on GitHub, use the offline reader, or take the entire 168-page book on a flight.

## Copy one book to a Kobo

1. Choose [colour](kcsa/books/flight-43-colour.fxl.kepub.epub) or [black and white](kcsa/books/flight-43-mono.fxl.kepub.epub). On GitHub, use **Download raw file**. Keep the full `.fxl.kepub.epub` filename.
2. Connect with a USB data cable, tap **Connect**, and copy the book onto the **KOBOeReader** drive. Eject before unplugging. [Kobo’s USB guide](https://help.kobo.com/hc/en-us/articles/360024775093-Add-non-protected-PDF-and-ePub-files-to-your-Kobo-eReader-using-your-computer) covers the transfer.
3. Open *Flight 43* in **My Books**. Test a page turn and a jump to the return flight before departure. The book, quizzes and answer keys work offline. The linked references on GitHub and in the HTML reader require an internet connection.

The [7-inch Libra Colour](https://ereader.kobo.com/en-us/products/kobo-libra-colour) uses a 1264 × 1680 display with 300 ppi black-and-white and 150 ppi colour rendering. Each portrait page fills a single viewport. Text has a light background and every colour cue also has a label, shape or position. The monochrome edition includes grayscale shading and the original pilot line art.

[Kobo’s fixed-layout guidance](https://github.com/kobolabs/epub-spec#sideloading-for-testing-purposes) uses this filename suffix to select the fixed-layout reader. Sideloaded titles in this mode can lose bookmarking, notes and cover thumbnails. For the standard EPUB reader, use a copy named `flight-43.epub`. [CBZ and PDF](https://help.kobo.com/hc/en-us/articles/360017763713-File-formats-your-Kobo-eReader-and-Kobo-Books-app-support) are also available from the build.

## Build from source

Use [uv](https://docs.astral.sh/uv/) and Python 3.10 or later. The typesetter reads system fonts. On Debian or Ubuntu install `fonts-lato`, `fonts-quicksand` and `fonts-dejavu-core`. Other platforms can set the paths in [the typesetter](../tools/render_security_column.py).

```sh
uv run tools/build_comics.py
uv run tools/check_comics.py
```

With a local environment, install Pillow, img2pdf, PyYAML and kubernetes-validate as specified in the two script headers, then run them with Python. The build writes to the ignored `comics/dist/` directory. The checks read the published books and GitHub guides from this checkout.

- Open `comics/dist/index.html` for the offline shelf. The complete editions are in `comics/dist/kcsa/flight-43/` and `comics/dist/kcsa/flight-43-mono/`. Each issue has its own pair of folders with an HTML reader, PDF, EPUB 3 and CBZ. Copy the whole shelf for offline HTML navigation. Each ebook stands alone.
- Use **1**, **2** or **3** for single, spread or scrolling views, **D** for the theme and the arrow keys to turn pages. The page selector jumps to an issue or exercise. **Quiz** scores the 50 mixed cases in the collection and the six local cases in an issue.
- To refresh the two checked-in ebooks and their generated GitHub reading editions, run `uv run tools/build_comics.py --publish` and repeat the checks. This only writes local files. Run EPUBCheck on the revised books before sharing them.

## Edit the series

The [route](kcsa/route.json) orders the six stops. In each issue, `issue.json` orders the illustrations, `study.json` holds the notes and memory walk, and `quiz.json` supplies both the printed quiz and the interactive one. [Return flight](kcsa/return-flight.json) uses the same case format with a stop number and objective. [References](kcsa/references.json) link technical notes to primary documentation.

The builder also discovers standalone `comics/<series>/<issue>/issue.json` manifests. Use the [pilot manifest](kcsa/issue-01-four-cs/issue.json) for the image list, omitting `study`, `postcard` and `quiz` for a simple comic. Number pages from 1. Follow the [style guide](kcsa/STYLE_GUIDE.md) and [technical review](kcsa/FACT_CHECK.md).
