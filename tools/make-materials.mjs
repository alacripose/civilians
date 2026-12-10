// CIVILIANS — the material textures.
//
// A `.vmat` names real images, so the images have to exist. This writes them, deterministically:
// the same seed makes the same pixels, so two builds of one tree are one tree.
//
// The colour images are structure at about half value, not colour. The family material model puts
// the tint in `g_vColorTint1` and multiplies it through the tint mask (`index.html` in
// `alacripose-landing`, the NPR fragment: `base = mix(base, base * uTintColor * 2.0, tm.r)`).
// A half-value image times a tint of about 0.6 and 2.0 lands on the tint, so a surface's colour
// lives in its `.vmat` and this file only draws what the surface is made of.
//
// Suffixes follow the family's own texture names (`lovander_haze_old/haze/materials/`):
// `_color.png`, `_normal.png`, `_rough.png`, `_ao.png`, `_mask.png`.
//
// Usage: node tools/make-materials.mjs

import { deflateSync } from 'node:zlib';
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const out = join(root, 'materials');
mkdirSync(join(out, 'default'), { recursive: true });

// ---- PNG, without a dependency -----------------------------------------------------------------
const CRC = new Uint32Array(256);
for (let n = 0; n < 256; n++) {
  let c = n;
  for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
  CRC[n] = c >>> 0;
}
const crc32 = (b) => {
  let c = 0xffffffff;
  for (let i = 0; i < b.length; i++) c = CRC[(c ^ b[i]) & 0xff] ^ (c >>> 8);
  return (c ^ 0xffffffff) >>> 0;
};
function chunk(type, data) {
  const head = Buffer.alloc(4);
  head.writeUInt32BE(data.length, 0);
  const body = Buffer.concat([Buffer.from(type, 'ascii'), data]);
  const tail = Buffer.alloc(4);
  tail.writeUInt32BE(crc32(body), 0);
  return Buffer.concat([head, body, tail]);
}
function png(w, h, rgba) {
  const raw = Buffer.alloc((w * 4 + 1) * h);
  for (let y = 0; y < h; y++) {
    raw[y * (w * 4 + 1)] = 0;
    Buffer.from(rgba.buffer, rgba.byteOffset + y * w * 4, w * 4).copy(raw, y * (w * 4 + 1) + 1);
  }
  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(w, 0);
  ihdr.writeUInt32BE(h, 4);
  ihdr[8] = 8; // bit depth
  ihdr[9] = 6; // RGBA
  return Buffer.concat([
    Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]),
    chunk('IHDR', ihdr),
    chunk('IDAT', deflateSync(raw, { level: 9 })),
    chunk('IEND', Buffer.alloc(0)),
  ]);
}
function write(name, w, h, rgba) {
  const file = join(out, name);
  writeFileSync(file, png(w, h, rgba));
  return file;
}

// ---- deterministic noise ------------------------------------------------------------------------
const clamp = (v, a = 0, b = 1) => (v < a ? a : v > b ? b : v);
const smooth = (a, b, v) => {
  const t = clamp((v - a) / (b - a));
  return t * t * (3 - 2 * t);
};
const mix = (a, b, t) => a + (b - a) * t;

