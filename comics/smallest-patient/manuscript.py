"""Build the complete reading order for The Smallest Patient (KCSA Edition)."""

from __future__ import annotations

import json
import re
from dataclasses import dataclass

from layout import HERE, Sheet, blocks


@dataclass
class Chapter:
    number: int
    domain_id: str
    title: str
    time: str
    domain: str
    weight: int
    cell_anchor: str
    cluster_anchor: str
    pages: list[str]
    turn_after: str
    competencies: list[dict]
    notes: list[Sheet]

    @property
    def id(self):
        return f"{self.number:02d}"


def load_blueprint():
    return json.loads((HERE / "blueprint.json").read_text(encoding="utf-8"))


def chapters() -> list[Chapter]:
    bp = load_blueprint()
    result = []
    for d in bp["domains"]:
        path = HERE / "chapters" / f"{d['chapter']:02d}.md"
        main, *sections = path.read_text(encoding="utf-8").split("\n## ")
        name, fields = main.splitlines()
        time, num_s, goals = fields.split(" | ")
        assert int(num_s) == d["chapter"]
        assert goals.split() == [c["code"] for c in d["competencies"]], (d["id"], goals)
        ch = Chapter(
            number=d["chapter"],
            domain_id=d["id"],
            title=d["title"],
            time=time,
            domain=d["domain"],
            weight=d["weight"],
            cell_anchor=d["cell_anchor"],
            cluster_anchor=d["cluster_anchor"],
            pages=d["pages"],
            turn_after=d["turn_after"],
            competencies=d["competencies"],
            notes=[],
        )
        for i, section in enumerate(sections):
            heading, content = section.split("\n", 1)
            assert bool(i) != (heading == "Your turn"), (path, i, heading)
            slug = f"ch{ch.id}-" + ("turn" if i == 0 else str(i))
            label = f"{time}   /   CH {ch.id}   /   {d['domain'].upper()}"
            mark = f"KCSA   /   {d['weight']}%" if i == 0 else f"FIELD NOTES   {i}/{len(sections) - 1}"
            footer = f"{d['id']}  •  {d['cluster_anchor'].upper()}"
            ch.notes.append(Sheet(slug, heading, label, mark, footer, blocks(content)))
        assert len(ch.notes) >= 4
        result.append(ch)
    assert len(result) == 6
    return result


def mock_exam():
    qs = json.loads((HERE / "mock-exam.json").read_text(encoding="utf-8"))
    assert [q["id"] for q in qs] == list(range(1, 51))
    return qs


def sections(file):
    return [s.split("\n", 1) for s in re.split("^## ", (HERE / file).read_text(encoding="utf-8"), flags=re.M)[1:]]


def art(ident, nav=""):
    data = json.loads((HERE / "story" / f"{ident}.json").read_text(encoding="utf-8"))
    path = HERE / "art" / f"{ident}.png"
    assert path.is_file() and path.stat().st_size > 10000, path
    return Sheet(
        ident,
        data["title"],
        "",
        "",
        nav=nav,
        art=ident,
        alt="\n".join(data.get("panels", [data["description"]])),
    )


