#!/usr/bin/env python3
# /// script
# requires-python = ">=3.10"
# dependencies = ["pillow>=10", "img2pdf>=0.6.1"]
# ///
"""Build standalone comic readers, print PDFs, CBZs and fixed-layout Kobo books."""
from __future__ import annotations

import argparse
import html
import json
import shutil
import uuid
import zipfile
from pathlib import Path

from PIL import Image, ImageOps

import render_security_column as layout

REPO_ROOT = Path(__file__).resolve().parent.parent
COMICS_ROOT = REPO_ROOT / "comics"
DIST_ROOT = COMICS_ROOT / "dist"
TARGET_WIDTH, TARGET_HEIGHT = layout.W, layout.H
SIZE = TARGET_WIDTH, TARGET_HEIGHT
EDITIONS = {"colour": "Colour", "mono": "Black & white"}


def read(path):
    return json.loads(path.read_text(encoding="utf-8"))


def save_page(entry, folder, idx, mono):
    """Keep full-resolution JPEG masters intact. Use lossless PNG for typeset text."""
    if "built" in entry:
        src = entry["built"]
        path = folder / f"page-{idx:03}{src.suffix}"
        shutil.copyfile(src, path)
        return path
    if "image" in entry:
        image = entry.pop("image")
        path = folder / (f"page-{idx:03}.jpg" if entry["kind"] == "recall" else f"page-{idx:03}.png")
        if image.size != SIZE:
            raise ValueError(f"Bad layout dimensions on {entry['title']}")
        with image:
            if path.suffix == ".jpg":
                (image.convert("L") if mono else image).save(path, quality=92, optimize=True)
            else:
                (image.convert("L") if mono else image.quantize(256)).save(path)
        return path

    src = entry["src"]
    path = folder / f"page-{idx:03}.jpg"
    with Image.open(src) as im:
        if not mono and im.size == SIZE and im.mode == "RGB" and im.format == "JPEG":
            shutil.copyfile(src, path)
        else:
            mode = "L" if mono else "RGB"
            image = ImageOps.pad(im.convert(mode), SIZE, Image.Resampling.LANCZOS, color="white")
            image.save(path, quality=90, optimize=True, subsampling=2)
    return path


def build_pdf(page_paths: list[Path], out_pdf: Path) -> None:
    # img2pdf embeds the raster streams directly. A large book can be built without
    # decoding hundreds of pages at once or compressing the text as JPEG.
    import img2pdf

    with out_pdf.open("wb") as stream:
        img2pdf.convert(*map(str, page_paths), outputstream=stream,
                        layout_fun=img2pdf.get_fixed_dpi_layout_fun((150, 150)),
                        engine=img2pdf.Engine.internal, nodate=True)


def build_cbz(manifest: dict, page_paths: list[Path], out_cbz: Path) -> None:
    series = manifest["series"]
    issue = manifest["issue"]
    comic_info = f"""<?xml version="1.0" encoding="utf-8"?>
<ComicInfo xmlns:xsd="http://www.w3.org/2001/XMLSchema" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">
  <Title>{html.escape(issue["title"])}</Title>
  <Series>{html.escape(series["title"])}</Series>
  <Number>{issue["number"]}</Number>
  <Summary>{html.escape(issue.get("description", ""))}</Summary>
  <Writer>{html.escape(series.get("author", "k8sec.dev"))}</Writer>
  <PageCount>{len(page_paths)}</PageCount>
  <LanguageISO>en</LanguageISO>
  <Manga>No</Manga>
</ComicInfo>
"""
    with zipfile.ZipFile(out_cbz, "w", compression=zipfile.ZIP_DEFLATED) as zf:
        zf.writestr("ComicInfo.xml", comic_info.encode("utf-8"))
        for idx, p in enumerate(page_paths, start=1):
            zf.write(p, arcname=f"{idx:03}{p.suffix}")


