#!/usr/bin/env python3
# /// script
# requires-python = ">=3.10"
# dependencies = ["pillow>=10", "pyyaml", "kubernetes-validate>=1.34"]
# ///
"""Offline regression checks for the curriculum, examples, guides and published books."""
from __future__ import annotations

import io
import json
import re
import zipfile
from collections import Counter
from pathlib import Path
from xml.etree import ElementTree as ET

import kubernetes_validate
import yaml
from PIL import Image

from render_comic_guides import guides

ROOT = Path(__file__).resolve().parents[1] / "comics" / "kcsa"


def read(path):
    return json.loads(path.read_text(encoding="utf-8"))


def schema(obj):
    kubernetes_validate.validate(obj, "1.34.0", strict=True)


def check_examples(stops):
    """Supply surrounding, illustrative objects so the printed excerpts can be checked."""
    pod = yaml.safe_load((ROOT / stops[0]["slug"] / "pod.yaml").read_text())
    schema(pod)
    container = pod["spec"]["containers"][0]
    assert re.fullmatch(r"example.org/w@sha256:[a-f0-9]{64}", container["image"])
    for n, stop in enumerate(stops[:5], 1):
        lab = read(ROOT / stop["slug"] / "study.json")["lab"]
        for pos, entry in enumerate(lab["blocks"]):
            fields = yaml.safe_load(entry["code"])
            if n == 1:
                target = container if pos else pod["spec"]
                assert all(target[k] == value for k, value in fields.items())
            elif n == 2:
                node = {"name": "flight", "image": "example.org/flight", **fields}
                schema({"apiVersion": "v1", "kind": "Pod", "metadata": {"name": "trip"},
                        "spec": {"containers": [node]}})
            elif n == 3:
                assert len(fields["from"]) == 1 + pos
                schema({"apiVersion": "networking.k8s.io/v1", "kind": "NetworkPolicy",
                        "metadata": {"name": "test", "namespace": "gate"},
                        "spec": {"podSelector": {}, "ingress": [fields]}})
            elif n == 4:
                schema({"apiVersion": "v1", "kind": entry["cue"],
                        "metadata": {"name": "ducks"}, **fields})
            elif n == 5:
                hook = {"name": "test.example.org", "sideEffects": "None",
                        "admissionReviewVersions": ["v1"],
                        "clientConfig": {"url": "https://example.org/check"}, **fields}
                schema({"apiVersion": "admissionregistration.k8s.io/v1",
                        "kind": "ValidatingWebhookConfiguration",
                        "metadata": {"name": "test"}, "webhooks": [hook]})


def check_study(stops, mixed):
    refs = read(ROOT / "references.json")
    assert [s["weight"] for s in stops] == [14, 22, 22, 16, 16, 10]
    assert sum(len(s["topics"]) for s in stops) == 43
    assert len(mixed) == 50
    assert Counter(q["issue"] for q in mixed) == {
        n: s["weight"] // 2 for n, s in enumerate(stops, 1)
    }
    questions = []
    for n, stop in enumerate(stops, 1):
        folder = ROOT / stop["slug"]
        manifest = read(folder / "issue.json")
        issue = manifest["issue"]
        assert (issue["number"], issue["domain"], issue["exam_weight"]) == (
            n, stop["domain"], f"{stop['weight']}%")
        study = read(folder / issue["study"])
        cards = [c for page in study["pages"] for c in page["cards"]]
        expected = set(range(1, len(stop["topics"]) + 1))
        assert len(manifest["pages"]) == 10
        assert {card["topic"] for card in cards} == expected
        assert {q["objective"] for q in mixed if q["issue"] == n} == expected
        assert len(study["recall"]) == len(study["reveal"]) == 3
        assert (folder / issue["postcard"]).is_file()
        for i, page in enumerate(manifest["pages"], 1):
            assert page["number"] == i and page["alt"]
            assert set(page["objectives"]) <= expected
            for key in ("file", "mono_file"):
                if key in page:
                    assert (folder / page[key]).is_file(), page[key]
        for card in cards + study["lab"]["blocks"]:
            assert card["refs"] and all(refs[k]["url"].startswith("https://") for k in card["refs"])
        cases = read(folder / issue["quiz"])
        assert len(cases) == 6 and {q["answer"] for q in cases} == {"A", "B", "C"}
        questions.extend(cases)
    questions.extend(mixed)
    assert len(set(q["question"] for q in questions)) == 86
    for q in questions:
        assert len(q["choices"]) == len(set(q["choices"])) == 3
        assert q["answer"] in ("A", "B", "C")
        assert q["url"].startswith("https://") and q["source"] and q["explanation"]
    for path, content in guides(ROOT):
        assert path.read_text(encoding="utf-8") == content, f"Refresh {path} with --publish"
    return questions


