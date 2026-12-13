#!/usr/bin/env python3
"""
Build multi-format readers and e-books for all comic series under comics/.

Discovers every comics/<series>/<issue>/issue.json manifest and generates:
  - comics/dist/index.html                            (multi-series comic shelf)
  - comics/dist/<series>/<issue>/index.html           (offline HTML manga reader)
  - comics/dist/<series>/<issue>/<output_slug>.pdf    (print/tablet PDF)
  - comics/dist/<series>/<issue>/<output_slug>.epub   (fixed-layout EPUB 3)
  - comics/dist/<series>/<issue>/<output_slug>.cbz    (standard CBZ + ComicInfo.xml)
"""
from __future__ import annotations

import html
import json
import uuid
import zipfile
from datetime import datetime, timezone
from pathlib import Path

from PIL import Image

REPO_ROOT = Path(__file__).resolve().parent.parent
COMICS_ROOT = REPO_ROOT / "comics"
DIST_ROOT = COMICS_ROOT / "dist"

TARGET_WIDTH = 1200
TARGET_HEIGHT = 1600


def normalize_page(src: Path, dst: Path) -> tuple[int, int]:
    """Normalize a page image to a consistent 3:4 portrait PNG (RGB)."""
    dst.parent.mkdir(parents=True, exist_ok=True)
    with Image.open(src) as im:
        im = im.convert("RGB")
        # Fit cleanly inside TARGET_WIDTH x TARGET_HEIGHT preserving aspect ratio
        src_w, src_h = im.size
        scale = min(TARGET_WIDTH / src_w, TARGET_HEIGHT / src_h)
        new_w = max(1, round(src_w * scale))
        new_h = max(1, round(src_h * scale))
        resized = im.resize((new_w, new_h), Image.Resampling.LANCZOS)

        # Pick white canvas (or edge color for full-bleed covers)
        bg_color = (255, 255, 255)
        if abs(new_w - TARGET_WIDTH) <= 8 and abs(new_h - TARGET_HEIGHT) <= 8:
            resized = im.resize((TARGET_WIDTH, TARGET_HEIGHT), Image.Resampling.LANCZOS)
            resized.save(dst, format="PNG", optimize=True)
            return TARGET_WIDTH, TARGET_HEIGHT

        # Sample corner pixel if image is a colored cover so there are no awkward white bars
        corner = resized.getpixel((4, 4))
        if sum(corner) < 720:
            bg_color = corner

        canvas = Image.new("RGB", (TARGET_WIDTH, TARGET_HEIGHT), bg_color)
        offset_x = (TARGET_WIDTH - new_w) // 2
        offset_y = (TARGET_HEIGHT - new_h) // 2
        canvas.paste(resized, (offset_x, offset_y))
        canvas.save(dst, format="PNG", optimize=True)
        return TARGET_WIDTH, TARGET_HEIGHT


def build_pdf(page_paths: list[Path], out_pdf: Path) -> None:
    images = [Image.open(p).convert("RGB") for p in page_paths]
    try:
        images[0].save(
            out_pdf,
            format="PDF",
            save_all=True,
            append_images=images[1:],
            resolution=150.0,
            quality=94,
        )
    finally:
        for im in images:
            im.close()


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
            zf.write(p, arcname=f"{idx:02d}.png")


def build_epub(manifest: dict, page_entries: list[dict], page_paths: list[Path], out_epub: Path) -> None:
    series = manifest["series"]
    issue = manifest["issue"]
    book_id = str(uuid.uuid5(uuid.NAMESPACE_URL, f"https://k8sec.dev/comics/{series['slug']}/{issue['slug']}"))
    modified = datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    full_title = f"{series['title']} — {issue['title']}"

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

    for idx, (entry, img_path) in enumerate(zip(page_entries, page_paths), start=1):
        img_id = f"img-{idx:02d}"
        xhtml_id = f"page-{idx:02d}"
        img_href = f"images/page-{idx:02d}.png"
        xhtml_href = f"page-{idx:02d}.xhtml"
        props = ' properties="cover-image"' if idx == 1 else ""
        manifest_items.append(f'    <item id="{img_id}" href="{img_href}" media-type="image/png"{props}/>')
        manifest_items.append(
            f'    <item id="{xhtml_id}" href="{xhtml_href}" media-type="application/xhtml+xml" properties="svg"/>'
        )
        spread_prop = ' properties="rendition:page-spread-center"' if idx == 1 else ""
        spine_items.append(f'    <itemref idref="{xhtml_id}"{spread_prop}/>')
        page_title = html.escape(entry.get("title", f"Page {idx}"))
        nav_items.append(f'      <li><a href="{xhtml_href}">{idx}. {page_title}</a></li>')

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
    <meta property="rendition:spread">landscape</meta>
  </metadata>
  <manifest>
{chr(10).join(manifest_items)}
  </manifest>
  <spine page-progression-direction="ltr">
{chr(10).join(spine_items)}
  </spine>
