#!/usr/bin/env node
// Synthesizes the trailer soundtrack (music + sound effects, all procedural, deterministic) to a WAV.
//   node audio.mjs [out.wav]
// 120 BPM. Cues below mirror the scene times in trailer.html.
import { writeFileSync, mkdirSync } from 'node:fs';
import path from 'node:path';

const SR = 48000, DUR = 45.5, N = Math.ceil(SR * DUR);
const L = new Float32Array(N), R = new Float32Array(N), SL = new Float32Array(N), SRr = new Float32Array(N);
let seed = 1234; const rnd = () => { seed |= 0; seed = seed + 0x6D2B79F5 | 0; let t = Math.imul(seed ^ seed >>> 15, 1 | seed); t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t; return ((t ^ t >>> 14) >>> 0) / 4294967296; };
const TAU = Math.PI * 2;
const NOTE = { C: 0, D: 2, E: 4, F: 5, G: 7, A: 9, B: 11 };
const hz = n => typeof n === 'number' ? n : 440 * 2 ** ((NOTE[n[0]] + (n[1] === '#' ? 1 : 0) + 12 * (+n.slice(-1) + 1) - 69) / 12);

function add(t0, dur, fn, { amp = 1, pan = 0, send = 0 } = {}) {
  const i0 = Math.round(t0 * SR), n = Math.round(dur * SR), gl = amp * Math.cos((pan + 1) * Math.PI / 4) * 1.414, gr = amp * Math.sin((pan + 1) * Math.PI / 4) * 1.414;
  for (let i = 0; i < n; i++) { const j = i0 + i; if (j < 0 || j >= N) continue; const fade = Math.min(1, (n - i) / 96), v = fn(i / SR) * fade;
    L[j] += v * gl; R[j] += v * gr; if (send) { SL[j] += v * gl * send; SRr[j] += v * gr * send; } }
}
// state-variable filter
const svf = () => { let lo = 0, bd = 0; return (x, fc, q = .7) => { const f = 2 * Math.sin(Math.PI * Math.min(fc, 9000) / SR); lo += f * bd; const hi = x - lo - q * bd; bd += f * hi; return { lo, bd, hi }; }; };
const lp1 = () => { let y = 0; return (x, fc) => { y += (1 - Math.exp(-TAU * fc / SR)) * (x - y); return y; }; };

/* ---- instruments ---- */
const kick = (t0, amp = .9) => { let ph = 0; add(t0, .4, t => { ph += TAU * (44 + 130 * Math.exp(-t * 32)) / SR; return Math.sin(ph) * Math.exp(-t * 8) + (t < .003 ? (rnd() - .5) * .5 : 0); }, { amp }); };
const snare = (t0, amp = .5) => { const f = svf(); let ph = 0; add(t0, .22, t => { ph += TAU * 196 / SR; return f(rnd() * 2 - 1, 2600, .9).bd * Math.exp(-t * 24) * 1.1 + Math.sin(ph) * Math.exp(-t * 34) * .5; }, { amp }); };
const clap = (t0, amp = .4) => { const f = svf(); add(t0, .2, t => { const e = Math.exp(-((t % .011)) * 260) * (t < .033 ? 1 : 0) + (t >= .033 ? Math.exp(-(t - .033) * 26) : 0); return f(rnd() * 2 - 1, 1500, .6).bd * e; }, { amp }); };
const hat = (t0, amp = .16, open = false, pan = .25) => { const f = svf(); add(t0, open ? .22 : .06, t => f(rnd() * 2 - 1, 8500, .8).hi * Math.exp(-t * (open ? 16 : 75)), { amp, pan }); };
const crash = (t0, amp = .22) => { const f = svf(); add(t0, 1.6, t => f(rnd() * 2 - 1, 6500, 1.2).hi * Math.exp(-t * 3.2), { amp }); };
const bass = (t0, n, dur = .22, amp = .42) => { const f0 = hz(n), l = lp1(); let ph = 0; add(t0, dur + .05, t => { ph += f0 / SR; const p = ph % 1, sq = p < .5 ? 1 : -1, saw = 2 * p - 1;
  return l(sq * .55 + saw * .45, 220 + 1500 * Math.exp(-t * 16)) * Math.min(1, t * 400) * (t < dur ? 1 : Math.exp(-(t - dur) * 90)); }, { amp }); };