def build_epub(manifest: dict, page_entries: list[dict], page_paths: list[Path], out_epub: Path) -> None:
    series = manifest["series"]
    issue = manifest["issue"]
    book_id = str(uuid.uuid5(uuid.NAMESPACE_URL, f"https://k8sec.dev/comics/{series['slug']}/{issue['slug']}/{issue['edition']}"))
    modified = manifest.get("modified", "2026-12-13T00:00:00Z")
    full_title = f"{issue['title']} · {EDITIONS[issue['edition']]}"

    container_xml = """<?xml version="1.0" encoding="UTF-8"?>
<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
  <rootfiles>
    <rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/>
  </rootfiles>
</container>
"""

    css = f"""html, body {{
  margin: 0;
  padding: 0;
  width: {TARGET_WIDTH}px;
  height: {TARGET_HEIGHT}px;
  background: #ffffff;
  overflow: hidden;
}}
svg {{
  display: block;
  width: 100%;
  height: 100%;
}}
"""

    manifest_items = [
        '    <item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/>',
        '    <item id="css" href="style.css" media-type="text/css"/>',
    ]
    spine_items = []
    nav_items = []
    page_xhtmls: list[tuple[str, str]] = []

    for idx, (entry, img_path) in enumerate(zip(page_entries, page_paths, strict=True), start=1):
        img_id = f"img-{idx:03}"
        xhtml_id = f"page-{idx:03}"
        img_href = f"images/page-{idx:03}{img_path.suffix}"
        xhtml_href = f"page-{idx:03}.xhtml"
        mime = "image/png" if img_path.suffix == ".png" else "image/jpeg"
        props = ' properties="cover-image"' if idx == 1 else ""
        manifest_items.append(f'    <item id="{img_id}" href="{img_href}" media-type="{mime}"{props}/>')
        manifest_items.append(
            f'    <item id="{xhtml_id}" href="{xhtml_href}" media-type="application/xhtml+xml" properties="svg"/>'
        )
        spine_items.append(f'    <itemref idref="{xhtml_id}"/>')
        page_title = html.escape(entry.get("title", f"Page {idx}"))
        alt = html.escape(entry.get("alt", entry["title"]))
        if entry.get("nav") or not issue.get("collected"):
            nav_title = html.escape(entry["nav"]) if issue.get("collected") else page_title
            nav_items.append(f'      <li><a href="{xhtml_href}">{idx}. {nav_title}</a></li>')

        xhtml = f"""<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE html>
<html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops" xml:lang="en">
<head>
  <meta charset="UTF-8"/>
  <title>{page_title}</title>
  <meta name="viewport" content="width={TARGET_WIDTH}, height={TARGET_HEIGHT}"/>
  <link rel="stylesheet" type="text/css" href="style.css"/>
</head>
<body>
  <svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink"
       viewBox="0 0 {TARGET_WIDTH} {TARGET_HEIGHT}" width="{TARGET_WIDTH}" height="{TARGET_HEIGHT}">
    <title>{page_title}</title>
    <desc>{alt}</desc>
    <image width="{TARGET_WIDTH}" height="{TARGET_HEIGHT}" xlink:href="{img_href}"/>
  </svg>
</body>
</html>
"""
        page_xhtmls.append((f"OEBPS/{xhtml_href}", xhtml))

    nav_xhtml = f"""<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE html>
<html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops" xml:lang="en">
<head>
  <meta charset="UTF-8"/>
  <title>{html.escape(full_title)}</title>
</head>
<body>
  <nav epub:type="toc" id="toc">
    <h1>{html.escape(full_title)}</h1>
    <ol>
{chr(10).join(nav_items)}
    </ol>
  </nav>
</body>
</html>
"""

    content_opf = f"""<?xml version="1.0" encoding="UTF-8"?>
<package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="bookid"
         prefix="rendition: http://www.idpf.org/vocab/rendition/#">
  <metadata xmlns:dc="http://purl.org/dc/elements/1.1/">
    <dc:identifier id="bookid">urn:uuid:{book_id}</dc:identifier>
    <dc:title>{html.escape(full_title)}</dc:title>
    <dc:creator>{html.escape(series.get("author", "k8sec.dev"))}</dc:creator>
    <dc:language>en</dc:language>
    <dc:description>{html.escape(issue.get("description", ""))}</dc:description>
    <meta property="dcterms:modified">{modified}</meta>
    <meta property="rendition:layout">pre-paginated</meta>
    <meta property="rendition:orientation">portrait</meta>
    <meta property="rendition:spread">none</meta>
  </metadata>
  <manifest>
{chr(10).join(manifest_items)}
  </manifest>
  <spine page-progression-direction="ltr">
{chr(10).join(spine_items)}
  </spine>
</package>
"""

    # Stable ZIP headers avoid churning the two checked-in flight editions.
    with zipfile.ZipFile(out_epub, "w") as zf:
        def add(name, payload, compression=zipfile.ZIP_DEFLATED):
            zf.writestr(zipfile.ZipInfo(name), payload, compress_type=compression)

        add("mimetype", "application/epub+zip", zipfile.ZIP_STORED)
        add("META-INF/container.xml", container_xml)
        add("OEBPS/content.opf", content_opf)
        add("OEBPS/nav.xhtml", nav_xhtml)
        add("OEBPS/style.css", css)
        for arcname, content in page_xhtmls:
            add(arcname, content)
        for idx, img_path in enumerate(page_paths, start=1):
            add(f"OEBPS/images/page-{idx:03}{img_path.suffix}", img_path.read_bytes(),
                zipfile.ZIP_STORED)