function hash2(x, y, seed) {
  let h = Math.imul(x | 0, 374761393) ^ Math.imul(y | 0, 668265263) ^ Math.imul(seed | 0, 1274126177);
  h = Math.imul(h ^ (h >>> 13), 1274126177);
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
}
/// Value noise on a lattice that wraps at `p`, so the image tiles.
function noise(x, y, p, seed) {
  const xi = Math.floor(x);
  const yi = Math.floor(y);
  const xf = x - xi;
  const yf = y - yi;
  const w = (i) => ((i % p) + p) % p;
  const a = hash2(w(xi), w(yi), seed);
  const b = hash2(w(xi + 1), w(yi), seed);
  const c = hash2(w(xi), w(yi + 1), seed);
  const d = hash2(w(xi + 1), w(yi + 1), seed);
  const u = smooth(0, 1, xf);
  const v = smooth(0, 1, yf);
  return mix(mix(a, b, u), mix(c, d, u), v);
}
function fbm(x, y, period, seed, octaves = 4) {
  let sum = 0;
  let amp = 1;
  let total = 0;
  let p = period;
  for (let o = 0; o < octaves; o++) {
    sum += amp * noise(x * p, y * p, p, seed + o * 31);
    total += amp;
    amp *= 0.5;
    p *= 2;
  }
  return sum / total;
}
/// Distance to a repeat of a line, so a seam is drawn at every multiple of `step`.
const lineDist = (v, step) => Math.abs((((v / step) % 1) + 1) % 1 - 0.5) * step;
const dotDist = (u, v, cu, cv) => Math.hypot((u - cu + 1.5) % 1 - 0.5, (v - cv + 1.5) % 1 - 0.5);

// ---- the surfaces -------------------------------------------------------------------------------
// Each returns, at (u, v) in the unit tile, the height that casts the normal, the structure value
// the colour image holds, the roughness, and the mask (r tint, g rim, b self illum).

const STEEL = [0.56, 0.6, 0.63];
const IRON = [0.33, 0.31, 0.29];
const RIVET = [0.5, 0.53, 0.55];
const CONCRETE = [0.56, 0.57, 0.56];
const CABLE = [0.22, 0.23, 0.24];
const PIPE = [0.45, 0.48, 0.47];
const ASSEMBLY = [0.52, 0.54, 0.54];
const FURNISHING = [0.6, 0.57, 0.5];
const FLOOR = [0.47, 0.48, 0.47];
const ENTITY = [0.17, 0.15, 0.14];

