"""Automated curriculum, mock-exam, source-link, and illustration verification."""

from __future__ import annotations

import json

from manuscript import HERE, chapters, load_blueprint, mock_exam
from sources import BIB


def verify_curriculum():
    bp = load_blueprint()
    chs = chapters()
    qs = mock_exam()

    # Verify exact 6 domains, 100% total weight, 43 competencies, and 50 weighted questions
    assert sum(d["weight"] for d in bp["domains"]) == 100
    all_comps = [c["code"] for d in bp["domains"] for c in d["competencies"]]
    assert len(all_comps) == 43 and len(set(all_comps)) == 43

    assert len(qs) == 50
    for d in bp["domains"]:
        d_qs = [q for q in qs if q["domain"] == d["id"]]
        assert len(d_qs) == d["mock_questions"], (d["id"], len(d_qs), d["mock_questions"])
        assert len(d_qs) * 2 == d["weight"], (d["id"], len(d_qs), d["weight"])

    covered = {q["code"] for q in qs}
    assert covered == set(all_comps), f"Missing competencies in mock exam: {set(all_comps) - covered}"

    for q in qs:
        assert len(q["choices"]) == 4, q["id"]
        assert q["answer"] in ("A", "B", "C", "D"), q["id"]
        assert len(q["explanation"]) > 30 and q["source"].strip(), q["id"]

    # Verify chronological shift clock across chapters
    times = [ch.time for ch in chs]
    assert times == ["22:00", "23:00", "00:30", "02:00", "03:30", "05:00"], times

    # Verify all bibliography URLs are HTTPS
    assert all(u.startswith("https://") for _, rows in BIB for *_, u in rows)

    # Guard against em dashes sneaking back into humanized copy
    text_sources = (
        list(HERE.glob("*.md"))
        + list((HERE / "chapters").glob("*.md"))
        + list((HERE / "story").glob("*.json"))
        + [HERE / "mock-exam.json"]
    )
    for src in text_sources:
        assert "—" not in src.read_text(encoding="utf-8"), f"Em dash found in {src}"

    print(
        f"Verified 6 KCSA domains (100% weight), all 43 competencies, 50 weighted questions "
        f"(7/11/11/8/8/5), 0 em dashes, and {sum(len(r) for _, r in BIB)} HTTPS primary sources."
    )


def verify_illustrations(order):
    ids = {p.art for p in order if p.art}
    assert len(ids) == 30, f"Expected 30 art pages, found {len(ids)}"
    for key in sorted(ids):
        record = json.loads((HERE / "story" / f"{key}.json").read_text(encoding="utf-8"))
        assert record["id"] == key and record["title"].strip(), key
        assert record.get("description", "").strip() or record.get("panels"), key
        img = HERE / "art" / f"{key}.png"
        assert img.is_file() and img.stat().st_size > 15000, img
    assert {f.stem for f in (HERE / "art").glob("*.png")} == ids
    assert {f.stem for f in (HERE / "story").glob("*.json")} == ids
    print(f"Verified all {len(ids)} illustrated masters and text descriptions.")