def quiz_dialog(cases: list[dict]) -> str:
    if not cases:
        return ""
    questions = []
    for i, case in enumerate(cases, 1):
        labels = []
        for letter, choice in zip("ABC", case["choices"], strict=True):
            labels.append(f'<label><input type="radio" name="q{i}" value="{letter}"> '
                          f'{letter}. {html.escape(choice)}</label>')
        if case["answer"] not in ("A", "B", "C") or not case["url"].startswith("https://"):
            raise ValueError(f"Invalid quiz answer or reference for case {i}")
        questions.append(f"""
    <fieldset data-answer="{case['answer']}">
      <legend>{i}. {html.escape(case['question'])}</legend>
      {''.join(labels)}
      <div aria-live="polite">
        <p hidden><strong></strong> {html.escape(case['explanation'])}
          <a target="_blank" rel="noopener noreferrer" href="{html.escape(case['url'])}">{html.escape(case['source'])}</a>
        </p>
      </div>
    </fieldset>""")
    return f"""
<dialog id="quiz" aria-labelledby="quiz-title">
  <form method="dialog">
    <div class="quiz-bar">
      <h2 id="quiz-title">Kube-Kat’s pop quiz</h2>
      <output id="score">0 / {len(cases)} answered</output>
      <button>Back to comic</button>
    </div>
    <p>Pick one answer per case to see the explanation. Source links open online.</p>
    {''.join(questions)}
    <button type="reset">Try again</button>
    <button>Back to comic</button>
  </form>
</dialog>
"""