const pluck = (t0, n, amp = .3, pan = 0, send = .35) => { const f0 = hz(n); add(t0, .7, t => (Math.sin(TAU * f0 * t) + .45 * Math.sin(TAU * f0 * 4 * t) * Math.exp(-t * 32) + .2 * Math.sin(TAU * f0 * 2 * t) * Math.exp(-t * 12)) * Math.exp(-t * 7.5) * Math.min(1, t * 900), { amp, pan, send }); };
const stab = (t0, notes, amp = .13, dur = .1) => notes.forEach((n, k) => { const f0 = hz(n), l = lp1(); let ph = 0; add(t0, dur + .12, t => { ph += f0 / SR; const p = ph % 1; return l(2 * p - 1 + (p < .5 ? .5 : -.5), 2600) * Math.min(1, t * 500) * (t < dur ? 1 : Math.exp(-(t - dur) * 30)); }, { amp, pan: (k - 1) * .4, send: .2 }); });
const pad = (t0, notes, dur, amp = .06) => notes.forEach((n, k) => { const f0 = hz(n); add(t0, dur, t => (Math.sin(TAU * f0 * t) + .5 * Math.sin(TAU * f0 * 1.004 * t) + .25 * Math.sin(TAU * f0 * 2 * t)) * Math.min(1, t / .5) * Math.min(1, (dur - t) / .5), { amp, pan: (k - 1) * .5, send: .3 }); });
const bell = (t0, n, amp = .22, dec = 3.2, pan = 0) => { const f0 = hz(n); add(t0, 2.2, t => (Math.sin(TAU * f0 * t) + .32 * Math.sin(TAU * f0 * 2.76 * t) * Math.exp(-t * 6) + .18 * Math.sin(TAU * f0 * 5.4 * t) * Math.exp(-t * 14)) * Math.exp(-t * dec) * Math.min(1, t * 1500), { amp, pan, send: .5 }); };

/* ---- sound effects ---- */
const tick = (t0, f = 2200, amp = .16, pan = 0) => add(t0, .05, t => Math.sin(TAU * f * t) * Math.exp(-t * 160) + (t < .002 ? (rnd() - .5) : 0), { amp, pan });
const key = (t0, amp = .13) => { const f = svf(), fc = 2400 + rnd() * 1800; add(t0, .04, t => f(rnd() * 2 - 1, fc, .5).bd * Math.exp(-t * 190), { amp, pan: rnd() * .6 - .3 }); };
const pop = (t0, f = 500, amp = .26, pan = 0) => { let ph = 0; add(t0, .12, t => { ph += TAU * f * (1 + 1.2 * Math.min(1, t / .05)) / SR; return Math.sin(ph) * Math.exp(-t * 34); }, { amp, pan, send: .15 }); };
const thwack = (t0, amp = .5, pan = 0) => { const l = lp1(); add(t0, .16, t => l(rnd() * 2 - 1, 1900) * Math.exp(-t * 46) * 1.4 + Math.sin(TAU * 130 * t) * Math.exp(-t * 30) * .8, { amp, pan }); };
const thunk = (t0, amp = .7) => { const l = lp1(); let ph = 0; add(t0, .3, t => { ph += TAU * (60 + 70 * Math.exp(-t * 40)) / SR; return Math.sin(ph) * Math.exp(-t * 15) + l(rnd() * 2 - 1, 900) * Math.exp(-t * 60) * .8; }, { amp }); };
const boom = (t0, amp = .95) => { let ph = 0; const f = svf(); add(t0, 1.6, t => { ph += TAU * (30 + 70 * Math.exp(-t * 6)) / SR; return Math.sin(ph) * Math.exp(-t * 2.6) + f(rnd() * 2 - 1, 900 + 3000 * Math.exp(-t * 5), 1.1).lo * Math.exp(-t * 4.5) * .5; }, { amp }); };
const whoosh = (t0, dur = .4, amp = .3, f0 = 500, f1 = 4500, pan0 = -.6, pan1 = .6) => { const fl = svf(), fr = svf(); const i0 = Math.round(t0 * SR), n = Math.round(dur * SR);
  for (let i = 0; i < n; i++) { const j = i0 + i; if (j < 0 || j >= N) continue; const p = i / n, e = Math.sin(p * Math.PI) ** 1.6, fc = f0 * (f1 / f0) ** p, pan = pan0 + (pan1 - pan0) * p, x = rnd() * 2 - 1;
    L[j] += fl(x, fc, .45).bd * e * amp * Math.cos((pan + 1) * Math.PI / 4) * 1.4; R[j] += fr(x, fc, .45).bd * e * amp * Math.sin((pan + 1) * Math.PI / 4) * 1.4; } };
