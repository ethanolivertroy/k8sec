"""Typeset KCSA study pages, 2-column Cell-vs-Cluster tables, quizzes & indexes."""

from __future__ import annotations

import os
import re
from dataclasses import dataclass, field
from pathlib import Path

from reportlab.lib.colors import HexColor
from reportlab.lib.utils import simpleSplit
from reportlab.pdfbase import pdfmetrics as fm
from reportlab.pdfbase.ttfonts import TTFont

HERE = Path(__file__).resolve().parent
W, H = 632, 840
INK = "#101825"
BLACK = "#090b10"
PAPER = "#fffefa"
TEAL = "#005b63"
NAVY = "#183b68"
RUST = "#923517"
CORAL = "#f24731"
CREAM = "#fff1bd"
SKY = "#e2f5fa"
MINT = "#e2f7ef"
PEACH = "#ffe3d6"
WHITE = "#ffffff"
RULE = "#c8d6dd"

FONT_ROOT = Path(os.environ.get("PATIENT_FONT_ROOT", "/usr/share/fonts/truetype"))
for nick, filename in {
    "Title": HERE / "fonts/Bangers-Regular.ttf",
    "Bold": FONT_ROOT / "lato/Lato-Black.ttf",
    "Text": FONT_ROOT / "lato/Lato-Semibold.ttf",
    "Italic": FONT_ROOT / "lato/Lato-BlackItalic.ttf",
    "Code": FONT_ROOT / "dejavu/DejaVuSansMono-Bold.ttf",
}.items():
    fm.registerFont(TTFont(nick, str(filename)))


def width(s, font, size):
    return fm.stringWidth(s, font, size)


@dataclass
class Sheet:
    slug: str
    title: str
    ribbon: str
    marker: str
    foot: str = "THE SMALLEST PATIENT    /    CELL TO CLUSTER"
    blocks: list[tuple] = field(default_factory=list)
    nav: str = ""
    art: str = ""
    alt: str = ""
    custom: str = ""
    extra: object = None

    def description(self):
        if self.alt:
            return self.alt
        parts = [self.title, self.ribbon]
        for b in self.blocks:
            if b[0] == "table":
                for left, right in b[1]:
                    parts.append(f"{left} <-> {right}")
            else:
                parts.append(b[1])
        parts.append(self.foot)
        return "\n".join(parts)


def blocks(md):
    """Parse paragraphs, indented code blocks, bullet lists, callouts, and 2-col tables."""
    out = []
    for part in re.split(r"\n\s*\n", md.rstrip().strip("\n")):
        lines = part.splitlines()
        if part.startswith("    "):
            assert all(l.startswith("    ") for l in lines), part
            out.append(("code", "\n".join(l[4:] for l in lines)))
        elif part.startswith("### "):
            out.append(("head", part[4:]))
        elif part.startswith("> "):
            out.append(("lead", part[2:]))
        elif part.startswith("! "):
            out.append(("tip", part[2:]))
        elif lines[0].startswith("| ") and all(l.startswith("| ") and l.endswith(" |") for l in lines):
            rows = []
            for l in lines:
                cells = [c.strip() for c in l[1:-1].split("|")]
                assert len(cells) == 2, l
                rows.append((cells[0], cells[1]))
            out.append(("table", rows))
        elif all(l.startswith("- ") for l in lines):
            for l in lines:
                out.append(("bullet", l[2:]))
        elif all(re.match(r"^\d+\.\s+", l) for l in lines):
            for l in lines:
                out.append(("bullet", l))
        else:
            assert "\n" not in part, repr(part)
            out.append(("body", part))
    return out