def render_issue_reader_html(manifest: dict, page_entries: list[dict], slug_base: str, cases: list[dict]) -> str:
    series = manifest["series"]
    issue = manifest["issue"]
    mono = issue["edition"] == "mono"
    toggle_text = "Colour" if mono else "Black &amp; white"
    other_dir = issue["slug"] if mono else issue["slug"] + "-mono"
    pages_json = json.dumps(
        [
            {
                "number": idx,
                "src": f"pages/{entry['built'].name}",
                "alt": entry.get("alt", ""),
                "title": entry.get("title", f"Page {idx}"),
                "kind": entry.get("kind", "manga"),
            }
            for idx, entry in enumerate(page_entries, start=1)
        ],
        indent=2,
    ).replace("<", "\\u003c")
    quiz_button = f'<button id="btn-quiz" aria-haspopup="dialog">Quiz ({len(cases)})</button>' if cases else ""

    return f"""<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<title>{html.escape(series["title"])} — {html.escape(issue["title"])}</title>
<style>
  :root {{
    --bg: #f3f7fb;
    --surface: #ffffff;
    --ink: #1b222c;
    --muted: #5a6675;
    --accent: #3d8ac4;
    --sky: #b8dff8;
    --gold: #ffe066;
    --border: #d0dce8;
    --shadow: 0 10px 30px rgba(20, 35, 55, 0.12);
  }}
  body.dark {{
    --bg: #11161d;
    --surface: #1a222d;
    --ink: #ecf2f8;
    --muted: #98a8bc;
    --accent: #6cb8ef;
    --sky: #1e3346;
    --gold: #f0c94b;
    --border: #2c3847;
    --shadow: 0 12px 36px rgba(0, 0, 0, 0.45);
  }}
  * {{ box-sizing: border-box; }}
  body {{
    margin: 0;
    font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
    background: var(--bg);
    color: var(--ink);
    min-height: 100vh;
    display: flex;
    flex-direction: column;
  }}
  header {{
    position: sticky;
    top: 0;
    z-index: 20;
    background: var(--surface);
    border-bottom: 2px solid var(--border);
    padding: 10px 18px;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
  }}
  .brand {{
    display: flex;
    align-items: center;
    gap: 12px;
    min-width: 0;
  }}
  .back-link {{
    text-decoration: none;
    color: var(--ink);
    background: var(--sky);
    border: 1.5px solid var(--ink);
    border-radius: 999px;
    padding: 5px 12px;
    font-size: 13px;
    font-weight: 700;
    white-space: nowrap;
  }}
  .title-block h1 {{
    margin: 0;
    font-size: 16px;
    line-height: 1.2;
  }}
  .title-block p {{
    margin: 2px 0 0;
    font-size: 12px;
    color: var(--muted);
  }}
  .controls {{
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
  }}
  button, select, .dl-btn {{
    appearance: none;
    border: 1.5px solid var(--border);
    background: var(--surface);
    color: var(--ink);
    border-radius: 8px;
    padding: 6px 11px;
    font-size: 13px;
    font-weight: 600;
    cursor: pointer;
    text-decoration: none;
    transition: transform 0.08s ease, border-color 0.12s ease;
  }}
  button:hover, .dl-btn:hover {{
    border-color: var(--accent);
  }}
  button.active {{
    background: var(--sky);
    border-color: var(--ink);
    color: var(--ink);
  }}
  .dl-btn {{
    background: var(--gold);
    color: #1b222c;
    border-color: #1b222c;
  }}
  main {{
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    padding: 18px 16px 28px;
  }}
  .stage-wrap {{
    width: 100%;
    max-width: 1380px;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 14px;
  }}
  .nav-arrow {{
    font-size: 22px;
    padding: 14px 16px;
    border-radius: 12px;
    flex-shrink: 0;
  }}
  .stage {{
    display: flex;
    justify-content: center;
    align-items: flex-start;
    gap: 14px;
    max-width: 100%;
  }}
  .stage.scroll {{
    flex-direction: column;
    align-items: center;
    gap: 24px;
  }}
  .page-card {{
    background: #ffffff;
    border: 2.5px solid #1b222c;
    border-radius: 6px;
    box-shadow: var(--shadow);
    overflow: hidden;
    position: relative;
  }}
  .page-card img {{
    display: block;
    max-height: calc(100vh - 205px);
    width: auto;
    max-width: 100%;
  }}
  .stage.spread .page-card img {{
    max-width: min(44vw, 600px);
    max-height: calc(100vh - 205px);
  }}
  .stage.scroll .page-card img {{
    max-height: none;
    width: min(92vw, 860px);
  }}
  #page-picker {{ max-width: 13em; appearance: auto; }}
  .stage.scroll .page-card {{ scroll-margin-top: 13rem; }}
  .caption-bar {{
    margin-top: 12px;
    font-size: 14px;
    color: var(--muted);
    text-align: center;
    font-weight: 600;
  }}
  .thumbs {{
    margin-top: 18px;
    display: flex;
    gap: 10px;
    overflow-x: auto;
    max-width: 100%;
    padding: 8px 4px;
  }}
  .thumb {{
    border: 2px solid var(--border);
    border-radius: 6px;
    background: var(--surface);
    padding: 4px;
    cursor: pointer;
    text-align: center;
    flex: 0 0 auto;
    width: 78px;
  }}
  .thumb.active {{
    border-color: var(--accent);
    box-shadow: 0 0 0 2px var(--sky);
  }}
  .thumb img {{
    width: 100%;
    aspect-ratio: 3 / 4;
    object-fit: cover;
    display: block;
    border-radius: 3px;
  }}
  .thumb span {{
    display: block;
    font-size: 11px;
    margin-top: 4px;
    color: var(--muted);
    font-weight: 700;
  }}
  #quiz {{
    width: min(680px, 94vw);
    max-height: 85dvh;
    background: var(--surface);
    color: var(--ink);
    border: 2px solid var(--ink);
    border-radius: 12px;
    padding: 0 22px 22px;
    line-height: 1.5;
    overscroll-behavior: contain;
  }}
  #quiz::backdrop {{ background: rgba(15, 23, 38, .68); }}
  .quiz-bar {{
    position: sticky;
    top: 0;
    background: var(--surface);
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 8px;
    border-bottom: 2px dashed var(--border);
  }}
  .quiz-bar h2 {{ font-size: 19px; }}
  #quiz fieldset {{ border: 0; margin: 0 0 20px; padding: 0; min-width: 0; }}
  #quiz legend {{ font-weight: bold; margin-bottom: 6px; }}
  #quiz label {{ display: block; cursor: pointer; padding: 6px; border-radius: 6px; }}
  #quiz label:has(:checked) {{ background: var(--sky); }}
  #quiz strong {{ display: block; }}
  #quiz a {{ display: block; margin-top: 6px; color: var(--ink); }}
  @media (max-width: 760px) {{
    .nav-arrow {{ display: none; }}
    .stage.spread {{ flex-direction: column; }}
    .stage.spread .page-card img {{ max-width: 94vw; }}
  }}
</style>
</head>
<body>
<header>
  <div class="brand">
    <a class="back-link" href="../../index.html">&larr; Shelf</a>
    <div class="title-block">
      <h1>{html.escape(issue["title"])}</h1>
      <p>{html.escape(series["title"])} &bull; {html.escape(issue.get("domain", ""))} ({html.escape(issue.get("exam_weight", ""))})</p>
    </div>
  </div>
  <div class="controls">
    <button id="btn-single" class="active" title="Single page (1)">Single</button>
    <button id="btn-spread" title="2-page book spread (2)">Spread</button>
    <button id="btn-scroll" title="Vertical scroll (3)">Scroll</button>
    <button id="btn-theme" title="Toggle dark/paper mode (D)">Theme</button>
    <select id="page-picker" aria-label="Go to page"></select>
    {quiz_button}
    <a class="dl-btn" id="edition" href="../{other_dir}/index.html">{toggle_text}</a>
    <a class="dl-btn" href="{html.escape(slug_base)}.pdf" download>PDF</a>
    <a class="dl-btn" href="{html.escape(slug_base)}.epub"
       download="{html.escape(slug_base)}.fxl.kepub.epub">Kobo EPUB</a>
    <a class="dl-btn" href="{html.escape(slug_base)}.cbz" download>CBZ</a>
  </div>
</header>

<main>
  <div class="stage-wrap">
    <button id="btn-prev" class="nav-arrow" aria-label="Previous page">&lsaquo;</button>
    <div id="stage" class="stage single"></div>
    <button id="btn-next" class="nav-arrow" aria-label="Next page">&rsaquo;</button>
  </div>
  <div id="caption" class="caption-bar"></div>
  <div id="thumbs" class="thumbs"></div>
</main>
{quiz_dialog(cases)}

<script>
const PAGES = {pages_json};
let mode = "single"; // single | spread | scroll
const requested = Number(location.hash.slice(1));
let index = Number.isInteger(requested) && requested > 0 && requested <= PAGES.length
  ? requested - 1 : 0;
const picker = document.getElementById("page-picker");
const edition = document.getElementById("edition");

const stage = document.getElementById("stage");
const caption = document.getElementById("caption");
const thumbs = document.getElementById("thumbs");
const btnPrev = document.getElementById("btn-prev");
const btnNext = document.getElementById("btn-next");
const quiz = document.getElementById("quiz");
if (quiz) {{
  document.getElementById("btn-quiz").addEventListener("click", () => quiz.showModal());
  quiz.addEventListener("change", event => {{
    const row = event.target.closest("fieldset");
    const answer = row.dataset.answer;
    row.querySelector("strong").textContent = event.target.value === answer
      ? "Correct!" : "The answer is " + answer + ".";
    row.querySelector("p").hidden = false;
    const picked = [...quiz.querySelectorAll("input:checked")];
    const right = picked.filter(input => input.value === input.closest("fieldset").dataset.answer);
    quiz.querySelector("#score").textContent = right.length + " correct / " + picked.length + " answered";
  }});
  quiz.addEventListener("reset", () => {{
    quiz.querySelector("#score").textContent = "0 / {len(cases)} answered";
    quiz.querySelectorAll("fieldset p").forEach(p => p.hidden = true);
    quiz.querySelector("input").focus();
    quiz.scrollTop = 0;
  }});
}}

function buildSpreads() {{
  const spreads = [];
  const solo = new Set(["cover", "back-cover", "recall", "reveal"]);
  for (let i = 0; i < PAGES.length;) {{
    const left = PAGES[i], right = PAGES[i + 1];
    // Keep each memory prompt and the last quiz spread clear of the answer key.
    const pair = i > 0 && right && !solo.has(left.kind) && !solo.has(right.kind)
      && (left.kind === "quiz") === (right.kind === "quiz");
    spreads.push(pair ? [i, i + 1] : [i]);
    i += pair ? 2 : 1;
  }}
  return spreads;
}}
const SPREADS = buildSpreads();

function currentSpreadIdx() {{
  return Math.max(0, SPREADS.findIndex(pair => pair.includes(index)));
}}

function render() {{
  stage.className = "stage " + mode;
  stage.innerHTML = "";
  const isScroll = mode === "scroll";
  picker.selectedIndex = index;
  edition.hash = String(index + 1);
  btnPrev.style.visibility = isScroll ? "hidden" : "visible";
  btnNext.style.visibility = isScroll ? "hidden" : "visible";

  let visibleIndices = [];
  if (mode === "single") {{
    visibleIndices = [index];
  }} else if (mode === "spread") {{
    visibleIndices = SPREADS[currentSpreadIdx()] || [index];
  }} else {{
    visibleIndices = PAGES.map((_, i) => i);
  }}

  visibleIndices.forEach(i => {{
    const p = PAGES[i];
    const card = document.createElement("div");
    card.className = "page-card";
    const img = document.createElement("img");
    img.src = p.src;
    img.alt = "Page " + p.number + " · " + (p.alt || p.title);
    if (isScroll) {{
      img.loading = "lazy";
      img.style.aspectRatio = "{TARGET_WIDTH} / {TARGET_HEIGHT}";
    }}
    img.addEventListener("click", () => {{ if (mode !== "scroll") next(); }});
    card.appendChild(img);
    stage.appendChild(card);
  }});

  if (mode === "scroll") {{
    if (index) stage.children[index].scrollIntoView?.({{block: "start"}});
    caption.textContent = "All " + PAGES.length + " pages — scroll to read";
  }} else if (visibleIndices.length === 2) {{
    const a = PAGES[visibleIndices[0]], b = PAGES[visibleIndices[1]];
    caption.textContent = "Pages " + a.number + "–" + b.number + " of " + PAGES.length + " — " + a.title + " / " + b.title;
  }} else {{
    const p = PAGES[visibleIndices[0]];
    caption.textContent = "Page " + p.number + " of " + PAGES.length + " — " + p.title;
  }}

  document.querySelectorAll(".thumb").forEach((el, i) => {{
    el.classList.toggle("active", visibleIndices.includes(i));
  }});

  ["single", "spread", "scroll"].forEach(m => {{
    document.getElementById("btn-" + m).classList.toggle("active", mode === m);
  }});
}}

function prev() {{
  if (mode === "spread") {{
    const si = Math.max(0, currentSpreadIdx() - 1);
    index = SPREADS[si][0];
  }} else {{
    index = Math.max(0, index - 1);
  }}
  render();
}}

function next() {{
  if (mode === "spread") {{
    const si = Math.min(SPREADS.length - 1, currentSpreadIdx() + 1);
    index = SPREADS[si][0];
  }} else {{
    index = Math.min(PAGES.length - 1, index + 1);
  }}
  render();
}}

PAGES.forEach((p, i) => {{
  picker.add(new Option(p.number + " · " + p.title, String(i)));
  const t = document.createElement("button");
  t.className = "thumb";
  t.innerHTML = '<img loading="lazy" src="' + p.src + '" alt="Page ' + p.number + '"><span>P' + p.number + '</span>';
  t.addEventListener("click", () => {{
    index = i;
    if (mode === "scroll") mode = "single";
    render();
  }});
  thumbs.appendChild(t);
}});

picker.addEventListener("change", () => {{
  index = picker.selectedIndex;
  if (mode === "scroll") mode = "single";
  render();
}});
btnPrev.addEventListener("click", prev);
btnNext.addEventListener("click", next);
document.getElementById("btn-single").addEventListener("click", () => {{ mode = "single"; render(); }});
document.getElementById("btn-spread").addEventListener("click", () => {{ mode = "spread"; render(); }});
document.getElementById("btn-scroll").addEventListener("click", () => {{ mode = "scroll"; render(); }});
document.getElementById("btn-theme").addEventListener("click", () => document.body.classList.toggle("dark"));

window.addEventListener("keydown", e => {{
  if (quiz?.open || e.target === picker || (e.key === " " && e.target.closest("button, a"))) return;
  if (e.key === "ArrowRight" || e.key === " ") {{ e.preventDefault(); next(); }}
  else if (e.key === "ArrowLeft") {{ e.preventDefault(); prev(); }}
  else if (e.key === "1") {{ mode = "single"; render(); }}
  else if (e.key === "2") {{ mode = "spread"; render(); }}
  else if (e.key === "3") {{ mode = "scroll"; render(); }}
  else if (e.key.toLowerCase() === "d") {{ document.body.classList.toggle("dark"); }}
}});

render();
</script>
</body>
</html>
"""


