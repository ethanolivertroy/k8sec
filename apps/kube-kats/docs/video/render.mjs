#!/usr/bin/env node
// Renders trailer.html to an MP4: headless Chromium screenshots every frame via window.renderAt(t),
// ffmpeg encodes them, and the synthesized soundtrack (audio.mjs) is muxed in.
//
//   node render.mjs                 full render -> ../kube-kats-trailer.mp4
//   node render.mjs --stills 3,9.5  PNG stills at those seconds -> build/stills/
//   node render.mjs --from 15 --to 22 --out build/part.mp4
//   node render.mjs --crf 19             higher quality / bigger file (default 25, about 20 MB)
//
// Needs ffmpeg on PATH and playwright-core (npm i playwright-core, or set PLAYWRIGHT_CORE=/path/to/playwright-core).
import { createServer } from 'node:http';
import { createReadStream, existsSync, mkdirSync, statSync } from 'node:fs';
import { spawn, spawnSync } from 'node:child_process';
import { createRequire } from 'node:module';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const repo = path.resolve(here, '../../../..');
const arg = (k, d) => { const i = process.argv.indexOf('--' + k); return i > 0 ? process.argv[i + 1] : d; };
const require = createRequire(import.meta.url);
let pw; for (const m of [process.env.PLAYWRIGHT_CORE, 'playwright-core', 'playwright'].filter(Boolean)) { try { pw = require(m); break; } catch {} }
if (!pw) { console.error('playwright-core not found: npm i playwright-core, or set PLAYWRIGHT_CORE'); process.exit(1); }

const MIME = { html: 'text/html', js: 'text/javascript', jpg: 'image/jpeg', png: 'image/png', woff2: 'font/woff2', wav: 'audio/wav' };
const server = createServer((req, res) => {
  const f = path.join(repo, decodeURIComponent(new URL(req.url, 'http://x').pathname));
  if (!f.startsWith(repo) || !existsSync(f) || !statSync(f).isFile()) { res.writeHead(404).end(); return; }
  res.writeHead(200, { 'content-type': MIME[f.split('.').pop()] || 'application/octet-stream' }); createReadStream(f).pipe(res);
}).listen(0, '127.0.0.1');
await new Promise(r => server.once('listening', r));
const url = `http://127.0.0.1:${server.address().port}/${path.relative(repo, here)}/trailer.html`;

const browser = await pw.chromium.launch({ args: ['--force-color-profile=srgb', '--font-render-hinting=none'] });
const open = async () => { const p = await browser.newPage({ viewport: { width: 1920, height: 1080 }, deviceScaleFactor: 1 });
  p.on('pageerror', e => console.error('pageerror:', e.message)); p.on('console', m => m.type() === 'error' && console.error('console:', m.text()));
  await p.goto(url); await p.evaluate(() => window.ready); return p; };
mkdirSync(path.join(here, 'build/stills'), { recursive: true });

const stills = arg('stills');
if (stills) {
  const p = await open();
  for (const t of stills.split(',').map(Number)) { await p.evaluate(t => window.renderAt(t), t);
    await p.screenshot({ path: path.join(here, 'build/stills', `t${t.toFixed(2).padStart(5, '0')}.png`) }); }
  await browser.close(); server.close(); process.exit(0);
}

const first = await open();
const { DUR, FPS } = await first.evaluate(() => ({ DUR: window.DUR, FPS: window.FPS }));
const f0 = Math.round(+arg('from', 0) * FPS), f1 = Math.round(+arg('to', DUR) * FPS), total = f1 - f0;
const out = path.resolve(arg('out', path.join(here, '../kube-kats-trailer.mp4')));
const silent = path.join(here, 'build/video-only.mp4');
const ff = spawn('ffmpeg', ['-v', 'error', '-y', '-f', 'image2pipe', '-framerate', String(FPS), '-c:v', 'mjpeg', '-i', '-',
  '-c:v', 'libx264', '-preset', 'slow', '-crf', String(arg('crf', 25)), '-pix_fmt', 'yuv420p', '-colorspace', 'bt709', '-color_primaries', 'bt709', '-color_trc', 'bt709', '-color_range', 'tv',
  '-vf', 'scale=in_range=full:out_range=tv:out_color_matrix=bt709', '-movflags', '+faststart', silent], { stdio: ['pipe', 'inherit', 'inherit'] });
const ffDone = new Promise(r => ff.on('close', r));

// several pages render interleaved frames; frames are written to ffmpeg strictly in order
const N = Math.min(+arg('workers', 6), total), pages = [first, ...await Promise.all(Array.from({ length: N - 1 }, open))];
const done = new Map(); let next = 0, want = 0; const t0 = Date.now();
const flush = async () => { while (done.has(want)) { const b = done.get(want); done.delete(want); if (!ff.stdin.write(b)) await new Promise(r => ff.stdin.once('drain', r)); want++;
  if (want % 90 === 0 || want === total) process.stdout.write(`\r${want}/${total} frames  ${(want / ((Date.now() - t0) / 1000)).toFixed(1)} fps `); } };
let flushing = Promise.resolve();
await Promise.all(pages.map(async p => { for (;;) { const i = next++; if (i >= total) break;
  while (i - want > 60) await new Promise(r => setTimeout(r, 20));
  await p.evaluate(t => window.renderAt(t), (f0 + i) / FPS);
  done.set(i, await p.screenshot({ type: 'jpeg', quality: 97 })); flushing = flushing.then(flush); } }));
await flushing; ff.stdin.end(); await ffDone; await browser.close(); server.close(); console.log('\nencoded video');

// soundtrack
const wav = path.join(here, 'build/soundtrack.wav');
spawnSync('node', [path.join(here, 'audio.mjs'), wav], { stdio: 'inherit' });
const ss = String(f0 / FPS), tt = String(total / FPS);
const r = spawnSync('ffmpeg', ['-v', 'error', '-y', '-i', silent, '-ss', ss, '-t', tt, '-i', wav, '-map', '0:v', '-map', '1:a', '-c:v', 'copy',
  '-c:a', 'aac', '-b:a', '192k', '-ar', '48000', '-shortest', '-movflags', '+faststart', out], { stdio: 'inherit' });
console.log(r.status === 0 ? `wrote ${out}` : 'mux failed'); process.exit(r.status ?? 1);
