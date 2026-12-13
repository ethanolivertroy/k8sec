#!/usr/bin/env python3
"""Typeset the Issue 1 quiz, field notes and answer key from the study sources."""
from __future__ import annotations

import json
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

REPO_ROOT = Path(__file__).resolve().parent.parent
CHAR_SHEET = REPO_ROOT / "comics" / "kcsa" / "art" / "character-sheet.png"
ISSUE = CHAR_SHEET.parents[1] / "issue-01-four-cs"

W, H = 1200, 1600

FONT_SANS_BOLD = "/usr/share/fonts/truetype/quicksand/Quicksand-Bold.ttf"
FONT_SANS = "/usr/share/fonts/truetype/lato/Lato-Medium.ttf"
FONT_SERIF = "/usr/share/fonts/truetype/freefont/FreeSerif.ttf"
FONT_SERIF_BOLD = "/usr/share/fonts/truetype/freefont/FreeSerifBold.ttf"
FONT_MONO = "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf"


def load_font(path: str, size: int) -> ImageFont.FreeTypeFont:
    return ImageFont.truetype(path, size)


def draw_dashed_rect(draw: ImageDraw.ImageDraw, box: tuple[int, int, int, int], dash: int = 14, gap: int = 9, width: int = 3, color=(20, 20, 20)):
    x0, y0, x1, y1 = box
    # Top & bottom
    x = x0
    while x < x1:
        draw.line([(x, y0), (min(x + dash, x1), y0)], fill=color, width=width)
        draw.line([(x, y1), (min(x + dash, x1), y1)], fill=color, width=width)
        x += dash + gap
    # Left & right
    y = y0
    while y < y1:
        draw.line([(x0, y), (x0, min(y + dash, y1))], fill=color, width=width)
        draw.line([(x1, y), (x1, min(y + dash, y1))], fill=color, width=width)
        y += dash + gap