def render_shelf_html(built_issues: list[dict]) -> str:
    cards = []
    for item in built_issues:
        m = item["manifest"]
        series = m["series"]
        issue = m["issue"]
        rel_dir = f"{series['slug']}/{issue['slug']}"
        mono_dir = rel_dir + "-mono"
        slug_base = issue["output_slug"]
        cards.append(
            f"""    <article class="card">
      <a class="cover-link" href="{rel_dir}/index.html">
        <img src="{rel_dir}/pages/{item['entries'][0]['built'].name}" alt="{html.escape(issue['title'])} cover">
      </a>
      <div class="card-body">
        <div class="pill">{html.escape(series['title'])} &bull; {html.escape(issue.get('exam_weight', ''))}</div>
        <h2><a href="{rel_dir}/index.html">{html.escape(issue['title'])}</a></h2>
        <p class="domain">{html.escape(issue.get('domain', ''))} &bull; {item['page_count']} pages</p>
        <p class="desc">{html.escape(issue.get('description', ''))}</p>
        <div class="actions">
          <a class="btn primary" href="{rel_dir}/index.html">Read Manga</a>
          <a class="btn" href="{rel_dir}/{slug_base}.pdf" download>PDF</a>
          <a class="btn" href="{rel_dir}/{slug_base}.epub" download="{slug_base}.fxl.kepub.epub">Colour EPUB</a>
          <a class="btn" href="{mono_dir}/{slug_base}-mono.epub" download="{slug_base}-mono.fxl.kepub.epub">B&amp;W EPUB</a>
          <a class="btn" href="{rel_dir}/{slug_base}.cbz" download>CBZ</a>
        </div>
      </div>
    </article>"""
        )

    return f"""<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<title>k8sec Comics — Kubernetes Security Manga Library</title>
<style>
  body {{
    margin: 0;
    font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
    background: #eef6fc;
    color: #1b222c;
  }}
  .hero {{
    background: #b8dff8;
    border-bottom: 3px solid #1b222c;
    padding: 36px 20px;
    text-align: center;
  }}
  .hero h1 {{
    margin: 0;
    font-size: 34px;
    letter-spacing: -0.02em;
  }}
  .hero p {{
    margin: 8px auto 0;
    max-width: 640px;
    font-size: 16px;
    color: #243647;
  }}
  .grid {{
    max-width: 1120px;
    margin: 32px auto;
    padding: 0 20px 48px;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(310px, 1fr));
    gap: 24px;
  }}
  .card {{
    background: #ffffff;
    border: 2.5px solid #1b222c;
    border-radius: 14px;
    overflow: hidden;
    box-shadow: 6px 6px 0 #1b222c;
    display: flex;
    flex-direction: column;
  }}
  .cover-link img {{
    width: 100%;
    aspect-ratio: 3 / 4;
    object-fit: cover;
    display: block;
    border-bottom: 2.5px solid #1b222c;
  }}
  .card-body {{
    padding: 16px;
    display: flex;
    flex-direction: column;
    flex: 1;
  }}
  .pill {{
    display: inline-block;
    align-self: flex-start;
    background: #ffe066;
    border: 1.5px solid #1b222c;
    border-radius: 999px;
    padding: 3px 10px;
    font-size: 12px;
    font-weight: 700;
    margin-bottom: 8px;
  }}
  .card-body h2 {{
    margin: 0 0 6px;
    font-size: 20px;
  }}
  .card-body h2 a {{
    color: inherit;
    text-decoration: none;
  }}
  .domain {{
    margin: 0 0 8px;
    font-size: 13px;
    font-weight: 700;
    color: #3d6b8e;
  }}
  .desc {{
    margin: 0 0 14px;
    font-size: 14px;
    line-height: 1.45;
    color: #3e4a59;
    flex: 1;
  }}
  .actions {{
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }}
  .btn {{
    text-decoration: none;
    color: #1b222c;
    background: #f5f9fc;
    border: 1.5px solid #1b222c;
    border-radius: 8px;
    padding: 7px 12px;
    font-size: 13px;
    font-weight: 700;
  }}
  .btn.primary {{
    background: #b8dff8;
  }}
</style>
</head>
<body>
  <section class="hero">
    <h1>k8sec Comics</h1>
    <p>Fly with Sora, Kube-Kat and one determined dumpling. Start with the complete book or choose a single stop. Both editions work offline.</p>
  </section>
  <main class="grid">
{chr(10).join(cards)}
  </main>
</body>
</html>
"""


