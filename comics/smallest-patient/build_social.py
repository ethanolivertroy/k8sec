#!/usr/bin/env python3
# /// script
# requires-python = ">=3.10"
# dependencies = ["Pillow>=10", "qrcode>=8", "img2pdf>=0.6.1"]
# ///
"""Build LinkedIn carousel PDF and 20-image X preview deck for The Smallest Patient (KCSA)."""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import shutil
import zipfile
from pathlib import Path

import img2pdf
import qrcode
from PIL import Image, ImageDraw, ImageFont, ImageOps

HERE = Path(__file__).resolve().parent
ART = HERE / "art"
STORY = HERE / "story"
DEFAULT_OUT = HERE.parent / "dist/smallest-patient/social"
TRACKED_SOCIAL = HERE / "social"
REPO_URL = "https://github.com/ethanolivertroy/k8sec/tree/main/comics/smallest-patient"
QR_URL = "https://github.com/ethanolivertroy/k8sec"
W, H = 1264, 1680
X_MAX_BYTES = 5 * 1024 * 1024  # X photo upload limit (5 MB)

FONT_ROOT = Path(os.environ.get("PATIENT_FONT_ROOT", "/usr/share/fonts/truetype"))
FONT_TITLE = str(HERE / "fonts/Bangers-Regular.ttf")
FONT_BLACK = str(FONT_ROOT / "lato/Lato-Black.ttf")
FONT_BOLD = str(FONT_ROOT / "lato/Lato-Bold.ttf")
FONT_SEMI = str(FONT_ROOT / "lato/Lato-Semibold.ttf")
FONT_MONO = str(FONT_ROOT / "dejavu/DejaVuSansMono-Bold.ttf")

LINKEDIN_SLIDES = [
    "cover",
    "anatomy-map",
    "c1-1",
    "c1-3",
    "c2-1",
    "c2-4",
    "c3-1",
    "c3-3",
    "c3-4",
    "c3-5",
    "c4-1",
    "c5-1",
    "c6-1",
    "recap",
]

X_SLIDES = [
    "cover",
    "anatomy-map",
    "c1-1",
    "c1-2",
    "c1-3",
    "c2-1",
    "c2-3",
    "c2-4",
    "c3-1",
    "c3-2",
    "c3-3",
    "c3-4",
    "c3-5",
    "c4-1",
    "c4-2",
    "c5-1",
    "c5-3",
    "c6-1",
    "c6-3",
    "recap",
]

STOPS_SUMMARY = [
    ("01", "#006978", "Four walls", "Cloud, Cluster, Container, Code. Pin digests and block node IMDS."),
    ("02", "#184e91", "Living cluster", "API server guards etcd. kube-proxy routes Services; CNI enforces NetworkPolicy."),
    ("03", "#006b54", "Pore & bilayer", "Reads skip Admission. Base64 is not encryption. NetworkPolicies combine."),
    ("04", "#6e3b87", "Code Sepsis", "Check ownerReferences before calling it persistence. Block privileged breakouts."),
    ("05", "#994214", "Sterile supply", "A signed digest still needs a CVE scan. failurePolicy: Ignore still honors Deny."),
    ("06", "#8a2f4f", "Morning rounds", "NIST CSF 2.0 adds Govern. SBOM lists parts; kube-bench skips manual checks."),
]

LINKEDIN_CAPTION = """A living human cell and a Kubernetes cluster solve the exact same security problem.

When I started studying for the Kubernetes and Cloud Native Security Associate (KCSA) exam, my background as a combat medic and my university lab work on phospholipid bilayers kept popping into my head.

A cell has a nucleus guarding its chromatin (Control Plane and etcd), nuclear pores checking incoming cargo (API server authN, authZ, and admission), worker bays building proteins (kubelet, CRI, and Pods), and selective bilayer channels (NetworkPolicy).

In The Smallest Patient, Ethan, Kube-Kat, and intern Bao spend one overnight clinical shift diagnosing Pip, a living cell paired side by side with a Kubernetes cluster.

Swipe through the six security domains, including a throwback to VDAC and ceramide membrane channels explaining why overlapping NetworkPolicies act like two open doors in the same wall.

The full 114-page KCSA study manga is free in this repo, covering all 43 official competencies, 50 weighted practice questions, side-by-side reference tables, and colour or monochrome Kobo editions.

https://github.com/ethanolivertroy/k8sec/tree/main/comics/smallest-patient

#Kubernetes #KCSA #CloudNativeSecurity #Cybersecurity #CellBiology
"""