const SURFACES = {
  'painted-steel': {
    tile: 2.0,
    paint(u, v, s) {
      // Plate seams: one across and one down, with rivets walking the vertical seam.
      const seamV = 1 - smooth(0, 0.008, lineDist(v, 0.5));
      const seamU = 1 - smooth(0, 0.006, lineDist(u, 1.0));
      let h = 0.55 + 0.04 * fbm(u, v, 4, 11);
      h -= seamV * 0.16 + seamU * 0.1;
      let rim = seamV * 0.5 + seamU * 0.3;
      const row = Math.round(v / 0.5);
      for (let i = 0; i < 4; i++) {
        const cu = 0.125 + i * 0.25;
        const d = dotDist(u, v, cu, row * 0.5);
        const dome = 1 - smooth(0.012, 0.02, d);
        h += dome * 0.22;
        rim = Math.max(rim, dome);
      }
      const chip = smooth(0.62, 0.7, fbm(u, v, 9, 23)) * smooth(0.4, 0.8, fbm(u, v, 3, 5));
      const streak = smooth(0.55, 0.9, fbm(u * 0.15, v * 0.03, 5, 41));
      let value = 0.52 + (fbm(u, v, 6, 11) - 0.5) * 0.16;
      value += (0.55 - value) * chip * 0.8;
      value -= streak * 0.08;
      value -= seamV * 0.12;
      return { h: clamp(h), value, rough: 0.42 + chip * 0.22 + streak * 0.1, rim: rim + chip * 0.3, tint: 1 - chip * 0.6 };
    },
  },
  'cast-iron': {
    tile: 2.0,
    paint(u, v, s) {
      const pit = smooth(0.58, 0.78, fbm(u, v, 22, 7, 3));
      const coarse = fbm(u, v, 3, 13);
      const h = 0.6 - pit * 0.35 + (coarse - 0.5) * 0.18;
      const value = 0.5 + (coarse - 0.5) * 0.2 - pit * 0.18;
      return { h: clamp(h), value, rough: 0.66 + pit * 0.18, rim: pit * 0.25, tint: 0.85 };
    },
  },
  'riveted-metal': {
    tile: 2.0,
    paint(u, v) {
      let h = 0.5 + 0.05 * fbm(u, v, 5, 3);
      let rim = 0;
      for (let r = 0; r < 4; r++) {
        for (let c = 0; c < 4; c++) {
          const d = dotDist(u, v, (c + 0.5) / 4, (r + 0.5) / 4);
          const dome = 1 - smooth(0.02, 0.032, d);
          h += dome * 0.3;
          rim = Math.max(rim, dome);
        }
      }
      const lap = 1 - smooth(0, 0.01, lineDist(v, 0.25));
      h -= lap * 0.2;
      const value = 0.5 + (fbm(u, v, 7, 3) - 0.5) * 0.14 - lap * 0.1;
      return { h: clamp(h), value, rough: 0.38 + lap * 0.14, rim: Math.max(rim, lap), tint: 0.9 };
    },
  },
  'industrial-concrete': {
    tile: 2.0,
    paint(u, v) {
      const board = 1 - smooth(0, 0.012, lineDist(v, 0.25));
      let h = 0.62 + 0.05 * fbm(u, v, 4, 9) - board * 0.2;
      const tie = 1 - smooth(0.012, 0.02, Math.min(dotDist(u, v, 0.25, 0.25), dotDist(u, v, 0.75, 0.75)));
      h -= tie * 0.25;
      const damp = smooth(0.72, 1.0, v);
      const value = 0.62 + (fbm(u, v, 5, 9) - 0.5) * 0.14 - board * 0.12 - tie * 0.18 - damp * 0.14;
      return {
        h: clamp(h),
        value,
        rough: 0.86 + damp * 0.1,
        rim: board * 0.4 + tie * 0.5,
        tint: 1 - damp * 0.35 - tie * 0.5,
      };
    },
  },
  'cable-sheathing': {
    tile: 1.0,
    paint(u, v) {
      const braid = Math.sin((u + v) * Math.PI * 16) * 0.5 + 0.5;
      const braid2 = Math.sin((u - v) * Math.PI * 16) * 0.5 + 0.5;
      const h = 0.45 + braid * braid2 * 0.3 + (fbm(u, v, 8, 15) - 0.5) * 0.1;
      const value = 0.46 + braid * braid2 * 0.12 + (fbm(u, v, 4, 15) - 0.5) * 0.1;
      return { h: clamp(h), value, rough: 0.55 + (1 - braid * braid2) * 0.2, rim: braid * braid2 * 0.6, tint: 1 };
    },
  },
  pipe: {
    tile: 2.0,
    paint(u, v) {
      const flange = 1 - smooth(0.006, 0.014, Math.min(lineDist(v, 0.5), lineDist(v, 0.25)));
      const h = 0.55 + 0.04 * fbm(u, v, 5, 27) + flange * 0.28;
      const rust = smooth(0.6, 0.78, fbm(u, v, 4, 51)) * smooth(0.3, 0.9, fbm(u * 0.2, v, 3, 61));
      const value = 0.52 + (fbm(u, v, 6, 27) - 0.5) * 0.12 + flange * 0.1 - rust * 0.16;
      return { h: clamp(h), value, rough: 0.4 + rust * 0.4, rim: flange + rust * 0.2, tint: 1 - rust * 0.5 };
    },
  },
  'mechanical-assembly': {
    tile: 1.0,
    paint(u, v) {
      const groove = 1 - smooth(0.004, 0.01, lineDist(u, 1 / 16));
      const bolt = 1 - smooth(0.012, 0.02, Math.min(dotDist(u, v, 0.06, 0.06), dotDist(u, v, 0.94, 0.94)));
      const oil = smooth(0.55, 0.85, fbm(u, v, 3, 71));
      const h = 0.55 - groove * 0.12 + bolt * 0.3 + 0.02 * fbm(u, v, 9, 71);
      const value = 0.5 + (fbm(u, v, 5, 71) - 0.5) * 0.14 - oil * 0.12 + bolt * 0.08;
      return { h: clamp(h), value, rough: 0.34 + oil * 0.2, rim: Math.max(groove * 0.3, bolt), tint: 1 - oil * 0.4 };
    },
  },
  'institutional-furnishing': {
    tile: 1.0,
    paint(u, v) {
      const joint = 1 - smooth(0.003, 0.008, lineDist(v, 0.5));
      const grain = fbm(u * 0.25, v * 8, 6, 33, 3);
      const scuff = smooth(0.64, 0.8, fbm(u, v, 7, 93));
      const h = 0.6 + (grain - 0.5) * 0.0 - joint * 0.1 - scuff * 0.05;
      const value = 0.6 + (grain - 0.5) * 0.1 - scuff * 0.14 - joint * 0.08;
      return { h: clamp(h), value, rough: 0.3 + scuff * 0.35, rim: joint * 0.6 + scuff * 0.3, tint: 1 - scuff * 0.3 };
    },
  },
  floor: {
    tile: 2.0,
    paint(u, v) {
      const joint = 1 - smooth(0.003, 0.01, Math.min(lineDist(u, 0.5), lineDist(v, 0.5)));
      const wear = smooth(0.55, 0.72, fbm(u * 0.5, v * 2, 4, 101));
      const stain = smooth(0.6, 0.8, fbm(u, v, 3, 111));
      const h = 0.6 - joint * 0.22 + 0.03 * fbm(u, v, 8, 101);
      const value = 0.52 + (fbm(u, v, 6, 101) - 0.5) * 0.14 - joint * 0.16 - stain * 0.12 + wear * 0.06;
      return {
        h: clamp(h),
        value,
        rough: 0.44 - wear * 0.16 + stain * 0.3,
        rim: joint * 0.5,
        tint: 1 - stain * 0.4,
      };
    },
  },
  entity: {
    tile: 1.0,
    paint(u, v) {
      const sinew = fbm(u * 2, v * 0.6, 7, 137, 4);
      const wet = smooth(0.55, 0.8, fbm(u, v, 3, 149));
      const h = 0.45 + (sinew - 0.5) * 0.5;
      const value = 0.42 + (sinew - 0.5) * 0.3 - wet * 0.1;
      return { h: clamp(h), value, rough: 0.36 + (1 - wet) * 0.3, rim: wet * 0.7, tint: 0.7 };
    },
  },
};