def export(manifest, entries, cases, edition):
    """Package one reading order, shared by every format and the offline player."""
    mono = edition == "mono"
    issue = {**manifest["issue"], "edition": edition}
    book = {**manifest, "issue": issue}
    suffix = "-mono" if mono else ""
    target = DIST_ROOT / book["series"]["slug"] / (issue["slug"] + suffix)
    name = issue["output_slug"] + suffix
    pages = target / "pages"
    pages.mkdir(parents=True, exist_ok=True)
    order = []
    for i, entry in enumerate(entries, 1):
        path = save_page(entry, pages, i, mono)
        order.append({**entry, "number": i, "built": path})
    paths = [entry["built"] for entry in order]
    epub = target / f"{name}.epub"
    build_epub(book, order, paths, epub)
    build_cbz(book, paths, target / f"{name}.cbz")
    build_pdf(paths, target / f"{name}.pdf")
    reader = render_issue_reader_html(book, order, name, cases)
    (target / "index.html").write_text(reader, encoding="utf-8")
    print(f"{target.relative_to(REPO_ROOT)} · {len(paths)} pages · EPUB {epub.stat().st_size/2**20:.1f} MiB",
          flush=True)
    return {"manifest": book, "page_count": len(paths), "entries": order, "epub": epub}


def issue_pages(folder, manifest, cases, mono):
    for i, entry in enumerate(manifest["pages"], 1):
        if entry["number"] != i:
            raise ValueError(f"Unexpected page number at position {i} in {folder}")
        file = entry.get("mono_file", entry["file"]) if mono else entry["file"]
        yield {**entry, "src": folder / file}

    issue = manifest["issue"]
    if "study" in issue:
        n = issue["number"]
        stop = read(folder.parent / "route.json")["stops"][n - 1]
        if stop["slug"] != folder.name:
            raise ValueError(f"Stop {n} does not match {folder}")
        yield from layout.study_pages(n, stop, read(folder / issue["study"]), cases,
                                      folder / issue["postcard"])


