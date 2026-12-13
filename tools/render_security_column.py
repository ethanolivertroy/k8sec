"""Typeset the Flight 43 notes, memory exercises and practice from their text sources.

The comic builder consumes one page at a time. Paragraphs must fit the defined
boxes at readable type sizes. Never truncate an answer to fit the artwork.
"""
from __future__ import annotations

from collections import Counter
from functools import lru_cache
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont, ImageOps

W, H = 1264, 1680
INK = "#101724"
GOLD = "#ffe16d"
NAVY = "#183965"
SKY = "#c8edfb"
WHITE = "#ffffff"
L, R = 56, W - 56
FONTS = {
    "round": "quicksand/Quicksand-Bold.ttf",
    "black": "lato/Lato-Black.ttf",
    "bold": "lato/Lato-Bold.ttf",
    "body": "lato/Lato-Medium.ttf",
    "mono": "dejavu/DejaVuSansMono.ttf",
}


@lru_cache(maxsize=128)
def font(style, size):
    return ImageFont.truetype("/usr/share/fonts/truetype/" + FONTS[style], size)


def lines(text, face, width):
    out = []
    for para in text.splitlines():
        if face.path.endswith("Mono.ttf"):
            out.append(para)
            continue
        row = ""
        for word in para.split():
            proposal = f"{row} {word}" if row else word
            if row and face.getlength(proposal) > width:
                out.append(row)
                row = word
            else:
                row = proposal
        out.append(row)
    return out


PORTRAITS = Path(__file__).resolve().parents[1] / "comics/kcsa/art/flight/passengers.png"
# The passenger sheet has two rows, read from left to right. Keep the same face
# on every page of an activity so that it works as a cue in monochrome too.
CREW = {"Field notes": 0, "Answer key": 1, "Memory palace": 2,
        "Choose one answer": 3, "Case file": 4, "Contents": 5,
        "How to read": 0, "Practice": 3, "Scorecard": 1}


@lru_cache(maxsize=6)
def portrait(index):
    row, col = divmod(index, 3)
    with Image.open(PORTRAITS) as sheet:
        w, h = sheet.width / 3, sheet.height / 2
        cell = col * w, row * h, (col + 1) * w, (row + 1) * h
        return sheet.resize((148, 148), Image.Resampling.LANCZOS, box=cell).convert("RGB")