const riser = (t0, dur, amp = .22) => { const f = svf(); let ph = 0; add(t0, dur, t => { const p = t / dur; ph += TAU * (220 * 2 ** (p * 2.6)) / SR; return (f(rnd() * 2 - 1, 800 + 7000 * p * p, .5).bd * .9 + Math.sin(ph) * .35) * p * p; }, { amp }); };
const rip = (t0, dur = .46, amp = .5) => { const f = svf(); let g = 0, c = 0; add(t0, dur, t => { if (--c <= 0) { g = rnd() ** 2; c = 180 + rnd() * 500; } const p = t / dur; return f(rnd() * 2 - 1, 1400 + 4200 * p, .7).bd * (.25 + g) * Math.sin(Math.min(1, p * 1.15) * Math.PI) ** .6; }, { amp, pan: 0 }); };
const buzzer = (t0, amp = .26) => [0, .13].forEach(d => { const l = lp1(); let a = 0, b = 0; add(t0 + d, .1, t => { a += 104 / SR; b += 110 / SR; return l((a % 1 < .5 ? 1 : -1) + (b % 1 < .5 ? 1 : -1), 1100) * .5 * Math.min(1, t * 300); }, { amp }); });
const alarm = (t0, dur, amp = .085) => { const l = lp1(); let ph = 0; add(t0, dur, t => { const f = Math.floor(t / .25) % 2 ? 494 : 659; ph += f / SR; return l(ph % 1 < .5 ? 1 : -1, 1900) * Math.min(1, (dur - t) / .5) * Math.min(1, t * 50); }, { amp, send: .2 }); };
const sparkle = (t0, dur, count, amp = .07) => { const P = ['C6', 'D6', 'E6', 'G6', 'A6', 'C7', 'D7', 'E7']; for (let i = 0; i < count; i++) bell(t0 + rnd() * dur, P[Math.floor(rnd() * P.length)], amp * (.5 + rnd() * .5), 7, rnd() * 1.6 - .8); };
const drone = (t0, dur, amp = .16) => { const l = lp1(); let a = 0, b = 0, c = 0; add(t0, dur, t => { const p = t / dur, f = 55 * (1 + .06 * p * p); a += f / SR; b += f * 1.007 / SR; c += f * 1.5 / SR;
  return l((2 * (a % 1) - 1) + (2 * (b % 1) - 1) + .5 * (2 * (c % 1) - 1), 180 + 900 * p * p) * .5 * Math.min(1, t / 1.2) * (.6 + .4 * p); }, { amp }); };

/* ================= score ================= */
// --- cold open 0–5
drone(0, 3.05);
[0, 1, 2].forEach(t => { kick(t, .35); kick(t + .22, .22); });                       // heartbeat
const cmdLen = 16; for (let i = 0; i < cmdLen; i++) key(.3 + (i + 1) * .7 / cmdLen);
tick(1.15, 900, .14); tick(1.3, 1200, .14);
[1.75, 2.0, 2.25, 2.5, 2.75].forEach((t, i) => { thwack(t, .42, (i % 2 ? .4 : -.4)); pop(t, 330 * 2 ** (i * 2 / 12), .2); });
boom(3.0); crash(3.0, .3); alarm(3.02, 1.6); whoosh(2.8, .22, .25, 300, 3000, 0, 0);
bass(3.0, 'A1', 1.4, .3); stab(3.0, ['A3', 'C4', 'D#4'], .12, .5);
rip(4.6, .5, .55);
// --- relax 5–7.5
bell(5.06, 'E6', .26, 2.2); bell(5.06, 'C6', .12, 2.2); pad(5.0, ['C4', 'E4', 'G4'], 2.4, .05);
['C5', 'E5', 'G5', 'A5', 'C6', 'D6'].forEach((n, i) => pluck(6.0 + i * .11, n, .22, i % 2 ? .3 : -.3));
whoosh(6.5, .3, .14, 1500, 5000, -.3, .4);
[0, .125, .25, .375].forEach((d, i) => snare(7.0 + d, .22 + i * .1)); bass(7.0, 'G2', .2, .36); bass(7.25, 'B2', .2, .36);
whoosh(7.15, .35, .22, 4000, 400, 0, 0);

