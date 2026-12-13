"""Generate the GitHub reading editions from the same material as the books."""
from __future__ import annotations

import json
from pathlib import Path


def load(path):
    return json.loads(path.read_text(encoding="utf-8"))


def evidence(refs, item):
    return " · ".join(f"[{refs[k]['title']}]({refs[k]['url']})" for k in item["refs"])


def question(i, q):
    choices = "\n".join(f"- **{a}** {text}" for a, text in zip("ABC", q["choices"], strict=True))
    return [
        f"**{i}. {q['question']}**",
        choices,
        "<details><summary>Check your answer</summary>",
        f"**{q['answer']} · {q['choices']['ABC'.index(q['answer'])]}**\n\n"
        f"{q['explanation']} [{q['source']}]({q['url']})",
        "</details>",
    ]


def issue_guide(root, n, stop, refs, mixed):
    folder = root / stop["slug"]
    manifest = load(folder / "issue.json")
    study = load(folder / manifest["issue"]["study"])
    quiz = load(folder / manifest["issue"]["quiz"])
    pages = manifest["pages"]
    out = [
        f"# {n} · {stop['title']}",
        f"**{stop['place']}** · {stop['domain']} · {stop['weight']}% of KCSA",
        "[Flight 43](../README.md) · [Field notes](#field-notes) · "
        "[Memory walk](#memory-walk) · [Quiz](#quiz) · [Coverage](#coverage)",
        stop["description"],
    ]
    if n == 1:
        out.append("[Pilot script](script.md) · [Incident analysis and sources](fact-check.md) · "
                   "[Example Linux Pod](pod.yaml)")
    for page in pages:
        out.append(f"![{page['alt']}]({page['file']})")
    out.append("## Field notes")
    for group in study["pages"]:
        out.append("### " + group["title"])
        for card in group["cards"]:
            out.append(f"**{n}.{card['topic']} · {card['cue']}**\n\n"
                       f"{card['text']} {evidence(refs, card)}")
    lab = study["lab"]
    out += [f"### Case file · {lab['title']}", lab["question"], "*Excerpts for comparison.*"]
    for block in lab["blocks"]:
        syntax = "text" if n == 6 else "yaml"
        out += [f"**{block['cue']}**", f"```{syntax}\n{block['code']}\n```",
                f"{block['text']} {evidence(refs, block)}"]
    out += ["## Memory walk", f"![{' · '.join(study['props'])}]({manifest['issue']['postcard']})",
            study["walk"], "\n".join(f"{i}. {q}" for i, q in enumerate(study["recall"], 1)),
            "<details><summary>Open your eyes</summary>",
            f"Bao’s boarding pass · “{study['punch']}”",
            "\n".join(f"{i}. {a}" for i, a in enumerate(study["reveal"], 1)), "</details>",
            "## Quiz", "Choose one answer per case. Explain your choice before opening the answer."]
    for i, q in enumerate(quiz, 1):
        out.extend(question(i, q))
    rows = ["| Topic | Story pages | Mixed cases |", "|---|---|---|"]
    for t, topic in enumerate(stop["topics"], 1):
        relevant = [f"[{p['number']}]({p['file']})" for p in pages if t in p["objectives"]]
        cases = [str(i) for i, q in enumerate(mixed, 1) if (q["issue"], q["objective"]) == (n, t)]
        rows.append(f"| {n}.{t} · {topic} | {', '.join(relevant) or 'Field notes'} | {', '.join(cases)} |")
    out += ["## Coverage", "Numbers match the field notes and the complete book’s "
            "[return flight](../return-flight.md).", "\n".join(rows), "[Back to Flight 43](../README.md)"]
    return "\n\n".join(out) + "\n"


def guides(root: Path):
    refs = load(root / "references.json")
    mixed = load(root / "return-flight.json")
    stops = load(root / "route.json")["stops"]
    out = ["# Return flight · 50 mixed cases",
           "[Back to Flight 43](README.md) · [Score by stop](#score-by-stop)",
           "Write your answers down before opening the explanations. Mark every guess. "
           "These are original study questions. They follow the published domain weights."]
    for i, q in enumerate(mixed, 1):
        out.extend(question(i, q))
    out.append("## Score by stop")
    for n, stop in enumerate(stops, 1):
        cases = [str(i) for i, q in enumerate(mixed, 1) if q["issue"] == n]
        out.append(f"**[{stop['place']}]({stop['slug']}/README.md)** · {len(cases)} points · "
                   + ", ".join(cases))
        yield root / stop["slug"] / "README.md", issue_guide(root, n, stop, refs, mixed)
    out.append("Compare the fraction you missed at each stop. Revisit your weakest room first.")
    yield root / "return-flight.md", "\n\n".join(out) + "\n"