class Page:
    """A single portrait sheet with a ticket header and a six-stop progress strip."""

    def __init__(self, heading, title, foot, number=0, stop=None):
        self.image = Image.new("RGB", (W, H), WHITE)
        self.draw = d = ImageDraw.Draw(self.image)
        self.ink = stop["ink"] if stop else NAVY
        self.paper = stop["paper"] if stop else SKY
        self.words = []
        self.title = title
        self.heading = heading
        d.rectangle((0, 0, W, 201), self.paper)
        for y in range(10, 201, 22):
            for x in range(848 + (y // 22 % 2) * 11, W, 22):
                d.ellipse((x, y, x + 7, y + 7), WHITE)
        d.rectangle((0, 197, W, 202), INK)
        d.rounded_rectangle((L, 28, 293, 84), 23, fill=INK)
        self.label("FLIGHT 43", L + 118, 55, 33, 210, WHITE, "mm")
        self.label(heading.upper(), 317, 55, 33, 700, INK)
        self.label(title, L, 134, 70, 965, INK, style="round")
        d.rounded_rectangle((1046, 20, 1214, 188), 24, INK)
        d.rounded_rectangle((1040, 14, 1208, 182), 24, WHITE, INK, 4)
        section_name = heading.rsplit("/", 1)[-1].strip()
        self.image.paste(portrait(CREW[section_name]), (1050, 24))
        for x in range(L, R - 6, 25):
            d.line((x, H - 97, x + 12, H - 97), INK, 3)
        if number:
            for i in range(1, 7):
                x = L + (i - 1) * 49
                d.ellipse((x, H - 70, x + 37, H - 33),
                          self.ink if i == number else WHITE, INK, 2)
                self.label(str(i), x + 19, H - 52, 25, 30,
                           WHITE if i == number else INK, "mm")
        else:
            self.label("K8SEC.DEV", L, H - 52, 29, 270)
        self.label(foot, R, H - 52, 32, 832, INK, "rm")
        self.words = [heading, title]

    def label(self, text, x, y, size, width, color=INK, anchor="lm", style="black"):
        for pts in range(size, min(27, size) - 1, -1):
            face = font(style, pts)
            if face.getlength(text) <= width:
                self.draw.text((x, y), text, color, face, anchor)
                self.words.append(text)
                return
        raise ValueError(f"{self.title} label too wide: {text}")

    def paragraph(self, text, box, size=42, style="body", minimum=37, color=INK):
        x, y, right, bottom = box
        for pts in range(size, minimum - 1, -1):
            face = font(style, pts)
            rows = lines(text, face, right - x)
            leading = round(pts * 1.24)
            if len(rows) * leading > bottom - y:
                continue
            if any(face.getlength(row) > right - x for row in rows):
                continue
            for row in rows:
                self.draw.text((x, y + pts), row, color, face, anchor="ls")
                y += leading
            self.words.append(text)
            return y
        raise ValueError(f"{self.title} overflow in {box}: {text}")

    def panel(self, box, fill=WHITE):
        x, y, r, b = box
        self.draw.rounded_rectangle((x + 6, y + 7, r + 6, b + 7), 23, INK)
        self.draw.rounded_rectangle(box, 23, fill, INK, 4)

    def badge(self, text, x, y, width=92, color=None):
        self.draw.rounded_rectangle((x, y, x + width, y + 57), 15,
                                    color or self.ink, INK, 3)
        self.label(text, x + width // 2, y + 28, 36, width - 12, WHITE, "mm")

    def picture(self, path, box):
        x, y, right, bottom = box
        with Image.open(path) as src:
            art = ImageOps.contain(src, (right - x, bottom - y), Image.Resampling.LANCZOS)
            self.image.paste(art, ((x + right - art.width) // 2, (y + bottom - art.height) // 2))

    def result(self, kind, nav=None):
        return {"title": self.title, "kind": kind, "alt": "\n".join(self.words),
                "nav": nav, "image": self.image}


def section(stop, n, label, title, foot):
    return Page(f"{n:02}   /   {stop['place']}   /   {label}", title, foot, n, stop)


def notes(page, cards):
    if not 1 <= len(cards) <= 3:
        raise ValueError("A field sheet holds one to three entries")
    for pos, (code, cue, text) in enumerate(cards):
        y = 243 + pos * 448
        page.panel((L, y, R, y + 416))
        page.badge(code, L + 25, y + 24, 103)
        page.label(cue, L + 151, y + 51, 46, R - L - 175)
        page.paragraph(text, (L + 34, y + 94, R - 31, y + 392), 44)
    return page


def quiz_card(page, case, i, y, show_answer):
    page.panel((L, y, R, y + 416))
    x = L + 124
    if show_answer:
        page.badge(f"{i:02}   {case['answer']}", L + 24, y + 23, 140)
        page.label(case["topic"], L + 185, y + 51, 45, 903)
        choice = case["choices"]["ABC".index(case["answer"])]
        page.label(choice, L + 33, y + 117, 41, R - L - 66, page.ink, style="black")
        page.paragraph(case["explanation"], (L + 33, y + 152, R - 33, y + 343), 40)
        line = case["source"]
        if "issue" in case:
            line = f"Stop {case['issue']:02}   /   {line}"
        page.label(line, L + 33, y + 374, 32, R - L - 60, page.ink, style="bold")
        return

    page.badge(f"{i:02}", L + 22, y + 23, 80)
    for size in range(41, 35, -1):
        leading = round(size * 1.24)
        q_lines = lines(case["question"], font("black", size), R - 28 - x)
        a_lines = [lines(a, font("body", size), R - 93 - x) for a in case["choices"]]
        height = (len(q_lines) + sum(map(len, a_lines))) * leading + 32
        if height <= 375:
            break
    else:
        raise ValueError(f"Question {i} is too long for a quiz card")
    start = y + (416 - height) // 2
    pen = page.paragraph(case["question"], (x, start, R - 28, y + 400),
                         size, "black", size) + 18
    for letter, choice in zip("ABC", case["choices"], strict=True):
        page.label(letter, x, pen + leading // 2, size, 56, page.ink)
        pen = page.paragraph(choice, (x + 65, pen, R - 28, y + 401), size, "body", size) + 7


def practice(cases, n=0, stop=None):
    """Keep the entire answer key behind the questions, including in the EPUB TOC."""
    for reveal in (False, True):
        for start in range(0, len(cases), 3):
            end = min(start + 3, len(cases))
            label = "Answer key" if reveal else "Choose one answer"
            title = ("Case closed!" if reveal else "Kube-Kat’s pop quiz") if n else (
                "Results" if reveal else "Return flight")
            title += f"   /   {start + 1}–{end}"
            foot = "Explain your choice before turning the page."
            if reveal:
                foot = "What makes each other option wrong?"
            elif end == len(cases):
                foot = "Lock in your picks. The answer key is next."
            if n:
                page = section(stop, n, label, title, foot)
            else:
                page = Page(f"Mixed practice    /    {label}", title, foot)
            for pos, case in enumerate(cases[start:end]):
                quiz_card(page, case, start + pos + 1, 243 + pos * 448, reveal)
            if end - start == 2:
                page.panel((L, 1140, R, 1555), page.paper)
                page.label("One last thing…", L + 35, 1220, 51, 1070)
                text = ("Add up your correct answers by stop. Which place needs another visit?"
                        if reveal else "Put a star beside each guess. A lucky answer still deserves a second look.")
                page.paragraph(text, (L + 35, 1295, R - 40, 1530), 46, "bold")
            nav = None
            if start == 0:
                nav = "Answers" if reveal else "Quiz"
            if not n and (start == 0 or start % 12 == 0):
                nav = title
            yield page.result("answers" if reveal else "quiz", nav)


def memory_exercise(stop, n, study, postcard):
    page = section(stop, n, "Memory palace", "Close the book", "Answer out loud. Then turn the page.")
    page.picture(postcard, (L, 232, R, 675))
    page.words.append(" / ".join(study["props"]))
    page.paragraph(study["walk"], (L + 15, 699, R - 10, 922), 43, "bold")
    for pos, text in enumerate(study["recall"]):
        y = 946 + pos * 207
        page.panel((L, y, R, y + 176))
        page.badge(str(pos + 1), L + 25, y + 58, 68)
        page.paragraph(text, (L + 121, y + 24, R - 25, y + 162), 42, "black")
    yield page.result("recall", "Memory walk")

    page = section(stop, n, "Memory palace", "Open your eyes", "Next up    /    Six cases to solve")
    page.panel((L, 248, R, 502), page.paper)
    page.label("BAO’S BOARDING PASS", L + 34, 305, 32, 1030, page.ink)
    page.paragraph(f"“{study['punch']}”", (L + 34, 353, R - 30, 485), 49, "black")
    for pos, text in enumerate(study["reveal"]):
        y = 556 + pos * 337
        page.badge(str(pos + 1), L, y, 72)
        page.paragraph(text, (L + 109, y, R, y + 282), 45)
        if pos < 2:
            page.draw.line((L, y + 301, R, y + 301), INK, 3)
    yield page.result("reveal")


def case_file(n, stop, lab):
    page = section(stop, n, "Case file", lab["title"], "Excerpts only    /    Compare both before you move on.")
    page.paragraph(lab["question"], (L, 238, R, 393), 46, "bold")
    for pos, entry in enumerate(lab["blocks"]):
        y = 410 + 580 * pos
        page.panel((L, y, R, y + 545), page.paper)
        page.label(entry["cue"], L + 34, y + 55, 45, 1060)
        code = entry["code"]
        count = len(code.splitlines())
        page.draw.rounded_rectangle((L + 28, y + 101, R - 29, y + 379), 12, WHITE, INK, 3)
        top = y + 239 - count * 22
        page.paragraph(code, (L + 52, top, R - 46, y + 376), 36, "mono", 34)
        page.paragraph(entry["text"], (L + 34, y + 386, R - 34, y + 533), 39, "bold", 36)
    return page.result("case", "Case file")


def study_pages(n, stop, study, cases, postcard):
    for pos, entry in enumerate(study["pages"], 1):
        p = section(stop, n, "Field notes", entry["title"],
                    f"{stop['weight']}% of KCSA    /    Notes {pos} of {len(study['pages'])}")
        notes(p, [(f"{n}.{card['topic']}", card["cue"], card["text"]) for card in entry["cards"]])
        yield p.result("notes", "Field notes" if pos == 1 else None)
    yield case_file(n, stop, study["lab"])
    yield from memory_exercise(stop, n, study, postcard)
    yield from practice(cases, n, stop)


def welcome():
    p = Page("Preflight   /   How to read", "Build your memory palace",
             "Read panels left to right, then down.")
    notes(p, [
        ("01", "Takeoff   /   Pick a route",
         "Picture the airport on the previous page. Walk the six stops in order. At each one, make the strange object move. Hear the piano hit the bag sizer. What did that sound mean?"),
        ("02", "Cruise   /   Close the book",
         "After each story, study Sora’s notes and the case file. Pause on the picture. Say the answers from memory before turning the page. Write down your six quiz picks and flag any guesses."),
        ("03", "Return   /   Come back later",
         "After a break, walk the airport again without the map. Try the 50 mixed cases. Use the key to revisit missed stops. Tomorrow, start with any starred cases before rereading the notes."),
    ])
    return p.result("guide", "How to use the palace")


def directory(stops, starts, back):
    p = Page("Departures   /   Contents", "Six stops to remember", "Numbers refer to this complete edition.")
    for i, (stop, start) in enumerate(zip(stops, starts, strict=True), 1):
        y = 243 + (i - 1) * 182
        p.panel((L, y, R, y + 152), stop["paper"])
        p.badge(f"{i:02}", L + 26, y + 45, 93, stop["ink"])
        p.label(stop["place"], L + 147, y + 46, 46, 800)
        p.label(f"{stop['domain']}   /   {stop['weight']}%", L + 148, y + 106,
                35, 822, style="bold")
        p.label(f"p. {start}", R - 29, y + 74, 39, 140, anchor="rm")
    p.panel((L, 1345, R, 1550), GOLD)
    p.label("Return flight", L + 34, 1410, 51, 801)
    p.label("50 mixed questions   /   Key and scorecard", L + 35, 1488, 39, 907, style="bold")
    p.label(f"p. {back}", R - 28, 1440, 41, 143, anchor="rm")
    return p.result("contents", "Departures")


def return_flight(answer_start):
    p = Page("Return flight   /   Practice", "Fifty cases before landing",
             "Original practice for independent study.")
    notes(p, [
        ("01", "Find a scrap of paper",
         "Number it from 1 to 50. Use the back of a receipt if the ducks left you one. Choose the single best answer to each question. Add a star if you guessed."),
        ("02", "Put away the map",
         "The six stops are mixed. Each of the 43 topics appears at least once. The number of cases per stop follows the published domain weights. This exercise uses original scenarios."),
        ("03", f"Check your picks on page {answer_start}",
         "Give yourself one point per correct answer. Mark missed and guessed cases by stop. Explain why the two other options fail. The scorecard helps you choose what to read again."),
    ])
    return p.result("guide", "Return flight · instructions")


def scorecard(stops, cases):
    totals = Counter(q["issue"] for q in cases)
    p = Page("Return flight   /   Scorecard", "Where will you go back?",
             "A practice score is a study guide. It cannot predict a pass.")
    for n, s in enumerate(stops, 1):
        y = 241 + 170 * (n - 1)
        p.panel((L, y, R, y + 142), s["paper"])
        p.badge(f"{n:02}", L + 24, y + 43, 95, s["ink"])
        p.label(s["place"], L + 145, y + 45, 43, 765)
        nums = "    ".join(str(i) for i, q in enumerate(cases, 1) if q["issue"] == n)
        p.label(nums, L + 145, y + 100, 34, 740, style="bold")
        p.label(f"___ / {totals[n]}", R - 34, y + 69, 41, 192, anchor="rm")
    p.label("YOUR SCORE", L + 7, 1329, 41, 722)
    p.label(f"______ / {len(cases)}", R - 18, 1325, 48, 340, anchor="rm")
    p.paragraph("Compare the fraction you missed at each stop. Revisit the weakest one first. After a break, answer its starred questions from memory.",
                (L + 6, 1394, R, 1556), 41)
    return p.result("score", "Scorecard by stop")