// --- groove from 7.5: 19 bars of 2 s
const B0 = 7.5, CH = { C: ['C2', ['C4', 'E4', 'G4']], Am: ['A1', ['A3', 'C4', 'E4']], F: ['F1', ['F3', 'A3', 'C4']], G: ['G1', ['G3', 'B3', 'D4']] };
const MA = { C: ['E5', 'G5', 0, 'E5', 'A5', 'G5', 0, 'E5'], Am: ['C5', 'E5', 0, 'C5', 'A5', 0, 'G5', 'E5'], F: ['A4', 'C5', 'F5', 0, 'A5', 'G5', 'F5', 0], G: ['B4', 'D5', 'G5', 0, 'D5', 'G5', 'B5', 'D6'] };
const MB = { C: ['G5', 0, 'E5', 'G5', 'C6', 0, 'A5', 'G5'], Am: ['E5', 0, 'C5', 'E5', 'A5', 0, 'G5', 'E5'], F: ['F5', 0, 'C5', 'F5', 'A5', 0, 'C6', 'A5'], G: ['D5', 'G5', 'B5', 'D6', 'B5', 'G5', 'D5', 'G5'] };
const BASS = [0, null, 12, 0, null, 0, 7, 12];
const semi = (n, s) => hz(n) * 2 ** (s / 12);
for (let b = 0; b < 18; b++) {
  const t = B0 + b * 2, brk = b === 12 || b === 13, light = b < 2, fin = b >= 16;
  for (let e = 0; e < 8; e++) {
    const te = t + e * .25, name = b === 17 ? (e < 4 ? 'F' : 'G') : fin ? 'C' : ['C', 'Am', 'F', 'G'][b % 4], [root, tri] = CH[name];
    if (!brk) {
      if (light ? e % 4 === 0 : e % 2 === 0) kick(te, light ? .8 : .85);
      if (e === 2 || e === 6) { clap(te, light ? .3 : .36); if (!light) snare(te, .3); }
      if (!light) { hat(te, e % 2 ? .15 : .09, false, .3); hat(te + .125, .05, false, -.3); if (e === 7 && b % 2) hat(te, .12, true); }
      if (BASS[e] != null) bass(te, semi(root, BASS[e]), .17, .4);
      if (light ? (e === 3 || e === 7) : e % 2 === 1) stab(te, tri, light ? .1 : .12);
      const mel = fin ? (b === 16 ? ['C6', 'E6', 'G6', 0, 'E6', 'G6', 'C7', 0] : ['A5', 'C6', 'F6', 'A6', 'B5', 'D6', 'G6', 'B6']) : ((b >> 2) % 2 ? MB : MA)[name];
      if (mel[e]) pluck(te, mel[e], fin ? .3 : .27, e % 2 ? .25 : -.25);
      if (b === 14 || b === 15 || fin) [0, .125].forEach((d, k) => pluck(te + d, semi(tri[(e * 2 + k) % 3], 12), .09, k ? .6 : -.6, .5)); // 16th arps
    } else {
      if (e === 0) pad(t, tri.concat(semi(tri[0], 12)), 2.05, .1);
      if (e % 2 === 0) bass(te, root, .12, .38);
      tick(te, e % 2 ? 1500 : 2100, .27, e % 2 ? .3 : -.3);                               // exam clock
    }
  }
  if ([2, 4, 7, 10, 14].includes(b)) crash(t, .2);
}
// stat tags, app, click
[9.5, 10.0, 10.5].forEach((t, i) => { pop(t, 440 * 2 ** (i * 4 / 12), .26); bell(t, ['E6', 'G6', 'C7'][i], .12, 6); thwack(t, .28); });
whoosh(11.3, .5, .26, 3000, 500, 0, 0); whoosh(11.5, .5, .2, 400, 2500, -.5, .5);
[12.5, 13.0, 13.5].forEach((t, i) => pop(t, 620 + i * 90, .14, [-.6, .6, .6][i]));
tick(15.0, 1800, .3); whoosh(15.2, .38, .34, 500, 6000, 0, 0);
// comics
pop(16.5, 420, .24); whoosh(16.45, .3, .16, 800, 3500, .5, 0);
[17.5, 18.0, 18.5, 19.0].forEach((t, i) => thwack(t, .55, i % 2 ? .35 : -.35));
pop(17.78, 700, .2, .5); pop(18.78, 560, .2, -.5);
whoosh(19.42, .5, .26, 600, 5000, -.7, .7); ['C6', 'E6', 'G6', 'C7'].forEach((n, i) => bell(19.55 + i * .07, n, .09, 7));
whoosh(21.2, .4, .3, 5000, 500, .6, -.6);
// diagram + diff
for (let i = 0; i < 7; i++) pop(21.47 + i * .13, 500 + i * 60, .12, -.7 + i * .22);
buzzer(23.7, .22); bell(24.1, 'E6', .16, 6); bell(24.19, 'A6', .16, 6);
whoosh(24.35, .4, .22, 2500, 500, 0, 0);
[25.0, 25.5, 26.0, 26.25].forEach((t, i) => { tick(t, 1300, .2, -.4); bell(t + .14, ['G5', 'A5', 'C6', 'E6'][i], .1, 8, -.4); });
thunk(26.5, .65); whoosh(27.25, .38, .28, 4500, 500, 0, 0);
// drill
tick(28.5, 1800, .28); buzzer(28.52, .26); thunk(28.56, .5);
whoosh(29.48, .3, .26, 4000, 700, .6, -.6);
tick(30.0, 1800, .28); bell(30.26, 'E6', .2, 5); bell(30.35, 'A6', .2, 5); bell(30.44, 'C7', .16, 5); thunk(30.3, .6); sparkle(30.35, .9, 14, .06);
pop(30.72, 520, .2, .5); whoosh(31.2, .4, .3, 400, 3000, 0, 0);
// exam
[32.0, 33.0, 34.0].forEach((t, i) => { whoosh(t - .08, .3, .2, 700, 3000, .8, .3); thwack(t + .1, .3, .5); pop(t + .25, 560 + i * 80, .14, .5); });
riser(34.5, 1.0, .2); whoosh(35.25, .35, .3, 5000, 600, .6, -.6);
// montage
[35.5, 36.5, 37.5, 38.5].forEach(t => { whoosh(t - .17, .34, .3, 600, 5000, .7, -.5); thwack(t + .02, .3); });
whoosh(36.62, .42, .2, 300, 2400, -.7, .7);
for (let i = 0; i < 4; i++) { pop(37.68 + i * .09, 520 + i * 70, .13, -.5); pop(38.68 + i * .09, 520 + i * 70, .13, -.5); }
for (let i = 0; i < 8; i++) snare(38.5 + i * .0625, .1 + i * .012);
for (let i = 0; i < 16; i++) snare(39.0 + i * .03125, .16 + i * .016);
riser(38.5, 1.0, .26);
// finale
boom(39.5, .8); crash(39.5, .34); sparkle(39.55, 2.4, 34, .06); thunk(40.1, .7); pop(40.5, 500, .16);
whoosh(41.45, .5, .22, 600, 4000, -.6, .6); pop(42.0, 660, .26); bell(42.0, 'G6', .14, 5); sparkle(42.05, 1.2, 12, .05);
// last chord
const tf = B0 + 18 * 2; kick(tf, .9); crash(tf, .3); bass(tf, 'C2', 1.2, .42); stab(tf, ['C4', 'E4', 'G4', 'C5'], .13, .9);
['G5', 'C6', 'E6', 'G6', 'C7'].forEach((n, i) => bell(tf + i * .09, n, .15, 2.4, -.4 + i * .2));