def draw_halftone_bar(img: Image.Image, box: tuple[int, int, int, int], step: int = 8, radius: int = 2, color=(185, 185, 185)):
    draw = ImageDraw.Draw(img)
    x0, y0, x1, y1 = box
    for y in range(y0 + step // 2, y1, step):
        offset = (step // 2) if ((y // step) % 2 == 1) else 0
        for x in range(x0 + offset, x1, step):
            draw.ellipse((x - radius, y - radius, x + radius, y + radius), fill=color)


def wrap_text(draw: ImageDraw.ImageDraw, text: str, font: ImageFont.FreeTypeFont, max_width: int) -> list[str]:
    words = text.split()
    lines: list[str] = []
    cur = ""
    for w in words:
        test = f"{cur} {w}".strip()
        if draw.textlength(test, font=font) <= max_width:
            cur = test
        else:
            if cur:
                lines.append(cur)
            cur = w
    if cur:
        lines.append(cur)
    return lines


INK = (20, 20, 20)
MUTED = (70, 70, 70)
LEFT, RIGHT = 90, 1110
WIDTH = RIGHT - LEFT
HEADING = load_font(FONT_SANS_BOLD, 26)
SMALL = load_font(FONT_SANS, 21)
BODY = load_font(FONT_SERIF, 27)
BOLD = load_font(FONT_SERIF_BOLD, 27)


def paragraph(draw, x, y, text, font, width, leading, max_lines, color=INK):
    lines = wrap_text(draw, text, font, width)
    if len(lines) > max_lines:
        raise ValueError(f"Too many lines for the page layout: {text}")
    for line in lines:
        if draw.textlength(line, font) > width:
            raise ValueError(f"Line exceeds column width: {line}")
        draw.text((x, y), line, font=font, fill=color, anchor="lt")
        y += leading
    return y


def page(number, title, subtitle, icon_box):
    img = Image.new("RGB", (W, H), "white")
    draw = ImageDraw.Draw(img)
    draw.text((W // 2, 45), "KUBE-KAT’S SECURITY COLUMN", anchor="mm", font=HEADING, fill=INK)
    draw_dashed_rect(draw, (58, 76, W - 58, H - 62), dash=16)
    draw_halftone_bar(img, (82, 98, 1118, 233), step=10, color=(200, 200, 200))
    draw.rectangle((82, 98, 1118, 233), outline=INK, width=3)
    draw.rectangle((98, 112, 945, 219), fill="white", outline=INK, width=2)
    draw.text((120, 124), title, font=load_font(FONT_SANS_BOLD, 44), fill=INK, anchor="lt")
    paragraph(draw, 121, 182, subtitle, SMALL, 805, 24, 1, MUTED)

    # Reuse the pilot's character-sheet portraits as running heads.
    with Image.open(CHAR_SHEET) as sheet:
        icon = sheet.crop(icon_box).convert("L")
    icon.thumbnail((135, 108), Image.Resampling.LANCZOS)
    draw.rectangle((962, 106, 1104, 225), fill="white", outline=INK, width=2)
    img.paste(icon, (1033 - icon.width // 2, 166 - icon.height // 2))
    draw.text((600, 1565), f"—  {number}  —     k8sec.dev    /    KCSA Manga    •    Issue 1",
              font=SMALL, fill=MUTED, anchor="mm")
    return img, draw


def save(img, name):
    out = ISSUE / "pages" / name
    out.parent.mkdir(parents=True, exist_ok=True)
    img.save(out, optimize=True)
    print(f"Typeset {out.relative_to(REPO_ROOT)}")


def quiz_pages(questions):
    quiz, q = page(9, "KUBE-KAT’S POP QUIZ", "Choose one answer per case. Check your reasoning on page 11.",
                   (296, 354, 427, 496))
    key, a = page(11, "CASE CLOSED!", "Give yourself a point if you can explain why the control works.",
                  (285, 542, 433, 677))
    if len(questions) != 6:
        raise ValueError("This spread has room for six cases")
    for number, item in enumerate(questions, 1):
        choices, answer = item["choices"], item["answer"]
        if len(choices) != 3 or answer not in ("A", "B", "C"):
            raise ValueError(f"Check choices and answer for case {number}")
        y = 259 + (number - 1) * 203
        for draw, label in ((q, f"{number:02}"), (a, f"{number} / {answer}")):
            draw.rectangle((LEFT, y, LEFT + 83, y + 45), fill=INK)
            draw.text((LEFT + 41, y + 21), label, font=HEADING, anchor="mm", fill="white")
            draw.line((LEFT, y + 186, RIGHT, y + 186), fill=INK, width=2)

        x = LEFT + 103
        pen = paragraph(q, x, y, item["question"], BOLD, RIGHT - x, 30, 3) + 3
        for letter, choice in zip("ABC", choices):
            q.text((x, pen), letter, font=load_font(FONT_SANS_BOLD, 21), fill=INK, anchor="lt")
            paragraph(q, x + 36, pen, choice, load_font(FONT_SERIF, 25), RIGHT - x - 36, 28, 1)
            pen += 28
        a.text((x, y), item["topic"].upper(), fill=INK, font=HEADING, anchor="lt")
        paragraph(a, x, y + 36, item["explanation"], BODY, RIGHT - x, 29, 4)
        a.text((x, y + 155), item["source"], font=SMALL, fill=MUTED, anchor="lt")

    q.text((600, 1496), "YOUR PICKS       1 ____       2 ____       3 ____       4 ____       5 ____       6 ____",
           font=SMALL, anchor="mm", fill=INK)
    a.text((600, 1496), "One last check. Which evidence on page 3 tied the miner to image B?",
           font=BOLD, anchor="mm", fill=INK)
    save(quiz, "page-09-quiz.png")
    save(key, "page-11-answers.png")


def field_notes():
    img, draw = page(10, "SORA’S FIELD NOTES", "Overview of Cloud Native Security   /   14% of the KCSA exam",
                     (765, 540, 899, 679))
    draw.text((LEFT, 264), "THE 4Cs   /   WHAT WOULD YOU CHECK?", font=HEADING, fill=INK, anchor="lt")
    rows = [
        ("Cloud", "On EKS, AWS runs the control plane. Your team still chooses workload permissions. Can a Pod reach the EC2 node’s metadata service?"),
        ("Cluster", "Check API permissions with RBAC and Pod traffic with NetworkPolicy. Namespaces scope resources but leave traffic open by default."),
        ("Container", "Limit registry writers. Pin an approved digest, verify the signer and check build provenance. Scan for known flaws and rebuild with fixes."),
        ("Code", "Validate input and bind SQL parameters. Use TLS in transit. Check dependencies for known flaws and keep credentials out of source control."),
    ]
    for i, (layer, text) in enumerate(rows):
        y = 309 + 85 * i
        draw.rectangle((LEFT, y, RIGHT, y + 85), fill="white" if i % 2 == 0 else "#f2f2f2", outline=INK, width=2)
        draw.rectangle((LEFT, y, LEFT + 170, y + 85), fill=INK)
        draw.text((LEFT + 85, y + 41), layer, anchor="mm", font=HEADING, fill="white")
        paragraph(draw, LEFT + 189, y + 14, text, load_font(FONT_SERIF, 25), WIDTH - 202, 30, 2)

    draw.text((LEFT, 682), "ONE LINUX POD   /   WHICH SETTINGS APPLY WHERE?", font=HEADING, fill=INK, anchor="lt")
    paragraph(draw, LEFT, 723, "Study example only. Replace the fictional image and digest. Use an image that supports UID 10001 and a read-only root filesystem.", BODY, WIDTH, 30, 2)
    draw.rectangle((LEFT, 798, RIGHT, 1285), fill="#f3f3f3", outline=INK, width=2)
    draw.rectangle((LEFT, 798, LEFT + 10, 1285), fill=INK)
    lines = (ISSUE / "pod.yaml").read_text(encoding="utf-8").splitlines()
    mono = load_font(FONT_MONO, 20)
    for i, line in enumerate(lines):
        # A long digest can use smaller type, but indentation must stay on the YAML grid.
        content = line.lstrip(" ")
        indent = (len(line) - len(content)) * mono.getlength(" ")
        font = load_font(FONT_MONO, 16) if content.startswith("image:") else mono
        y = 815 + 22 * i
        if indent + draw.textlength(content, font) > WIDTH - 36 or y + 21 > 1285:
            raise ValueError(f"Pod manifest exceeds available space at {line!r}")
        draw.text((LEFT + 22 + indent, y), content, font=font, fill=INK, anchor="lt")

    paragraph(draw, LEFT, 1306, "The Pod sets defaults for user ID, non-root execution and seccomp. A container can override shared fields. Here the container blocks privilege escalation, makes its root filesystem read-only and drops all Linux capabilities.", BODY, WIDTH, 30, 3)
    draw.line((LEFT, 1405, RIGHT, 1405), fill=INK, width=2)
    paragraph(draw, LEFT, 1424, "A CIS Benchmark gives configuration guidance. To test a control, try a connection you expect to work and one you expect to fail. A passing scan alone cannot show both.", BOLD, WIDTH, 30, 3)
    save(img, "page-10-column.png")


if __name__ == "__main__":
    quiz_pages(json.loads((ISSUE / "quiz.json").read_text(encoding="utf-8")))
    field_notes()