class Press:
    def __init__(self, canvas, page, index, pages):
        self.c, self.pg, self.index, self.pages = canvas, page, index, pages
        self.stats = {}

    def box(self, x, y, w, h, color, stroke=INK, sw=2.4):
        assert min(x, y, w, h) >= 0 and x + w <= W + 0.1 and y + h <= H + 0.1, (self.pg.slug, x, y, w, h)
        self.c.setLineWidth(sw)
        self.c.setFillColor(HexColor(color))
        self.c.setStrokeColor(HexColor(stroke or color))
        self.c.rect(x, H - y - h, w, h, stroke=int(bool(stroke)), fill=1)

    def rule(self, x1, y1, x2, y2, sw=2.3, color=INK):
        self.c.setStrokeColor(HexColor(color))
        self.c.setLineWidth(sw)
        self.c.line(x1, H - y1, x2, H - y2)

    def line(self, s, x, y, font="Text", size=21, color=INK, align="left", maxw=None):
        w = width(s, font, size)
        if maxw is not None and w > maxw + 0.3:
            raise ValueError(f"{self.pg.slug} | {s!r} is {w:.1f} pts (limit {maxw:.1f})")
        left = x - {"left": 0, "center": w / 2, "right": w}[align]
        if left < -0.2 or left + w > W + 0.2 or y < 0 or y > H - 1:
            raise ValueError((self.pg.slug, s, left, w, y))
        self.c.setFillColor(HexColor(color))
        self.c.setFont(font, size)
        self.c.drawString(left, H - y, s)
        return w

    def link(self, target, x, y, w, h):
        rect = (x, H - y - h, x + w, H - y)
        if target.startswith("https://"):
            self.c.linkURL(target, rect, relative=0, thickness=0)
        else:
            if target not in self.pages:
                raise KeyError(target)
            self.c.linkRect("", target, rect, relative=0, thickness=0)

    def frame(self):
        p = self.pg
        self.box(0, 0, W, H, WHITE, None)
        size = min(64, 515 / width(p.title, "Title", 1))
        if size < 30:
            raise ValueError(f"Shorten title: {p.title}")
        span = self.line(p.title, W / 2, 39 + size * 0.37, "Title", size, BLACK, "center")
        for side in (-1, 1):
            x = W / 2 + side * (span / 2 + 17)
            for dy in (-13, 0, 13):
                self.rule(x, 41 + dy * 0.70, x + side * 22, 41 + dy * 1.3, 5.2, CORAL)
        self.box(17, 83, 598, 36, INK, INK, 2)
        rib_sz = min(16.8, 412 / width(p.ribbon, "Bold", 1))
        self.line(p.ribbon, 29, 107.5, "Bold", rib_sz, WHITE, maxw=415)
        mrk_sz = min(15.8, 172 / width(p.marker, "Bold", 1))
        self.line(p.marker, 601, 107.5, "Bold", mrk_sz, CREAM, "right", 175)
        self.rule(18, 797, 614, 797, 2.4)
        ft_sz = min(14.2, 452 / width(p.foot, "Bold", 1))
        self.line(p.foot, 19, 821, "Bold", ft_sz, TEAL, maxw=455)
        self.line(f"{self.index:03d}  /  {len(self.pages):03d}", 611, 822, "Code", 16, INK, "right")
        if "contents" in self.pages:
            self.link("anatomy-map" if p.slug == "contents" else "contents", 16, 799, 450, 37)

    def measure(self, scale):
        fonts = {
            "body": ("Text", 22.0, 1.24, 0, 0),
            "bullet": ("Text", 20.8, 1.22, 18, 0),
            "head": ("Title", 32.0, 1.08, 0, 0),
            "code": ("Code", 17.5, 1.26, 14, 10),
            "lead": ("Italic", 23.8, 1.18, 16, 11),
            "tip": ("Italic", 20.4, 1.21, 17, 11),
        }
        total, stack = 0, []
        for i, block in enumerate(self.pg.blocks):
            style = block[0]
            previous = self.pg.blocks[i - 1][0] if i else None
            gap = 0 if i == 0 else (3.5 if previous == "head" else 5.5 if style == "bullet" and previous == "bullet" else 12 if style in ("head", "tip", "table") else 9.5) * scale
            if style == "table":
                rows = block[1]
                col_w = 299  # 598 / 2
                hdr_sz = 16.8 * scale
                cell_sz = 16.5 * scale
                lh = cell_sz * 1.20
                pad_x, pad_y = 9, 6 * scale
                measured_rows = []
                th = 0
                for r_idx, (left_t, right_t) in enumerate(rows):
                    if r_idx == 0:
                        rh = hdr_sz * 1.55 + 8 * scale
                        measured_rows.append((True, [left_t], [right_t], hdr_sz, rh))
                        th += rh
                    else:
                        ll = simpleSplit(left_t, "Bold", cell_sz, col_w - 2 * pad_x)
                        rl = simpleSplit(right_t, "Text", cell_sz, col_w - 2 * pad_x)
                        rh = max(len(ll), len(rl)) * lh + 2 * pad_y
                        measured_rows.append((False, ll, rl, cell_sz, rh))
                        th += rh
                stack.append(("table", measured_rows, "Text", cell_sz, gap, pad_x, pad_y, th, lh))
                total += th + gap
                continue

            txt = block[1]
            font, sz, factor, pad, margin = fonts[style]
            size = sz * scale
            if style == "code":
                max_line = max(width(s, font, 1) for s in txt.splitlines())
                size = min(18.0, max(size, 13.8), (598 - 2 * pad) / max_line)
                if size < 12.2:
                    raise ValueError(f"Command too wide in {self.pg.slug}: {txt}")
            if style == "head":
                size = min(size, 595 / width(txt, font, 1))
            lines = txt.split("\n") if style == "code" else simpleSplit(txt, font, size, 596 - 2 * pad)
            line_height = size * factor
            h = line_height * len(lines) + 2 * margin
            stack.append((style, lines, font, size, gap, pad, margin, h, line_height))
            total += h + gap
        return total, stack

    def body(self):
        self.frame()
        for step in range(106, 68, -1):
            height, layout = self.measure(step / 100)
            if height <= 644:
                break
        else:
            raise ValueError(f"{self.pg.slug} overflows ({height:.0f}pt). Tighten the copy.")
        self.stats = dict(
            index=self.index,
            slug=self.pg.slug,
            scale=step,
            body_min=round(min((s[3] for s in layout if s[0] in ("body", "bullet", "table")), default=0), 2),
            code_min=round(min((s[3] for s in layout if s[0] == "code"), default=0), 2),
        )
        weight_sum = sum(1 if r[4] >= 5 else 0.28 for r in layout)
        spacing = (644 - height) / weight_sum if weight_sum else 0
        y = 135
        for style, payload, font, size, gap, pad, margin, h, lh in layout:
            y += gap + spacing * (0.28 if gap < 5 else 1)
            if style == "table":
                ty = y
                col_w = 299
                for r_idx, (is_hdr, ll, rl, rsz, rh) in enumerate(payload):
                    if is_hdr:
                        self.box(17, ty, col_w, rh, TEAL, INK, 2.0)
                        self.box(17 + col_w, ty, col_w, rh, NAVY, INK, 2.0)
                        cy = ty + rh / 2 + rsz * 0.34
                        self.line(ll[0], 17 + pad, cy, "Bold", rsz, WHITE, maxw=col_w - 2 * pad)
                        self.line(rl[0], 17 + col_w + pad, cy, "Bold", rsz, WHITE, maxw=col_w - 2 * pad)
                    else:
                        lbg = MINT if r_idx % 2 == 1 else WHITE
                        rbg = SKY if r_idx % 2 == 1 else WHITE
                        self.box(17, ty, col_w, rh, lbg, RULE, 1.2)
                        self.box(17 + col_w, ty, col_w, rh, rbg, RULE, 1.2)
                        for idx_l, t in enumerate(ll):
                            self.line(t, 17 + pad, ty + margin + idx_l * lh + (lh - rsz) / 2 + 0.80 * rsz, "Bold", rsz, TEAL, maxw=col_w - 2 * pad)
                        for idx_r, t in enumerate(rl):
                            self.line(t, 17 + col_w + pad, ty + margin + idx_r * lh + (lh - rsz) / 2 + 0.80 * rsz, "Text", rsz, INK, maxw=col_w - 2 * pad)
                    ty += rh
                # Outer crisp border around the entire 2-col table
                self.c.setLineWidth(2.2)
                self.c.setStrokeColor(HexColor(INK))
                self.c.rect(17, H - y - h, 598, h, stroke=1, fill=0)
                self.rule(17 + col_w, y, 17 + col_w, y + h, 2.0, INK)
                y += h
                continue

            if style in ("tip", "lead", "code"):
                bg = {"lead": CREAM, "tip": PEACH, "code": SKY}[style]
                if style == "tip" and self.pg.slug.endswith("-turn"):
                    bg = CREAM
                self.box(17, y, 598, h, bg, INK, 2.4)
                if style == "tip":
                    self.box(18, y + 1, 5, h - 2, RUST, None)
            fg = {"head": TEAL, "tip": BLACK}.get(style, INK)
            for row, text in enumerate(payload):
                if style == "bullet" and row == 0:
                    self.line("•", 20, y + margin + (lh - size) / 2 + 0.809 * size, "Bold", size, CORAL)
                self.line(
                    text,
                    18 + pad,
                    y + margin + row * lh + (lh - size) / 2 + 0.809 * size,
                    font,
                    size,
                    fg,
                    maxw=598 - 2 * pad,
                )
            y += h
        return self.stats

    def contents(self):
        self.frame()
        alt = ["Reading order • chapter, KCSA domain, weight and starting page"]
        chapters = self.pg.extra
        y = 136
        for i, ch in enumerate(chapters):
            row_h = 84
            bg = SKY if i % 2 == 0 else MINT
            self.box(17, y, 598, row_h - 6, bg, INK, 2.0)
            self.line(f"CH {ch.number:02d}  •  {ch.time}", 28, y + 25, "Code", 15.5, RUST)
            self.line(f"{ch.weight}%  •  {len(ch.competencies)} topics", 522, y + 25, "Bold", 15.5, TEAL, "right")
            self.line(ch.title, 28, y + 51, "Bold", 20.5, INK, maxw=485)
            sub = f"{ch.domain}  ({ch.cell_anchor})"
            sub_sz = min(13.8, 520 / width(sub, "Text", 1))
            self.line(sub, 28, y + 71, "Text", sub_sz, NAVY, maxw=522)
            target = ch.pages[0]
            self.line(str(self.pages[target]), 602, y + 48, "Code", 20.0, INK, "right")
            self.link(target, 17, y, 598, row_h - 6)
            alt.append(f"Chapter {ch.number:02d} • {ch.title} • {ch.domain} ({ch.weight}%) • page {self.pages[target]}")
            y += row_h
        for i, (slug, lab) in enumerate(
            [
                ("mock-cover", "50-Q Mock Exam"),
                ("key-01", "Answer Key"),
                ("index-1", "43-Topic Skills Index"),
                ("refs-1", "Fact-Checked Sources"),
            ]
        ):
            x, by = 17 + 304 * (i % 2), 658 + 56 * (i // 2)
            self.box(x, by, 294, 46, CREAM if i < 2 else PEACH, INK, 2.2)
            self.line(lab, x + 12, by + 30, "Bold", 18.5, INK, maxw=228)
            self.line(str(self.pages[slug]), x + 282, by + 31, "Code", 18.5, TEAL, "right")
            self.link(slug, x, by, 294, 46)
            alt.append(f"{lab} • page {self.pages[slug]}")
        self.pg.alt = "\n".join(alt)

    def skills(self):
        self.frame()
        groups = self.pg.extra
        count = sum(len(rows) for _, _, _, rows in groups)
        h = (645 - 40 * len(groups)) / count
        y = 133
        alt = ["Official KCSA competencies mapped to chapter and mock exam questions"]
        for d_id, label, pct, rows in groups:
            self.box(17, y, 598, 34, TEAL, None)
            self.line(f"{d_id}  •  {label}", 27, y + 23.5, "Bold", 17.6, WHITE, maxw=510)
            self.line(f"{pct}%", 605, y + 23.5, "Bold", 17.6, CREAM, "right")
            alt.append(f"{d_id} • {label} ({pct}%)")
            y += 35
            for i, (code, topic, ch_slug, q_nums) in enumerate(rows):
                if i % 2 == 0:
                    self.box(17, y, 598, h, SKY, None)
                center = y + h / 2 + 5.2
                self.line(code, 25, center, "Code", 14.5, RUST)
                sz = min(15.5, 390 / width(topic, "Text", 1))
                self.line(topic, 74, center, "Text", sz, INK, maxw=395)
                q_str = " ".join(f"Q{n:02d}" for n in q_nums)
                self.line(q_str, 605, center, "Code", 13.5, TEAL, "right", maxw=135)
                self.link(ch_slug, 17, y, 598, h)
                alt.append(f"{code} • {topic} • {q_str}")
                y += h
            y += 5
        self.pg.alt = "\n".join(alt)

    def sources(self):
        self.frame()
        rows = self.pg.extra
        alt = []
        h = 644 / len(rows)
        y = 134
        for i, (ref, author, topic, address) in enumerate(rows):
            if i % 2 == 0:
                self.box(17, y, 598, h, SKY, None)
            self.line(ref, 24, y + h / 2 + 5.5, "Code", 15.0, RUST, maxw=66)
            self.line(author, 90, y + h / 2 + 5.5, "Bold", 15.2, INK, maxw=145)
            size = min(17.5, 362 / width(topic, "Text", 1))
            if size < 13.5:
                raise ValueError(f"Tight source title {topic} ({size})")
            tw = self.line(topic, 238, y + h / 2 + 5.5, "Text", size, TEAL)
            self.rule(238, y + h / 2 + 8.5, 238 + tw, y + h / 2 + 8.5, 0.8, TEAL)
            self.link(address, 17, y, 598, h)
            alt.append(f"{ref} • {author} • {topic} • {address}")
            y += h
        self.pg.alt = "\n".join(alt)