// ---- write the five channels per surface --------------------------------------------------------

const COLOR_SIZE = 512;
const MAP_SIZE = 256;

function channels(spec) {
  const size = MAP_SIZE;
  const height = new Float32Array(size * size);
  const value = new Float32Array(size * size);
  const rough = new Float32Array(size * size);
  const rim = new Float32Array(size * size);
  const tint = new Float32Array(size * size);
  for (let y = 0; y < size; y++) {
    for (let x = 0; x < size; x++) {
      const i = y * size + x;
      const p = spec.paint((x + 0.5) / size, (y + 0.5) / size);
      height[i] = p.h;
      value[i] = p.value;
      rough[i] = p.rough;
      rim[i] = p.rim;
      tint[i] = p.tint;
    }
  }
  return { size, height, value, rough, rim, tint };
}

for (const [name, spec] of Object.entries(SURFACES)) {
  const ch = channels(spec);
  const s = ch.size;

  // Colour: structure at about half value, written at twice the size for the close look.
  const colour = new Uint8Array(COLOR_SIZE * COLOR_SIZE * 4);
  for (let y = 0; y < COLOR_SIZE; y++) {
    for (let x = 0; x < COLOR_SIZE; x++) {
      const u = (x + 0.5) / COLOR_SIZE;
      const v = (y + 0.5) / COLOR_SIZE;
      const p = spec.paint(u, v);
      const base = clamp(p.value) * 255;
      const warm = clamp((p.rim * 0.25 + (1 - p.tint) * 0.5)) * 22;
      const i = (y * COLOR_SIZE + x) * 4;
      colour[i] = clamp((base + warm) / 255) * 255;
      colour[i + 1] = clamp((base + warm * 0.55) / 255) * 255;
      colour[i + 2] = clamp((base - warm * 0.35) / 255) * 255;
      colour[i + 3] = 255;
    }
  }
  write(`${name}_color.png`, COLOR_SIZE, COLOR_SIZE, colour);

  // Normal: from the height field, tangent space, +Y down the image, as a box face reads it.
  const normal = new Uint8Array(s * s * 4);
  const at = (x, y) => ch.height[((y + s) % s) * s + ((x + s) % s)];
  for (let y = 0; y < s; y++) {
    for (let x = 0; x < s; x++) {
      const dx = (at(x + 1, y) - at(x - 1, y)) * 6;
      const dy = (at(x, y + 1) - at(x, y - 1)) * 6;
      const len = Math.hypot(dx, dy, 1);
      const i = (y * s + x) * 4;
      normal[i] = clamp((-dx / len) * 0.5 + 0.5) * 255;
      normal[i + 1] = clamp((dy / len) * 0.5 + 0.5) * 255;
      normal[i + 2] = clamp((1 / len) * 0.5 + 0.5) * 255;
      normal[i + 3] = 255;
    }
  }
  write(`${name}_normal.png`, s, s, normal);

  const roughImg = new Uint8Array(s * s * 4);
  const ao = new Uint8Array(s * s * 4);
  const mask = new Uint8Array(s * s * 4);
  for (let y = 0; y < s; y++) {
    for (let x = 0; x < s; x++) {
      const i = (y * s + x) * 4;
      const r = clamp(ch.rough[y * s + x]) * 255;
      roughImg[i] = r;
      roughImg[i + 1] = r;
      roughImg[i + 2] = r;
      roughImg[i + 3] = 255;

      // Occlusion from the height: a crevice is darker, and the coarse field dims the whole tile.
      const crevice = 0.45 + 0.55 * smooth(0, 0.55, ch.height[y * s + x]);
      const broad = 0.85 + 0.15 * fbm((x + 0.5) / s, (y + 0.5) / s, 3, 211);
      const a = clamp(crevice * broad) * 255;
      ao[i] = a;
      ao[i + 1] = a;
      ao[i + 2] = a;
      ao[i + 3] = 255;

      // r = tint weight, g = rim weight, b = self illum (none of these surfaces emits).
      mask[i] = clamp(ch.tint[y * s + x]) * 255;
      mask[i + 1] = clamp(ch.rim[y * s + x]) * 255;
      mask[i + 2] = 0;
      mask[i + 3] = 255;
    }
  }
  write(`${name}_rough.png`, s, s, roughImg);
  write(`${name}_ao.png`, s, s, ao);
  write(`${name}_mask.png`, s, s, mask);
  console.log(`${name}: color ${COLOR_SIZE}², normal/rough/ao/mask ${s}²`);
}

// ---- the defaults, held in this tree ------------------------------------------------------------
// The family template sends missing channels to `materials/default/default_mask.tga` and
// `default_ao.tga`. This tree holds the same three images the family defaults folder holds
// (`F:/Documents/materials/default/`): a mask, an AO of 1, and a flat roughness.
function flat(size, rgba) {
  const img = new Uint8Array(size * size * 4);
  for (let i = 0; i < size * size; i++) img.set(rgba, i * 4);
  return img;
}
write('default/default_mask.png', 8, 8, flat(8, [255, 255, 255, 255]));
write('default/default_ao.png', 8, 8, flat(8, [255, 255, 255, 255]));
write('default/default_rough.png', 8, 8, flat(8, [128, 128, 128, 255]));
console.log('defaults: mask, ao, rough');
