#!/usr/bin/env python3
# /// script
# requires-python = ">=3.10"
# dependencies = ["reportlab>=4.2", "pymupdf>=1.25", "Pillow>=10"]
# ///
"""Build The Smallest Patient: Cell to Cluster (KCSA Edition) to comics/dist/smallest-patient/."""

from __future__ import annotations

import argparse
import hashlib
import html
import sys
import tempfile
import zipfile
from pathlib import Path
from xml.etree import ElementTree as ET

import pymupdf as pdf
from PIL import Image
from reportlab.pdfgen.canvas import Canvas

from checks import verify_curriculum, verify_illustrations
from layout import HERE, H, Press, W
from manuscript import chapters, mock_exam, reading_order
from sources import BIB

ROOT = HERE.parents[1]
sys.path.insert(0, str(ROOT / "tools"))
import build_comics  # noqa: E402

DEFAULT_OUT = HERE.parent / "dist/smallest-patient"
STEM = "The-Smallest-Patient-KCSA"
TITLE = "The Smallest Patient • Cell to Cluster (KCSA)"
DESCRIPTION = (
    "A personal KCSA study manga comparing a living human cell side by side with a Kubernetes cluster "
    "across all 6 KCSA security domains and 43 competencies."
)
AS_OF = "2026-12-29T00:00:00Z"


class GreyCanvas(Canvas):
    """Make every vector element DeviceGray in the monochrome PDF."""

    @staticmethod
    def lum(col):
        return 0.299 * col.red + 0.587 * col.green + 0.114 * col.blue

    def setFillColor(self, col, *args, **kwargs):
        self.setFillGray(self.lum(col))

    def setStrokeColor(self, col, *args, **kwargs):
        self.setStrokeGray(self.lum(col))


def manifest(edition):
    return {
        "series": {"title": TITLE, "slug": "smallest-patient-kcsa", "author": "k8sec"},
        "issue": {
            "title": TITLE,
            "slug": "cell-to-cluster",
            "edition": edition,
            "number": 1,
            "description": DESCRIPTION,
            "collected": True,
        },
        "modified": AS_OF,
    }


def paragraph(block):
    style = block[0]
    if style == "table":
        rows = block[1]
        out = [f"| {rows[0][0]} | {rows[0][1]} |", "| --- | --- |"]
        out.extend(f"| {l} | {r} |" for l, r in rows[1:])
        return "\n" + "\n".join(out) + "\n"
    text = block[1]
    if style == "code":
        return f"\n```\n{text}\n```\n"
    if style == "head":
        return f"### {text}\n"
    if style == "bullet":
        return f"- {text}\n"
    return ("> " if style in ("lead", "tip") else "") + text + "\n"


def write_companions(out, order):
    main = [
        "# The Smallest Patient · Cell to Cluster (KCSA Reading Companion)\n",
        "Complete searchable text, side-by-side Cell vs. Cluster tables, panel descriptions, "
        "50 weighted KCSA mock questions, and answer key.\n",
    ]
    for i, p in enumerate(order, 1):
        main.append(f"## {i:03d} • {p.title}\n")
        if p.art or p.custom:
            main.append(p.description().replace("\n", "\n\n") + "\n")
        else:
            main.append(f"**{p.ribbon} · {p.marker}**\n")
            main.extend(paragraph(b) for b in p.blocks)
    (out / "Reading-companion.md").write_text("\n".join(main), encoding="utf-8")

    refs = ["# Fact-Checked Primary Sources\n", "Reviewed 29 December 2026.\n"]
    for section, rows in BIB:
        refs.append(f"## {section}\n")
        for code, author, label, url in rows:
            refs.append(f"- **{code}** · {author} · [{label}]({url})")
        refs.append("")
    (out / "SOURCES.md").write_text("\n".join(refs), encoding="utf-8")