</package>
"""

    with zipfile.ZipFile(out_epub, "w") as zf:
        zf.writestr("mimetype", "application/epub+zip", compress_type=zipfile.ZIP_STORED)
        zf.writestr("META-INF/container.xml", container_xml, compress_type=zipfile.ZIP_DEFLATED)
        zf.writestr("OEBPS/content.opf", content_opf, compress_type=zipfile.ZIP_DEFLATED)
        zf.writestr("OEBPS/nav.xhtml", nav_xhtml, compress_type=zipfile.ZIP_DEFLATED)
        zf.writestr("OEBPS/style.css", css, compress_type=zipfile.ZIP_DEFLATED)
        for arcname, content in page_xhtmls:
            zf.writestr(arcname, content, compress_type=zipfile.ZIP_DEFLATED)
        for idx, img_path in enumerate(page_paths, start=1):
            zf.write(img_path, arcname=f"OEBPS/images/page-{idx:02d}.png", compress_type=zipfile.ZIP_DEFLATED)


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
    pages_json = json.dumps(
        [
            {
                "number": idx,
                "src": f"pages/page-{idx:02d}.png",
                "title": entry.get("title", f"Page {idx}"),
                "kind": entry.get("kind", "manga"),
            }
            for idx, entry in enumerate(page_entries, start=1)
        ],
        indent=2,
    ).replace("<", "\\u003c")
    quiz_button = '<button id="btn-quiz" aria-haspopup="dialog">Quiz</button>' if cases else ""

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
  button, .dl-btn {{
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
    {quiz_button}
    <a class="dl-btn" href="{html.escape(slug_base)}.pdf" download>PDF</a>
    <a class="dl-btn" href="{html.escape(slug_base)}.epub" download>EPUB</a>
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
let index = 0;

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
  }});
  quiz.addEventListener("reset", () => {{
    quiz.querySelectorAll("fieldset p").forEach(p => p.hidden = true);
    quiz.querySelector("input").focus();
    quiz.scrollTop = 0;
  }});
}}

function buildSpreads() {{
  const spreads = [];
  if (PAGES.length === 0) return spreads;
  spreads.push([0]); // Cover solo
  let i = 1;
  while (i < PAGES.length - 1) {{
    if (i + 1 < PAGES.length - 1) {{
      spreads.push([i, i + 1]);
      i += 2;
    }} else {{
      spreads.push([i]);
      i += 1;
    }}
  }}
  if (PAGES.length > 1) spreads.push([PAGES.length - 1]); // Back cover solo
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
    img.alt = "Page " + p.number + ": " + p.title;
    img.addEventListener("click", () => {{ if (mode !== "scroll") next(); }});
    card.appendChild(img);
    stage.appendChild(card);
  }});

  if (mode === "scroll") {{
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
  const t = document.createElement("button");
  t.className = "thumb";
  t.innerHTML = '<img src="' + p.src + '" alt="Page ' + p.number + '"><span>P' + p.number + '</span>';
  t.addEventListener("click", () => {{
    index = i;
    if (mode === "scroll") mode = "single";
    render();
  }});
  thumbs.appendChild(t);
}});

btnPrev.addEventListener("click", prev);
btnNext.addEventListener("click", next);
document.getElementById("btn-single").addEventListener("click", () => {{ mode = "single"; render(); }});
document.getElementById("btn-spread").addEventListener("click", () => {{ mode = "spread"; render(); }});
document.getElementById("btn-scroll").addEventListener("click", () => {{ mode = "scroll"; render(); }});
document.getElementById("btn-theme").addEventListener("click", () => document.body.classList.toggle("dark"));

window.addEventListener("keydown", e => {{
  if (quiz?.open || (e.key === " " && e.target.closest("button, a"))) return;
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
        slug_base = issue["output_slug"]
        cards.append(
            f"""    <article class="card">
      <a class="cover-link" href="{rel_dir}/index.html">
        <img src="{rel_dir}/pages/page-01.png" alt="{html.escape(issue['title'])} cover">
      </a>
      <div class="card-body">
        <div class="pill">{html.escape(series['title'])} &bull; {html.escape(issue.get('exam_weight', ''))}</div>
        <h2><a href="{rel_dir}/index.html">{html.escape(issue['title'])}</a></h2>
        <p class="domain">{html.escape(issue.get('domain', ''))} &bull; {item['page_count']} pages</p>
        <p class="desc">{html.escape(issue.get('description', ''))}</p>
        <div class="actions">
          <a class="btn primary" href="{rel_dir}/index.html">Read Manga</a>
          <a class="btn" href="{rel_dir}/{slug_base}.pdf" download>PDF</a>
          <a class="btn" href="{rel_dir}/{slug_base}.epub" download>EPUB</a>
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
    <p>Indie tech-manga series for Kubernetes &amp; Cloud Native security &mdash; starring Kube-Kat &amp; Sora. Read online, print as PDF, or sideload to Kobo (EPUB / CBZ).</p>
  </section>
  <main class="grid">
{chr(10).join(cards)}
  </main>