def build_issue(path, edition):
    manifest = read(path)
    quiz = manifest["issue"].get("quiz")
    cases = read(path.parent / quiz) if quiz else []
    pages = issue_pages(path.parent, manifest, cases, edition == "mono")
    return export(manifest, pages, cases, edition)


def flight_pages(root, stops, chapters, cases):
    art = root / "art" / "flight"
    yield {"src": art / "cover.jpg", "kind": "cover", "title": "Flight 43", "nav": "Cover",
           "alt": "Sora, Kube-Kat and Bao board a seaplane for six stops in a KCSA memory palace."}
    yield {"src": art / "map.jpg", "kind": "map", "title": "Your memory palace", "nav": "Map",
           "alt": " · ".join(f"{s['place']} — {s['cue']}" for s in stops)}
    yield layout.welcome()
    starts = []
    back = 5  # The first four sheets are the cover, map, guide and contents.
    for chapter in chapters:
        starts.append(back)
        back += chapter["page_count"]
    yield layout.directory(stops, starts, back)
    for n, (stop, chapter) in enumerate(zip(stops, chapters, strict=True), 1):
        for i, page in enumerate(chapter["entries"]):
            title = f"{n:02} · {stop['place']}"
            nav = title if i == 0 else f"{title} · {page['nav']}" if page.get("nav") else None
            yield {**page, "nav": nav, "title": f"{n:02} · {page['title']}"}
    yield layout.return_flight(back + 1 + (len(cases) + 2) // 3)
    yield from layout.practice(cases)
    yield layout.scorecard(stops, cases)
    yield {"src": art / "arrivals.jpg", "kind": "back-cover", "title": "Safe travels!",
           "alt": "Sora and Kube-Kat doze while Bao admires the sunset from the window seat."}


def build_flight(root, built, edition):
    route = read(root / "route.json")
    chapters = [built[root / stop["slug"]] for stop in route["stops"]]
    cases = read(root / "return-flight.json")
    series = chapters[0]["manifest"]["series"]
    issue = {"number": 0, "title": f"{route['title']} · {route['subtitle']}",
             "domain": "Complete edition", "exam_weight": "All six domains",
             "description": "Follow a runaway dumpling through six airport mysteries. "
                            "Try the memory walks, six chapter quizzes and 50 mixed cases.",
             "slug": route["slug"], "output_slug": route["slug"], "collected": True}
    pages = flight_pages(root, route["stops"], chapters, cases)
    return export({"series": series, "issue": issue}, pages, cases, edition)


def publish(root, editions):
    """Only update the library after both editions have rendered successfully."""
    from render_comic_guides import guides

    reading_editions = list(guides(root))
    books = root / "books"
    books.mkdir(exist_ok=True)
    for edition, book in editions.items():
        slug = book["manifest"]["issue"]["slug"]
        shutil.copyfile(book["epub"], books / f"{slug}-{edition}.fxl.kepub.epub")
    for path, content in reading_editions:
        path.write_text(content, encoding="utf-8")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--publish", action="store_true", help="Refresh both tracked Kobo editions")
    args = parser.parse_args()
    manifests = sorted(COMICS_ROOT.glob("*/*/issue.json"))
    if not manifests:
        raise SystemExit("No issue.json manifests found under comics/*/*/")
    kcsa = COMICS_ROOT / "kcsa"
    editions = {}
    shelf = []
    for edition in EDITIONS:
        built = {p.parent: build_issue(p, edition) for p in manifests}
        editions[edition] = build_flight(kcsa, built, edition)
        if edition == "colour":
            shelf = [editions[edition], *built.values()]
    (DIST_ROOT / "index.html").write_text(render_shelf_html(shelf), encoding="utf-8")
    if args.publish:
        publish(kcsa, editions)


if __name__ == "__main__":
    main()