def reading_order(text_proof=False):
    from sources import BIB

    chs = chapters()
    qs = mock_exam()
    opening = sections("front.md")
    closing = sections("back.md")
    order = []

    def illustration(slug, nav=""):
        if text_proof:
            return Sheet(slug, slug, "", "", nav=nav, art=slug)
        return art(slug, nav)

    def intro(key, entry, ribbon, tag, footer="THE SMALLEST PATIENT    /    CELL TO CLUSTER", toc=True):
        title, content = entry
        return Sheet(key, title, ribbon, tag, footer, blocks(content), title if toc else "")

    order.append(illustration("cover", "The Smallest Patient"))
    order.append(intro("letter", opening[0], "CELL TO CLUSTER", "KCSA   /   43 TOPICS"))
    order.append(illustration("anatomy-map", "Cell vs. Cluster Anatomy Map"))
    order.append(intro("master-table", opening[1], "SIDE-BY-SIDE REFERENCE", "ORGANELLES <-> K8S"))
    order.append(
        Sheet(
            "contents",
            "Shift Briefing",
            "SIX DOMAINS    /    43 COMPETENCIES",
            "22:00 – 06:00",
            "TAP HERE TO OPEN THE CELL vs. CLUSTER ANATOMY MAP",
            nav="Contents",
            custom="contents",
            extra=chs,
        )
    )

    for ch in chs:
        for idx, page_id in enumerate(ch.pages):
            nav_label = f"Ch {ch.id} • {ch.title} ({ch.weight}%)" if idx == 0 else ""
            order.append(illustration(page_id, nav_label))
            if page_id == ch.turn_after:
                order.append(ch.notes[0])
        order.extend(ch.notes[1:])

    order.append(illustration("mock-cover", "50-Question KCSA Mock Exam"))
    order.append(intro("exam-rules", closing[0], "CODE BLUE DRILL", "90 MINUTES"))

    # 50 weighted KCSA questions: 2 per page -> 25 clean, spacious, ultra-readable exam pages!
    # Wait: let's check 2 per page vs 3 per page! 2 questions per page with 4 choices each gives
    # huge readable type on a 7-inch Kobo Libra Colour! Let's check total page count:
    # 25 question pages + 17 answer key pages (3 per page) = ~100 pages total — super clean!
    for j in range(0, 50, 2):
        subset = qs[j : j + 2]
        label = f"Questions {j + 1:02d}–{j + 2:02d}"
        cards = []
        for q in subset:
            cards.append(("head", f"Q{q['id']:02d}  /  {q['code']}  •  Chapter {q['chapter']:02d}"))
            cards.append(("body", q["question"]))
            for letter, choice in zip("ABCD", q["choices"], strict=True):
                cards.append(("bullet", f"{letter}. {choice}"))
        foot = "NEXT PAGE FOR MORE QUESTIONS" if j < 48 else "STOP HERE BEFORE CHECKING THE ANSWER KEY"
        order.append(
            Sheet(
                f"q-{j + 1:02d}",
                label,
                f"KCSA MOCK EXAM    /    QUESTIONS {j + 1:02d}–{j + 2:02d}",
                f"{j // 2 + 1} OF 25",
                foot,
                cards,
                "Mock Exam Questions" if j == 0 else "",
            )
        )

    # Answer key: 3 explanations per page -> 17 crisp pages
    for j in range(0, 50, 3):
        subset = qs[j : j + 3]
        first_id, last_id = subset[0]["id"], subset[-1]["id"]
        cards = []
        for q in subset:
            cards.append(("head", f"Q{q['id']:02d}  •  Answer {q['answer']}  ({q['code']} / Ch {q['chapter']:02d})"))
            cards.append(("body", f"{q['explanation']}  [{q['source']}]"))
        order.append(
            Sheet(
                f"key-{first_id:02d}",
                f"Answers {first_id:02d}–{last_id:02d}",
                "KCSA ANSWER KEY    /    EXPLANATIONS",
                f"{j // 3 + 1} OF 17",
                "TAP FOOTER TO RETURN TO CONTENTS",
                cards,
                "Answer Key" if j == 0 else "",
            )
        )

    order.append(intro("scorecard", closing[1], "WEIGHTED SCORECARD", "100 POINTS"))

    # Skills Index: 43 competencies split cleanly across 2 pages (D1+D2+D3 = 25 -> split D1+D2=17, D3+D4+D5+D6=26 -> better: 3 pages! D1+D2=17, D3+D4=15, D5+D6=11!)
    q_by_code = {}
    for q in qs:
        q_by_code.setdefault(q["code"], []).append(q["id"])
    for ch in chs:
        for comp in ch.competencies:
            assert comp["code"] in q_by_code, f"Missing mock question for {comp['code']}"

    groups_plan = [("D1", "D2"), ("D3", "D4"), ("D5", "D6")]
    for part_i, d_ids in enumerate(groups_plan, 1):
        lookup = []
        for ch in chs:
            if ch.domain_id in d_ids:
                rows = [
                    (c["code"], c["name"], ch.pages[0], q_by_code[c["code"]])
                    for c in ch.competencies
                ]
                lookup.append((ch.domain_id, ch.domain, ch.weight, rows))
        order.append(
            Sheet(
                f"index-{part_i}",
                "43-Topic Skills Index",
                "OFFICIAL KCSA CURRICULUM    /    TAP ANY ROW",
                f"PART {part_i} OF 3",
                "COMPETENCY CODE   •   MOCK EXAM QUESTIONS ON RIGHT",
                nav="43-Topic Skills Index" if part_i == 1 else "",
                custom="skills",
                extra=lookup,
            )
        )

    for j, (name, rows) in enumerate(BIB, 1):
        order.append(
            Sheet(
                f"refs-{j}",
                name,
                "FACT-CHECKED SOURCES",
                f"{j} OF {len(BIB)}",
                "TAP ANY ROW IN PDF TO OPEN PRIMARY SOURCE",
                nav="Sources" if j == 1 else "",
                custom="sources",
                extra=rows,
            )
        )

    order.append(intro("walk-back", closing[2], "SUNRISE RECAP", "06 DOMAINS"))
    order.append(illustration("end", "06:00 • Shift Complete"))
    assert len({p.slug for p in order}) == len(order)
    return order
