// Authored facility sound, written to files. `civilians_game_contract.md:1243` the side project
// requires authored and spatially grounded audio, and `:1245` lists what the architecture must
// support. These are the authored assets: deterministic 16-bit mono PCM, generated once here and
// committed, so the page plays a file and not a live oscillator graph.
//
// Every sound is built from a physical idea: a footstep is a weight landing on concrete, a shut
// door is a leaf and its frame, a machine is a motor with a rhythm, the entity is a mass dragging
// itself. No words, no music.
//
// Run: node tools/make-sound.mjs
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const outDir = resolve(here, '..', 'public', 'sound');
mkdirSync(outDir, { recursive: true });

const RATE = 22050;

// A deterministic noise source: same file on every machine, every run.
const rng = (seed) => {
  let s = seed % 2147483647;
  if (s <= 0) s += 2147483646;
  return () => {
    s = (s * 16807) % 2147483647;
    return (s / 2147483647) * 2 - 1;
  };
};

const wav = (samples) => {
  const data = Buffer.alloc(samples.length * 2);
  for (let i = 0; i < samples.length; i++) {
    const v = Math.max(-1, Math.min(1, samples[i]));
    data.writeInt16LE(Math.round(v * 32767), i * 2);
  }
  const head = Buffer.alloc(44);
  head.write('RIFF', 0);
  head.writeUInt32LE(36 + data.length, 4);
  head.write('WAVE', 8);
  head.write('fmt ', 12);
  head.writeUInt32LE(16, 16);
  head.writeUInt16LE(1, 20);
  head.writeUInt16LE(1, 22);
  head.writeUInt32LE(RATE, 24);
  head.writeUInt32LE(RATE * 2, 28);
  head.writeUInt16LE(2, 32);
  head.writeUInt16LE(16, 34);
  head.write('data', 36);
  head.writeUInt32LE(data.length, 40);
  return Buffer.concat([head, data]);
};

const write = (name, samples) => {
  writeFileSync(join(outDir, `${name}.wav`), wav(samples));
  console.log(`${name}.wav ${(samples.length / RATE).toFixed(2)} s`);
};

const n = (seconds) => Math.round(seconds * RATE);

// A footstep: a short body thump, a scrape of grit, and a tail that dies in the room.
const step = (seconds, freq, level, seed, grit) => {
  const out = new Float32Array(n(seconds));
  const noise = rng(seed);
  const gritNoise = rng(seed + 7);
  for (let i = 0; i < out.length; i++) {
    const t = i / RATE;
    const attack = Math.min(1, t / 0.004);
    const body = Math.sin(2 * Math.PI * freq * t) * Math.exp(-t * 34);
    const scrape = gritNoise() * Math.exp(-t * 90) * grit;
    const tail = noise() * Math.exp(-t * 18) * 0.18;
    out[i] = (body * 0.85 + scrape + tail) * attack * level;
  }
  return out;
};
write('step_walk', step(0.22, 120, 0.9, 11, 0.35));
write('step_crouch', step(0.2, 88, 0.45, 23, 0.18));

// A shut door: the leaf lands, the frame rings, and the latch settles.
{
  const out = new Float32Array(n(0.75));
  const noise = rng(31);
  for (let i = 0; i < out.length; i++) {
    const t = i / RATE;
    const thud = Math.sin(2 * Math.PI * 58 * t) * Math.exp(-t * 9) * 0.9;
    const ring = Math.sin(2 * Math.PI * 151 * t) * Math.exp(-t * 14) * 0.25;
    const rattle = noise() * Math.exp(-t * 26) * 0.3;
    const latch = t > 0.12 ? Math.sin(2 * Math.PI * 420 * (t - 0.12)) * Math.exp(-(t - 0.12) * 60) * 0.2 : 0;
    out[i] = thud + ring + rattle + latch;
  }
  write('door_shut', out);
}