def page_links(page, order):
    zones = []
    for link in page.get_links():
        if link["kind"] != pdf.LINK_GOTO:
            continue
        dest = link["page"]
        x, y, w, h = (
            round(2 * v)
            for v in (
                link["from"].x0,
                link["from"].y0,
                link["from"].width,
                link["from"].height,
            )
        )
        label = html.escape(order[dest].nav or order[dest].title)
        zones.append(
            f'<a xlink:href="page-{dest + 1:03}.xhtml"><title>{label}</title>'
            f'<rect x="{x}" y="{y}" width="{w}" height="{h}" fill-opacity="0"/></a>'
        )
    return "\n    ".join(zones).encode()


def link_epub(original, output, zones):
    with zipfile.ZipFile(original) as src, zipfile.ZipFile(output, "w") as dest:
        for info in src.infolist():
            contents = src.read(info)
            if info.filename in zones:
                assert contents.count(b"</svg>") == 1
                contents = contents.replace(
                    b"</svg>", zones[info.filename] + b"\n  </svg>"
                )
            dest.writestr(info, contents)


def export(order, edition, out, work, cbz):
    mono = edition == "mono"
    folder = work / edition
    folder.mkdir()
    stem = f"{STEM}-{edition}"
    pdfpath = out / (stem + ".pdf")
    epub = out / (stem + ".fxl.kepub.epub")
    page_map = {p.slug: n for n, p in enumerate(order, 1)}
    book = (GreyCanvas if mono else Canvas)(
        str(pdfpath), pagesize=(W, H), invariant=1, pageCompression=1
    )
    book.setTitle(TITLE + (" • Monochrome" if mono else " • Colour"))
    book.setAuthor("k8sec")
    book.setCreator("k8sec • KCSA study manga")
    book.setSubject(DESCRIPTION)
    imgs, entries, stats = [], [], []
    for i, p in enumerate(order, 1):
        book.bookmarkPage(p.slug)
        if p.nav:
            book.addOutlineEntry(p.nav, p.slug)
        if p.art:
            path = build_comics.save_page(
                {"src": HERE / "art" / f"{p.art}.png"}, folder, i, mono
            )
            book.drawImage(
                str(path), 0, 0, width=W, height=H, preserveAspectRatio=True, anchor="c"
            )
        else:
            press = Press(book, p, i, page_map)
            if p.custom:
                getattr(press, p.custom)()
            else:
                stats.append(press.body())
            path = folder / f"page-{i:03}.png"
        imgs.append(path)
        entries.append(dict(title=p.title, alt=p.description(), nav=p.nav))
        book.showPage()
    book.save()

    zones = {}
    with pdf.open(pdfpath) as doc:
        for i, p in enumerate(order):
            if not p.art:
                zones[f"OEBPS/page-{i + 1:03}.xhtml"] = page_links(doc[i], order)
                pix = doc[i].get_pixmap(
                    matrix=pdf.Matrix(2, 2),
                    colorspace=pdf.csGRAY if mono else pdf.csRGB,
                    alpha=False,
                )
                pix.save(imgs[i])

    meta = manifest(edition)
    build_comics.build_epub(meta, entries, imgs, folder / "base.epub")
    link_epub(folder / "base.epub", epub, zones)
    if cbz:
        build_comics.build_cbz(meta, imgs, out / f"{stem}.cbz")
    verify(order, epub, pdfpath, mono)
    print(
        f"{edition} • {len(imgs)} pages • {epub.stat().st_size / 2**20:.1f} MiB on Kobo "
        f"• min text {min(s['body_min'] for s in stats if s['body_min']):.1f} pt",
        flush=True,
    )