X_CAPTION = """A cell and a Kubernetes cluster work the same way.

Nucleus -> Control Plane
Chromatin -> etcd
Nuclear Pore -> API Server
Bilayer Channels -> NetworkPolicy

All 43 #KCSA topics, free 114-page manga:
https://github.com/ethanolivertroy/k8sec/tree/main/comics/smallest-patient
"""


def fit_font(draw: ImageDraw.ImageDraw, text: str, path: str, max_sz: int, max_w: int) -> ImageFont.FreeTypeFont:
    for sz in range(max_sz, 14, -1):
        f = ImageFont.truetype(path, sz)
        if draw.textlength(text, font=f) <= max_w:
            return f
    return ImageFont.truetype(path, 14)


def make_recap_card(out_path: Path) -> None:
    im = Image.new("RGB", (W, H), "#ffffff")
    d = ImageDraw.Draw(im)

    # Top header bar (auto-fit pill width so text never clips!)
    f_pill = ImageFont.truetype(FONT_BLACK, 30)
    pill_txt = "THE SMALLEST PATIENT"
    pw = int(d.textlength(pill_txt, font=f_pill))
    pill_x1 = 40 + pw + 44
    d.rounded_rectangle([40, 34, pill_x1, 106], radius=16, fill="#101825")
    d.text((62, 52), pill_txt, font=f_pill, fill="#fff1bd")
    hdr_txt = "Six stops from memory"
    f_hdr = fit_font(d, hdr_txt, FONT_BLACK, 52, W - 40 - (pill_x1 + 24))
    d.text((pill_x1 + 24, 42), hdr_txt, font=f_hdr, fill="#101825")

    # Sunrise finale art strip (cropped neatly across the cozy desk + tablet)
    end_im = Image.open(ART / "end.png").convert("RGB")
    ew, eh = end_im.size
    crop = end_im.crop((0, int(eh * 0.25), ew, int(eh * 0.80)))
    strip_w, strip_h = W - 80, 468
    strip = ImageOps.fit(crop, (strip_w, strip_h), method=Image.Resampling.LANCZOS, centering=(0.5, 0.55))
    im.paste(strip, (40, 128))
    d.rectangle([40, 128, 40 + strip_w, 128 + strip_h], outline="#101825", width=5)

    # Six side-by-side recall rows
    y = 626
    row_h = 114
    f_num = ImageFont.truetype(FONT_BLACK, 30)
    f_stop = ImageFont.truetype(FONT_BLACK, 31)
    for idx, (num, col, name, lesson) in enumerate(STOPS_SUMMARY):
        if idx % 2 == 0:
            d.rectangle([40, y, W - 40, y + row_h - 6], fill="#eef7fb")
        d.rounded_rectangle([54, y + 22, 122, y + 84], radius=14, fill=col)
        nw = d.textlength(num, font=f_num)
        d.text((88 - nw / 2, y + 35), num, font=f_num, fill="#ffffff")
        d.text((140, y + 34), name, font=f_stop, fill="#101825")

        # Wrap lesson neatly into at most 2 lines inside x=392..1212
        max_lw = 815
        f_body = ImageFont.truetype(FONT_SEMI, 28)
        words = lesson.split()
        lines, cur = [], ""
        for word in words:
            cand = (cur + " " + word).strip()
            if d.textlength(cand, font=f_body) <= max_lw or not cur:
                cur = cand
            else:
                lines.append(cur)
                cur = word
        if cur:
            lines.append(cur)
        if len(lines) == 1:
            d.text((394, y + 36), lines[0], font=f_body, fill="#101825")
        else:
            d.text((394, y + 18), lines[0], font=f_body, fill="#101825")
            d.text((394, y + 56), lines[1], font=f_body, fill="#101825")
        if idx < 5:
            d.line([(40, y + row_h - 3), (W - 40, y + row_h - 3)], fill="#c8d6dd", width=2)
        y += row_h

    # Bottom dark CTA banner with scannable QR code
    by0 = 1326
    d.rectangle([0, by0, W, H], fill="#101825")
    d.rectangle([0, by0, W, by0 + 7], fill="#f24731")

    f_cta = ImageFont.truetype(FONT_BLACK, 44)
    f_sub = ImageFont.truetype(FONT_BOLD, 31)
    f_url = ImageFont.truetype(FONT_MONO, 24)
    d.text((52, by0 + 48), "Read the full 114-page comic free", font=f_cta, fill="#fff1bd")
    d.text((52, by0 + 122), "43 KCSA competencies  |  50 practice questions", font=f_sub, fill="#ffffff")
    d.text((52, by0 + 178), "Colour & mono Kobo editions + PDF + CBZ", font=f_sub, fill="#b9e8f6")
    d.text((52, by0 + 252), "github.com/ethanolivertroy/k8sec", font=f_url, fill="#fff1bd")

    # Dashed divider before QR
    for dy in range(by0 + 28, H - 28, 22):
        d.line([(915, dy), (915, min(dy + 12, H - 28))], fill="#4a637d", width=3)

    qr = qrcode.QRCode(
        version=None,
        error_correction=qrcode.constants.ERROR_CORRECT_L,
        box_size=12,
        border=3,
    )
    qr.add_data(QR_URL)
    qr.make(fit=True)
    qr_im = qr.make_image(fill_color="#000000", back_color="#ffffff").convert("RGB")
    qr_size = 286
    qr_im = qr_im.resize((qr_size, qr_size), Image.Resampling.NEAREST)
    qx, qy = 942, by0 + 34
    d.rounded_rectangle([qx - 8, qy - 8, qx + qr_size + 8, qy + qr_size + 8], radius=14, fill="#ffffff")
    im.paste(qr_im, (qx, qy))

    im.save(out_path, optimize=True)