// A machine: a motor under a rhythm. The porter's is unhurried, the fitter's is uneven, the
// sweeper's is a brush against a floor. `:419` distinctive mechanical signatures.
const machine = (name, { base, second, beat, level, seed, scrape }) => {
  const seconds = 2;
  const out = new Float32Array(n(seconds));
  const noise = rng(seed);
  for (let i = 0; i < out.length; i++) {
    const t = i / RATE;
    const hum = Math.sin(2 * Math.PI * base * t) * 0.5 + Math.sin(2 * Math.PI * second * t) * 0.22;
    const pulse = 0.65 + 0.35 * Math.sin(2 * Math.PI * beat * t);
    const brush = noise() * scrape * (0.5 + 0.5 * Math.sin(2 * Math.PI * beat * 2 * t));
    // A gentle fade at both ends keeps the 2 s loop from clicking.
    const edge = Math.min(1, t / 0.05) * Math.min(1, (seconds - t) / 0.05);
    out[i] = (hum * pulse + brush) * level * edge;
  }
  write(name, out);
};
machine('machine_porter', { base: 71, second: 142, beat: 0.5, level: 0.55, seed: 41, scrape: 0.12 });
machine('machine_fitter', { base: 63, second: 126, beat: 0.33, level: 0.6, seed: 43, scrape: 0.2 });
machine('machine_sweeper', { base: 88, second: 176, beat: 0.75, level: 0.5, seed: 47, scrape: 0.24 });

// Ventilation: air in a duct, and the building's own low rumble under it.
{
  const seconds = 4;
  const out = new Float32Array(n(seconds));
  const noise = rng(53);
  let low = 0;
  for (let i = 0; i < out.length; i++) {
    const t = i / RATE;
    const white = noise();
    low = low * 0.995 + white * 0.005;
    const air = (white - low) * 0.16;
    const rumble = Math.sin(2 * Math.PI * 43 * t) * 0.16 + Math.sin(2 * Math.PI * 87 * t) * 0.06;
    const edge = Math.min(1, t / 0.1) * Math.min(1, (seconds - t) / 0.1);
    out[i] = (air + rumble) * edge;
  }
  write('vent', out);
}

// **A boot, three floors** (`:1245` footsteps by surface). The weight and the grit are the foot's;
// the body and the ring are the floor's. Concrete thuds and dies, plate rings, a grating rings
// twice and rattles, because it is a hole with bars over it.
{
  const floors = [
    { name: 'step_concrete', body: 132, bodyDecay: 30, rings: [], ringDecay: 20, grit: 0.5, seed: 71 },
    { name: 'step_metal', body: 118, bodyDecay: 26, rings: [640, 970], ringDecay: 20, grit: 0.2, seed: 73 },
    { name: 'step_grate', body: 96, bodyDecay: 34, rings: [420, 1330], ringDecay: 11, grit: 0.42, seed: 79 },
  ];
  for (const f of floors) {
    const out = new Float32Array(n(0.32));
    const noise = rng(f.seed);
    for (let i = 0; i < out.length; i++) {
      const t = i / RATE;
      const attack = Math.min(1, t / 0.004);
      const thud = Math.sin(2 * Math.PI * f.body * t) * Math.exp(-t * f.bodyDecay);
      let ring = 0;
      for (const freq of f.rings) ring += Math.sin(2 * Math.PI * freq * t) * Math.exp(-t * f.ringDecay) * 0.26;
      const grit = noise() * Math.exp(-t * 70) * f.grit;
      out[i] = (thud * 0.75 + ring + grit) * attack * 0.9;
    }
    write(f.name, out);
  }
}

// **A lit lamp hums** (`:374` the room's own sound). 100 Hz of mains, its second, a ballast buzz at
// 60 and a whine at 2400, all whole cycles over the six seconds so the loop closes on itself.
{
  const seconds = 6;
  const out = new Float32Array(n(seconds));
  for (let i = 0; i < out.length; i++) {
    const t = i / RATE;
    const ac = Math.sin(2 * Math.PI * 100 * t) * 0.5 + Math.sin(2 * Math.PI * 200 * t) * 0.16;
    const buzz = Math.sin(2 * Math.PI * 60 * t) * 0.09;
    const whine = Math.sin(2 * Math.PI * 2400 * t) * 0.02;
    const breathe = 0.88 + 0.12 * Math.sin(2 * Math.PI * 0.5 * t);
    out[i] = (ac + buzz + whine) * breathe * 0.5;
  }
  write('lamp_hum', out);
}