</body>
</html>
"""


def build_issue(manifest_path: Path) -> dict:
    issue_dir = manifest_path.parent
    manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    series_slug = manifest["series"]["slug"]
    issue_slug = manifest["issue"]["slug"]
    output_slug = manifest["issue"]["output_slug"]

    out_dir = DIST_ROOT / series_slug / issue_slug
    pages_out_dir = out_dir / "pages"
    pages_out_dir.mkdir(parents=True, exist_ok=True)

    normalized_paths: list[Path] = []
    page_entries = manifest["pages"]
    quiz_file = manifest["issue"].get("quiz")
    cases = json.loads((issue_dir / quiz_file).read_text(encoding="utf-8")) if quiz_file else []
    for idx, entry in enumerate(page_entries, start=1):
        if entry["number"] != idx:
            raise ValueError(f"Unexpected page number at position {idx} in {manifest_path}")
        src = issue_dir / entry["file"]
        if not src.exists():
            raise FileNotFoundError(f"Missing page image: {src}")
        dst = pages_out_dir / f"page-{idx:02d}.png"
        normalize_page(src, dst)
        normalized_paths.append(dst)

    pdf_path = out_dir / f"{output_slug}.pdf"
    epub_path = out_dir / f"{output_slug}.epub"
    cbz_path = out_dir / f"{output_slug}.cbz"
    html_path = out_dir / "index.html"

    build_pdf(normalized_paths, pdf_path)
    build_epub(manifest, page_entries, normalized_paths, epub_path)
    build_cbz(manifest, normalized_paths, cbz_path)
    html_path.write_text(render_issue_reader_html(manifest, page_entries, output_slug, cases), encoding="utf-8")

    print(f"Built {series_slug}/{issue_slug} ({len(normalized_paths)} pages):")
    print(f"  Reader: {html_path.relative_to(REPO_ROOT)}")
    print(f"  PDF:    {pdf_path.relative_to(REPO_ROOT)} ({pdf_path.stat().st_size // 1024} KB)")
    print(f"  EPUB:   {epub_path.relative_to(REPO_ROOT)} ({epub_path.stat().st_size // 1024} KB)")
    print(f"  CBZ:    {cbz_path.relative_to(REPO_ROOT)} ({cbz_path.stat().st_size // 1024} KB)")

    return {
        "manifest": manifest,
        "page_count": len(normalized_paths),
        "out_dir": out_dir,
    }


def main() -> None:
    manifests = sorted(COMICS_ROOT.glob("*/*/issue.json"))
    if not manifests:
        raise SystemExit("No issue.json manifests found under comics/*/*/")

    DIST_ROOT.mkdir(parents=True, exist_ok=True)
    built = [build_issue(m) for m in manifests]
    shelf_path = DIST_ROOT / "index.html"
    shelf_path.write_text(render_shelf_html(built), encoding="utf-8")
    print(f"Built shelf: {shelf_path.relative_to(REPO_ROOT)}")


if __name__ == "__main__":
    main()
