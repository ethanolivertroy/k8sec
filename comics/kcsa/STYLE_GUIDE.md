# Drawing Flight 43

The series reads left to right and top to bottom. Draw a story first. A reader should be able to describe the joke after one glance, then tell you which Kubernetes decision it represents.

## The crew

- **Sora** wears round glasses and a mint sweater. She is curious, occasionally overconfident and quick to revise a theory when she sees new evidence. Let her solve the mystery.
- **Kube-Kat** grew out of the [k8sec mascot](../../shared/art/kube-kat/cat_guide.png). Keep the round white silhouette and tiny teal officer’s cap with a gold shield. The little cat is an expert on security and a menace around luggage.
- **Bao** is a steamed dumpling with a green sprout and a ticket to a window seat. Reuse the running joke about being mistaken for lunch.
- **The gremlin** has a red beanie and a dark mask. Give it a plausible misconception. Let the next panel show what the assumption missed.
- **Supporting cast** includes cube roommates, a headset squid, a detective in a checked cape, three mustachioed bags and an increasingly qualified rubber duck. Use the [pilot sheet](art/character-sheet.png) and the [colour portraits](art/flight/passengers.png) for continuity.

## Page rhythm

1. **Cover.** Frame the volume name and short title in a scalloped border. Put one enormous ridiculous object in the center. Tease the joke in a starburst and two small panels below.
2. **Story.** Use three or four panels, occasional split reactions, thick dark outlines and white gutters. Vary camera distance. Leave room for bold, high-contrast English lettering inside opaque balloons. Give a mistaken idea a visible consequence and correct it in the story.
3. **Memory walk.** Repeat the same airport landmark. The [route](route.json) assigns a location and palette to each domain. An object needs a memorable action, like a returning suitcase thumping onto the belt. The closing scene prompts recall. The postcard gives just enough of a cue to reconstruct the scene.
4. **Field notes and cases.** Typeset facts, API names, selectors and YAML directly from the source files. Keep the notes linked to the objective numbers. Put quiz answers after both question pages. Use a short explanation and a primary reference for every answer.

## Drawing for e-ink

- Keep the 1264 × 1680 portrait frame. Leave room around the lettering. Use saturated flat accents, clean silhouettes, white balloon interiors and sparse halftone. Keep busy scenery out of text.
- Give every state a shape, label, gesture or position. A permission decision must survive loss of colour. Inspect both editions at reduced size.
- Preserve the pilot’s line art through the optional `mono_file` field. Other pages can use a grayscale export. Keep the alternate text in `issue.json` aligned with both versions.
- Verify every label in the finished illustration. Read the joke and its explanation against the [technical review](FACT_CHECK.md). Check the generated notes for line breaks, lost indentation, small type and accidental answer spoilers.

[Build instructions](../README.md#build-from-source) · [Series](README.md)