// **A machine at a stop** (`:419` by state): a relay that ticks, a winding that is not turning.
{
  const seconds = 2;
  const out = new Float32Array(n(seconds));
  const noise = rng(83);
  for (let i = 0; i < out.length; i++) {
    const t = i / RATE;
    const hum = Math.sin(2 * Math.PI * 50 * t) * 0.08;
    let tick = 0;
    for (const at of [0.15, 0.95, 1.55]) {
      if (t >= at) tick += Math.sin(2 * Math.PI * 520 * (t - at)) * Math.exp(-(t - at) * 90) * 0.22;
    }
    const edge = Math.min(1, t / 0.05) * Math.min(1, (seconds - t) / 0.05);
    out[i] = (hum + tick + noise() * 0.01) * edge;
  }
  write('machine_idle', out);
}

// The districts' own air, under the ventilation bed: the foundry's low roar and grit, and the
// pit's water, its drip and its rumble. A room with nothing moving in it is still a room.
{
  const seconds = 4;
  const air = (name, draw) => {
    const out = new Float32Array(n(seconds));
    const noise = rng(97);
    let low = 0;
    for (let i = 0; i < out.length; i++) {
      const t = i / RATE;
      const white = noise();
      low = low * 0.994 + white * 0.006;
      const edge = Math.min(1, t / 0.25) * Math.min(1, (seconds - t) / 0.25);
      out[i] = draw(t, white, low) * edge;
    }
    write(name, out);
  };
  air('ambient_foundry', (t, white, low) =>
    (white - low) * 0.1 +
    Math.sin(2 * Math.PI * 38 * t) * 0.14 +
    Math.sin(2 * Math.PI * 76 * t) * 0.05 +
    Math.sin(2 * Math.PI * 0.75 * t) * 0.04 * (low * 6),
  );
  air('ambient_pit', (t, white, low) => {
    let drip = 0;
    for (const at of [0.7, 2.4]) {
      if (t >= at) drip += Math.sin(2 * Math.PI * 1200 * (t - at)) * Math.exp(-(t - at) * 22) * 0.18;
    }
    return (white - low) * 0.13 + Math.sin(2 * Math.PI * 31 * t) * 0.1 + drip;
  });
}

// **Something standing still is still there** (`:402` the entity through walls): a slow breath,
// two swells in three seconds, and no word in it.
{
  const seconds = 3;
  const out = new Float32Array(n(seconds));
  const noise = rng(101);
  let low = 0;
  for (let i = 0; i < out.length; i++) {
    const t = i / RATE;
    const white = noise();
    low = low * 0.985 + white * 0.015;
    const swell = Math.pow(Math.max(0, Math.sin((Math.PI * t) / 1.5)), 2);
    const body = Math.sin(2 * Math.PI * 47 * t) * 0.1;
    const edge = Math.min(1, t / 0.2) * Math.min(1, (seconds - t) / 0.2);
    out[i] = ((white - low) * 0.16 * swell + body * swell) * edge;
  }
  write('entity_presence', out);
}

// The entity: a mass moving on a floor, and the drag of something heavy scraping after it.
{
  const seconds = 1.6;
  const out = new Float32Array(n(seconds));
  const noise = rng(61);
  for (let i = 0; i < out.length; i++) {
    const t = i / RATE;
    const weight = Math.sin(2 * Math.PI * 38 * t) * (0.5 + 0.5 * Math.sin(2 * Math.PI * 1.1 * t));
    const drag = noise() * 0.22 * Math.exp(-((t % 0.55) * 6));
    const edge = Math.min(1, t / 0.08) * Math.min(1, (seconds - t) / 0.08);
    out[i] = (weight * 0.55 + drag) * edge;
  }
  write('entity_move', out);
}