def check_material(text, stops):
    """Catch stale notes and reveal pages even when the answer keys still match."""
    for stop in stops:
        folder = ROOT / stop["slug"]
        manifest = read(folder / "issue.json")
        study = read(folder / manifest["issue"]["study"])
        first = text.index(manifest["pages"][0]["alt"])
        assert text[first:first + 10] == [p["alt"] for p in manifest["pages"]]
        for offset, page in enumerate(study["pages"], 10):
            assert all(card["text"] in text[first + offset] for card in page["cards"])
        lab = first + 10 + len(study["pages"])
        for block in study["lab"]["blocks"]:
            assert block["code"] in text[lab] and block["text"] in text[lab]
        assert study["walk"] in text[lab + 1]
        assert all(q in text[lab + 1] for q in study["recall"])
        assert all(a in text[lab + 2] for a in study["reveal"])


def check_book(path, mono, questions):
    with zipfile.ZipFile(path) as book:
        assert not book.testzip()
        assert book.namelist()[0] == "mimetype"
        assert book.getinfo("mimetype").compress_type == zipfile.ZIP_STORED
        assert book.read("mimetype") == b"application/epub+zip"
        opf = ET.fromstring(book.read("OEBPS/content.opf"))
        items = {e.get("id"): e.get("href") for e in opf.findall(".//{*}item")}
        assert all("OEBPS/" + href in book.namelist() for href in items.values())
        props = {m.get("property"): m.text for m in opf.findall(".//{*}meta")}
        assert props["rendition:layout"] == "pre-paginated"
        assert props["rendition:spread"] == "none"
        assert props["rendition:orientation"] == "portrait"
        spine = [items[e.get("idref")] for e in opf.findall(".//{*}itemref")]
        toc = ET.fromstring(book.read("OEBPS/nav.xhtml"))
        jumps = [spine.index(a.get("href")) for a in toc.findall(".//{*}a")]
        assert jumps == sorted(set(jumps)) and jumps[0] == 0
        assert len(spine) == 168
        expected = [5, 25, 47, 69, 90, 111, 132, 133, 150, 167]
        assert all(page - 1 in jumps for page in expected)
        text = []
        for i, href in enumerate(spine, 1):
            doc = ET.fromstring(book.read("OEBPS/" + href))
            # Kobo's fixed-layout comic reader can extract one image per XHTML page.
            assert doc.find('.//{*}meta[@name="viewport"]').get("content") == "width=1264, height=1680"
            graphic, = doc.findall(".//{*}svg/{*}image")
            filename = graphic.get("{http://www.w3.org/1999/xlink}href")
            assert filename == items[f"img-{i:03}"]
            with Image.open(io.BytesIO(book.read("OEBPS/" + filename))) as page:
                assert page.size == (1264, 1680), (path, i)
                assert page.mode == "L" if mono else page.mode in ("RGB", "P")
            text.append(doc.findtext(".//{*}desc"))
        transcript = "\n".join(text)
        for q in questions:
            assert q["question"] in transcript and q["explanation"] in transcript, q["topic"]
            assert all(choice in transcript for choice in q["choices"])
            answer = q["choices"]["ABC".index(q["answer"])]
            assert f'{answer}\n{q["explanation"]}' in transcript, q["topic"]
        print(f"{path.name} · {len(spine)} pages, {len(jumps)} navigation links")
        return text, jumps, opf.findtext(".//{*}identifier")


if __name__ == "__main__":
    route = read(ROOT / "route.json")
    check_examples(route["stops"])
    cases = check_study(route["stops"], read(ROOT / "return-flight.json"))
    books = ROOT / "books"
    colour = check_book(books / "flight-43-colour.fxl.kepub.epub", False, cases)
    mono = check_book(books / "flight-43-mono.fxl.kepub.epub", True, cases)
    assert colour[:2] == mono[:2] and colour[2] != mono[2]
    check_material(colour[0], route["stops"])
    print("Six domains, 43 objectives, 86 cases, matching editions and valid example schemas.")
