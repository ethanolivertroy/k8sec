# Kube-Kats Field Manual trailer

A 45.5 s, 1920×1080, 30 fps motion-graphics trailer, generated entirely from code.

| File | What it is |
| --- | --- |
| `trailer.html` | The whole animation as one page. `window.renderAt(t)` draws the exact frame at `t` seconds, so every render is identical. |
| `audio.mjs` | Synthesizes the soundtrack (music and sound effects, 120 BPM) to a WAV. No samples. |
| `render.mjs` | Screenshots every frame in headless Chromium, encodes with ffmpeg, and muxes the soundtrack. |
| `assets/shots/` | Real screenshots of the app, captured from a local `scripts/build-web.sh` build at 1360×860 @2x (phone shot at 390×844 @3x). |
| `assets/stickers/` | Kube-Kat mascots from `shared/art/kube-kat`, cut out with a sticker border. |
| `assets/fonts/` | Fredoka, Patrick Hand, JetBrains Mono (all SIL Open Font License). |

## Render

Needs `ffmpeg` on PATH and `playwright-core` with its Chromium (`npm i playwright-core && npx playwright-core install chromium`,
or point `PLAYWRIGHT_CORE` at an existing install).

```sh
node render.mjs                      # -> ../kube-kats-trailer.mp4 (about 2 minutes)
node render.mjs --stills 3.2,20.6    # PNG stills -> build/stills/
node render.mjs --from 15.5 --to 21.5 --out build/comics.mp4
```

## Preview and edit

Serve the repo root (`python3 -m http.server` from the top of the repo) and open
`apps/kube-kats/docs/video/trailer.html?play`. Space pauses, ←/→ scrub one second.
The preview plays `build/soundtrack.wav` if `node audio.mjs` has been run.

Scene times live in the `scene(id, start, end, …)` calls in `trailer.html`; the matching audio cues are in the
`score` section of `audio.mjs`. Change a time in one, change it in the other.