/* ---- ping-pong delay on the send bus (dotted 8th) ---- */
const D = Math.round(.375 * SR), dl = new Float32Array(N), dr = new Float32Array(N);
for (let i = 0; i < N; i++) { dl[i] = SL[i] + (i >= D ? dr[i - D] * .36 : 0); dr[i] = SRr[i] + (i >= D ? dl[i - D] * .36 : 0); }
for (let i = D; i < N; i++) { L[i] += dr[i - D] * .5; R[i] += dl[i - D] * .5; }

/* ---- master: soft clip, normalise, fade out ---- */
let pk = 0; for (let i = 0; i < N; i++) { L[i] = Math.tanh(L[i] * .95); R[i] = Math.tanh(R[i] * .95); pk = Math.max(pk, Math.abs(L[i]), Math.abs(R[i])); }
const g = .62 / pk /* lands the mix at about -16 LUFS */, f0 = Math.round((DUR - .6) * SR);
const buf = Buffer.alloc(44 + N * 4);
buf.write('RIFF', 0); buf.writeUInt32LE(36 + N * 4, 4); buf.write('WAVEfmt ', 8); buf.writeUInt32LE(16, 16); buf.writeUInt16LE(1, 20); buf.writeUInt16LE(2, 22);
buf.writeUInt32LE(SR, 24); buf.writeUInt32LE(SR * 4, 28); buf.writeUInt16LE(4, 32); buf.writeUInt16LE(16, 34); buf.write('data', 36); buf.writeUInt32LE(N * 4, 40);
for (let i = 0; i < N; i++) { const fd = i > f0 ? Math.max(0, 1 - (i - f0) / (N - f0)) : 1;
  buf.writeInt16LE(Math.round(L[i] * g * fd * 32767), 44 + i * 4); buf.writeInt16LE(Math.round(R[i] * g * fd * 32767), 46 + i * 4); }
const out = process.argv[2] || path.join(import.meta.dirname, 'build/soundtrack.wav');
mkdirSync(path.dirname(out), { recursive: true }); writeFileSync(out, buf);
console.log(`soundtrack: ${out} (${DUR}s, peak before normalise ${pk.toFixed(2)})`);