def render_slide_image(slug: str, recap_path: Path, dst: Path, fmt: str) -> None:
    src = recap_path if slug == "recap" else (ART / f"{slug}.png")
    with Image.open(src) as im:
        fitted = ImageOps.pad(im.convert("RGB"), (W, H), Image.Resampling.LANCZOS, color="white")
        if fmt == "jpg":
            fitted.save(dst, format="JPEG", quality=90, optimize=True, subsampling=2)
        else:
            fitted.save(dst, format="PNG", compress_level=6)
            if dst.stat().st_size >= X_MAX_BYTES:
                # Quantize softly only if ever over X's 5 MB cap
                fitted.quantize(colors=256, method=Image.Quantize.FASTOCTREE).save(
                    dst, format="PNG", compress_level=6
                )


def make_contact_sheet(image_paths: list[Path], out_path: Path) -> None:
    cols, rows = 4, 5
    tw, th = 316, 420
    pad_x, pad_y, label_h = 24, 24, 34
    cw = cols * tw + (cols + 1) * pad_x
    ch = rows * (th + label_h) + (rows + 1) * pad_y
    sheet = Image.new("RGB", (cw, ch), "#ffffff")
    d = ImageDraw.Draw(sheet)
    f_lbl = ImageFont.truetype(FONT_BLACK, 24)
    for idx, p in enumerate(image_paths):
        r, c = divmod(idx, cols)
        x = pad_x + c * (tw + pad_x)
        y = pad_y + r * (th + label_h + pad_y)
        with Image.open(p) as im:
            thumb = im.convert("RGB").resize((tw, th), Image.Resampling.LANCZOS)
        sheet.paste(thumb, (x, y))
        d.rectangle([x, y, x + tw, y + th], outline="#101825", width=3)
        lbl = f"{idx + 1:02d}"
        lw = d.textlength(lbl, font=f_lbl)
        d.text((x + tw / 2 - lw / 2, y + th + 6), lbl, font=f_lbl, fill="#101825")
    sheet.save(out_path, format="PNG", optimize=True)