def verify(order, epub, pdfpath, mono):
    total = len(order)
    with pdf.open(pdfpath) as doc:
        assert len(doc) == total
        assert [(r[1], r[2]) for r in doc.get_toc()] == [
            (p.nav, i) for i, p in enumerate(order, 1) if p.nav
        ]
        linked, jumps = set(), []
        for i, (p, page) in enumerate(zip(order, doc, strict=True)):
            assert tuple(page.rect)[2:] == (W, H)
            if not p.art:
                text = page.get_text()
                assert len(text.strip()) > 60 and "\ufffd" not in text, p.slug
            targets = []
            for link in page.get_links():
                if link["kind"] == pdf.LINK_URI:
                    linked.add(link["uri"])
                else:
                    assert link["kind"] == pdf.LINK_GOTO and 0 <= link["page"] < total
                    targets.append(f"page-{link['page'] + 1:03}.xhtml")
            jumps.append(targets)
            if p.art:
                assert len(page.get_images()) == 1
        assert linked == {u for _, group in BIB for *_, u in group}
    with zipfile.ZipFile(epub) as z:
        assert z.testzip() is None
        first = z.infolist()[0]
        assert first.filename == "mimetype" and first.compress_type == zipfile.ZIP_STORED
        assert z.read("mimetype") == b"application/epub+zip"
        opf = ET.fromstring(z.read("OEBPS/content.opf"))
        assert len(opf.findall(".//{*}spine/{*}itemref")) == total
        lin = ET.fromstring(z.read("OEBPS/nav.xhtml"))
        targets = [a.attrib["href"] for a in lin.findall(".//{*}a")]
        assert targets == [f"page-{i:03}.xhtml" for i, p in enumerate(order, 1) if p.nav]
        hashes = set()
        for i, p in enumerate(order, 1):
            entry = ET.fromstring(z.read(f"OEBPS/page-{i:03}.xhtml"))
            href = "{http://www.w3.org/1999/xlink}href"
            assert [a.attrib[href] for a in entry.findall(".//{*}a")] == jumps[i - 1]
            src = entry.find(".//{*}image").attrib[href]
            assert entry.find(".//{*}desc").text.strip()
            name = "OEBPS/" + src
            with z.open(name) as stream, Image.open(stream) as im:
                assert im.size == (1264, 1680), (i, im.size)
                assert im.mode == ("L" if mono else "RGB"), (i, im.mode)
                im.verify()
            digest = hashlib.sha256(z.read(name)).digest()
            assert digest not in hashes, f"Duplicate page {i}"
            hashes.add(digest)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, default=DEFAULT_OUT)
    parser.add_argument("--cbz", action="store_true", help="Also write Colour & Mono CBZ files.")
    parser.add_argument("--check-text", action="store_true", help="Verify curriculum & typeset text overflow without requiring all art.")
    args = parser.parse_args()
    verify_curriculum()
    if args.check_text:
        order = reading_order(text_proof=True)
        with tempfile.TemporaryDirectory(prefix="sp-proof-") as td:
            pdfpath = Path(td) / "proof.pdf"
            page_map = {p.slug: n for n, p in enumerate(order, 1)}
            book = Canvas(str(pdfpath), pagesize=(W, H))
            for i, p in enumerate(order, 1):
                book.bookmarkPage(p.slug)
                if not p.art:
                    press = Press(book, p, i, page_map)
                    if p.custom:
                        getattr(press, p.custom)()
                    else:
                        press.body()
                book.showPage()
            book.save()
        print(f"Text layout proof passed cleanly across {len(order)} total pages!")
        return

    out = args.out.resolve()
    out.mkdir(exist_ok=True, parents=True)
    order = reading_order()
    verify_illustrations(order)
    with tempfile.TemporaryDirectory(prefix="sp-stage-", dir=out) as stage:
        staging = Path(stage)
        for edition in ("colour", "mono"):
            export(order, edition, staging, staging, args.cbz)
        write_companions(staging, order)
        checksums = []
        for f in sorted(p for p in staging.iterdir() if p.is_file()):
            sha = hashlib.sha256(f.read_bytes()).hexdigest()
            checksums.append(f"{sha}  {f.name}")
            f.replace(out / f.name)
        (out / "SHA256SUMS").write_text("\n".join(checksums) + "\n", encoding="utf-8")
    print(f"Built {out} ({len(order)} pages)", flush=True)


if __name__ == "__main__":
    main()