def build_alt_text(slugs: list[str]) -> str:
    blocks = []
    for idx, slug in enumerate(slugs, 1):
        if slug == "recap":
            text = (
                "The Smallest Patient closing recap card showing six Cell-to-Cluster KCSA stops "
                "(Four walls, Living cluster, Pore and bilayer, Code Sepsis, Sterile supply, Morning rounds), "
                "a sunrise lab scene with Ethan, Bao, and Kube-Kat, and a QR code linking to the free 114-page "
                "KCSA study manga at github.com/ethanolivertroy/k8sec."
            )
        else:
            meta = json.loads((STORY / f"{slug}.json").read_text(encoding="utf-8"))
            panels = meta.get("panels")
            body = " ".join(panels) if panels else meta["description"]
            text = f"{meta['title']}. {body}"
        assert "—" not in text, (slug, text)
        assert len(text) <= 1000, f"Alt text exceeds X 1000-char limit on {slug}: {len(text)}"
        blocks.append(f"Image {idx:02d} ({slug}):\n{text}\n")
    return "\n".join(blocks)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, default=DEFAULT_OUT)
    parser.add_argument("--publish-tracked", action="store_true", help="Copy compact social decks into comics/smallest-patient/social/.")
    args = parser.parse_args()

    out = args.out.resolve()
    li_dir = out / "linkedin"
    x_dir = out / "x"
    x_imgs_dir = x_dir / "images"
    for d in (li_dir, x_dir, x_imgs_dir):
        d.mkdir(parents=True, exist_ok=True)

    recap_path = out / "recap-card.png"
    make_recap_card(recap_path)

    # 1. LinkedIn 14-slide carousel PDF (JPEG stream inside PDF for crisp mobile size)
    li_jpgs = []
    tmp_jpgs = li_dir / "_slides"
    tmp_jpgs.mkdir(exist_ok=True)
    for i, slug in enumerate(LINKEDIN_SLIDES, 1):
        dst = tmp_jpgs / f"{i:02d}-{slug}.jpg"
        render_slide_image(slug, recap_path, dst, "jpg")
        li_jpgs.append(dst)
    li_pdf = li_dir / "Smallest-Patient-LinkedIn-Carousel.pdf"
    with li_pdf.open("wb") as fh:
        fh.write(
            img2pdf.convert(
                *map(str, li_jpgs),
                layout_fun=img2pdf.get_fixed_dpi_layout_fun((150, 150)),
                engine=img2pdf.Engine.internal,
                nodate=True,
            )
        )
    shutil.rmtree(tmp_jpgs)
    assert "—" not in LINKEDIN_CAPTION
    (li_dir / "LinkedIn-Caption.txt").write_text(LINKEDIN_CAPTION.strip() + "\n", encoding="utf-8")

    # 2. X 20-image deck (PNGs verified < 5 MB each + ZIP + contact sheet + caption + alt text)
    x_pngs = []
    max_mb = 0.0
    for i, slug in enumerate(X_SLIDES, 1):
        dst = x_imgs_dir / f"{i:02d}-{slug}.png"
        render_slide_image(slug, recap_path, dst, "png")
        sz = dst.stat().st_size
        assert sz < X_MAX_BYTES, f"{dst.name} is {sz} bytes (>= 5 MB limit)"
        max_mb = max(max_mb, sz / (1024 * 1024))
        x_pngs.append(dst)

    order_png = x_dir / "Smallest-Patient-Order.png"
    make_contact_sheet(x_pngs, order_png)

    assert "—" not in X_CAPTION
    assert len(X_CAPTION.strip()) <= 280, len(X_CAPTION.strip())
    (x_dir / "X-Caption.txt").write_text(X_CAPTION.strip() + "\n", encoding="utf-8")
    (x_dir / "X-Alt-Text.txt").write_text(build_alt_text(X_SLIDES), encoding="utf-8")

    x_zip = x_dir / "Smallest-Patient-X-20-images.zip"
    with zipfile.ZipFile(x_zip, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=6) as zf:
        for p in x_pngs:
            zf.write(p, arcname=p.name)
        zf.write(x_dir / "X-Caption.txt", arcname="X-Caption.txt")
        zf.write(x_dir / "X-Alt-Text.txt", arcname="X-Alt-Text.txt")

    if args.publish_tracked:
        TRACKED_SOCIAL.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(li_pdf, TRACKED_SOCIAL / li_pdf.name)
        shutil.copyfile(li_dir / "LinkedIn-Caption.txt", TRACKED_SOCIAL / "LinkedIn-Caption.txt")
        shutil.copyfile(order_png, TRACKED_SOCIAL / order_png.name)
        shutil.copyfile(x_dir / "X-Caption.txt", TRACKED_SOCIAL / "X-Caption.txt")
        shutil.copyfile(x_dir / "X-Alt-Text.txt", TRACKED_SOCIAL / "X-Alt-Text.txt")
        shutil.copyfile(recap_path, TRACKED_SOCIAL / "recap-card.png")

    print(
        f"LinkedIn carousel: {len(LINKEDIN_SLIDES)} slides, {li_pdf.stat().st_size / 2**20:.1f} MiB\n"
        f"X 20-image deck:   {len(X_SLIDES)} PNGs (max {max_mb:.2f} MiB < 5 MiB), ZIP {x_zip.stat().st_size / 2**20:.1f} MiB\n"
        f"X caption length:  {len(X_CAPTION.strip())} chars (<= 280)"
    )


if __name__ == "__main__":
    main()
