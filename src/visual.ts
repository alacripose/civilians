// CIVILIANS — the visual production pass.
//
// The core still owns the world: every colliding shape is a brush the core handed back, and this
// file adds no collision at all. What it adds is what section 5 of the contract asks for and a
// blockout cannot give (`civilians_game_contract.md:1218-1219`):
//
//   * material families that read by shape and treatment (`:307`, `:319`), painted with
//     hand-drawn maps — formwork seams, lap seams and rivet rows, cast pitting, plank grain,
//     hazard bands — with low-frequency structure and no indiscriminate noise;
//   * the facility's ordinary lights (`:326`): sodium, work, warning, instrument, indicator and
//     emergency light, each a fixture in the world, and each switchable lamp already the core's;
//   * machine models distinct by role and function (`:1227`), and an entity with anatomy and
//     animation (`:1228`) that is thin, dark and usually partly occluded (`:355`);
//   * pipes, cables and mechanical assemblies as surface runs and props (`:307`);
//   * dust (`:1231`) and institutional markings (`:1232`).
//
// **No words.** `:1584` forbids invented lore, so every marking here is non-verbal: a painted
// band, a chevron, a circle, a square, a triangle, a tally. The plan on the wall is the existing
// drawing and not a label.
//
// Everything is deterministic (a seeded generator), so two captures of one pose are one image.

import * as THREE from 'three';

// The core's material vocabulary, in the core's numbering (`core/src/world.rs`).
export const MAT_CONCRETE = 0;
export const MAT_STEEL = 1;
export const MAT_GRATE = 2;
export const MAT_DOOR = 3;
export const MAT_LAMP = 4;
export const MAT_PUMP = 5;
export const MAT_FOUNDRY = 6;
export const MAT_RUINED = 7;
export const MAT_SIGN = 8;
export const MAT_MAP = 9;
export const MAT_LAMP_SODIUM = 10;
export const MAT_LAMP_COOL = 11;
export const MAT_LAMP_RED = 12;
export const MAT_DOOR_PUMP = 13;
export const MAT_DOOR_FOUNDRY = 14;
export const MAT_PERSONAL_WOOD = 15;
export const MAT_PERSONAL_CLOTH = 16;
export const MAT_PERSONAL_TIN = 17;
export const MAT_LAMP_PERSONAL = 18;
export const MAT_TRACE_BOARD = 19;
export const MAT_TRACE_PEG = 20;
export const MAT_TRACE_CARD = 21;
export const MAT_TRACE_LOCKER = 22;

export const KIND_DOOR = 1;

/// The palette, desaturated (`:325`): the districts differ by material and light, not by hue.
export const MAT_COLOR: Record<number, number> = {
  [MAT_CONCRETE]: 0x5f666c,
  [MAT_STEEL]: 0x8b949c,
  [MAT_GRATE]: 0x7ea2b4,
  [MAT_DOOR]: 0xcfae74,
  [MAT_LAMP]: 0xffe7b8,
  [MAT_PUMP]: 0x50635f,
  [MAT_FOUNDRY]: 0x6a554c,
  [MAT_RUINED]: 0x4a473f,
  [MAT_SIGN]: 0xe8e3d4,
  [MAT_MAP]: 0x9cb4c6,
  [MAT_DOOR_PUMP]: 0x6d9c95,
  [MAT_DOOR_FOUNDRY]: 0xb98a58,
  [MAT_PERSONAL_WOOD]: 0x8a6a45,
  [MAT_PERSONAL_CLOTH]: 0x6f7c63,
  [MAT_PERSONAL_TIN]: 0xb9b0a0,
  [MAT_LAMP_PERSONAL]: 0xffd9a0,
  [MAT_TRACE_BOARD]: 0x7d5a3a,
  [MAT_TRACE_PEG]: 0xd9cfae,
  [MAT_TRACE_CARD]: 0xe4dfd0,
  [MAT_TRACE_LOCKER]: 0x6d7378,
};

/// What a district's light gives: the panel colour, the light colour, its power and its reach.
export type LampTone = { bulb: number; light: number; power: number; range: number };
export const LAMP_TONE: Record<number, LampTone> = {
  [MAT_LAMP]: { bulb: 0xffe7b8, light: 0xffdca8, power: 12, range: 20 },
  [MAT_LAMP_SODIUM]: { bulb: 0xffc76b, light: 0xffb45a, power: 9, range: 16 },
  [MAT_LAMP_COOL]: { bulb: 0xe4eaee, light: 0xd6e0e6, power: 14, range: 24 },
  [MAT_LAMP_RED]: { bulb: 0xff8a76, light: 0xff6a52, power: 7, range: 12 },
  [MAT_LAMP_PERSONAL]: { bulb: 0xffd9a0, light: 0xffc27a, power: 6, range: 9 },
};

/// The three machines' paint, so a role reads at a distance: light grey porter, ochre fitter,
/// green sweeper. `:1361` roles, `:1227` machine models.
export const MACHINE_COLOR: Record<number, number> = {
  0: 0x87939c,
  1: 0xa8845c,
  2: 0x7c9280,
};

const TILE = 2.0;

type Rand = () => number;

/// A deterministic generator: two captures of one pose must be one image.
function seeded(seed: number): Rand {
  let s = seed >>> 0 || 1;
  return () => {
    s = (Math.imul(s, 1664525) + 1013904223) >>> 0;
    return s / 4294967296;
  };
}

const grey = (v: number, a = 1) => `rgba(${v | 0},${v | 0},${v | 0},${a})`;

function paint(
  size: number,
  seed: number,
  draw: (c: CanvasRenderingContext2D, s: number, r: Rand) => void,
): THREE.Texture {
  const el = document.createElement('canvas');
  el.width = size;
  el.height = size;
  const c = el.getContext('2d');
  if (!c) throw new Error('no canvas 2d context for a material map');
  draw(c, size, seeded(seed));
  const t = new THREE.CanvasTexture(el);
  // The canvas is drawn the way a wall is seen: its foot at the bottom of the image. A box face
  // samples v = 0 at its foot, so the image is not flipped. Measured 2026-12-10: with the default
  // flip a door wore its hazard band across the top and a wall its water stains along the ceiling.
  t.flipY = false;
  t.wrapS = THREE.RepeatWrapping;
  t.wrapT = THREE.RepeatWrapping;
  t.colorSpace = THREE.SRGBColorSpace;
  t.anisotropy = 4;
  return t;
}

const MAPS = new Map<string, THREE.Texture>();

/// The maps. Each is painted in near-white grey so the material's own palette colour is the
/// colour: one steel map serves every painted steel in the facility.
const MAP_DRAW: Record<string, () => THREE.Texture> = {
  // Industrial concrete: board-marked, with tie holes, damp at the foot and a pour seam.
  concrete: () =>
    paint(256, 7, (c, s, r) => {
      c.fillStyle = grey(232);
      c.fillRect(0, 0, s, s);
      for (let i = 0; i < 150; i++) {
        const x = r() * s;
        const y = r() * s;
        const rad = 12 + r() * 54;
        const g = c.createRadialGradient(x, y, 0, x, y, rad);
        const tone = r() > 0.5 ? 255 : 30;
        g.addColorStop(0, grey(tone, 0.03 + r() * 0.05));
        g.addColorStop(1, grey(tone, 0));
        c.fillStyle = g;
        c.beginPath();
        c.arc(x, y, rad, 0, Math.PI * 2);
        c.fill();
      }
      c.strokeStyle = grey(152, 0.5);
      c.lineWidth = 3;
      c.beginPath();
      c.moveTo(s * 0.5, 0);
      c.lineTo(s * 0.5, s);
      c.stroke();
      c.beginPath();
      c.moveTo(0, s * 0.5);
      c.lineTo(s, s * 0.5);
      c.stroke();
      c.strokeStyle = grey(255, 0.22);
      c.lineWidth = 1;
      c.beginPath();
      c.moveTo(s * 0.5 + 3, 0);
      c.lineTo(s * 0.5 + 3, s);
      c.stroke();
      for (const [x, y] of [
        [s * 0.18, s * 0.18],
        [s * 0.82, s * 0.18],
        [s * 0.18, s * 0.82],
        [s * 0.82, s * 0.82],
      ] as const) {
        c.fillStyle = grey(120, 0.55);
        c.beginPath();
        c.arc(x, y, 4, 0, Math.PI * 2);
        c.fill();
      }
      const damp = c.createLinearGradient(0, s * 0.6, 0, s);
      damp.addColorStop(0, grey(80, 0));
      damp.addColorStop(1, grey(80, 0.32));
      c.fillStyle = damp;
      c.fillRect(0, s * 0.6, s, s * 0.4);
      for (let i = 0; i < 10; i++) {
        const x = r() * s;
        const top = s * (0.15 + r() * 0.4);
        const len = s * (0.2 + r() * 0.55);
        const st = c.createLinearGradient(0, top, 0, top + len);
        st.addColorStop(0, grey(110, 0.18));
        st.addColorStop(1, grey(110, 0));
        c.fillStyle = st;
        c.fillRect(x, top, 2 + r() * 6, len);
      }
    }),

  // Painted steel: one lap seam with a rivet row, chipped edges, a hand's wear band.
  steel: () =>
    paint(256, 13, (c, s, r) => {
      c.fillStyle = grey(240);
      c.fillRect(0, 0, s, s);
      c.fillStyle = grey(224);
      c.fillRect(s * 0.62, 0, s * 0.38, s);
      c.strokeStyle = grey(148, 0.8);
      c.lineWidth = 2;
      c.beginPath();
      c.moveTo(s * 0.62, 0);
      c.lineTo(s * 0.62, s);
      c.stroke();
      c.strokeStyle = grey(248, 0.45);
      c.lineWidth = 1;
      c.beginPath();
      c.moveTo(s * 0.62 + 3, 0);
      c.lineTo(s * 0.62 + 3, s);
      c.stroke();
      for (let y = 8; y < s; y += 20) {
        c.fillStyle = grey(118, 0.9);
        c.beginPath();
        c.arc(s * 0.665, y, 3.4, 0, Math.PI * 2);
        c.fill();
        c.fillStyle = grey(252, 0.8);
        c.beginPath();
        c.arc(s * 0.665 - 1, y - 1, 1.5, 0, Math.PI * 2);
        c.fill();
      }
      for (let i = 0; i < 22; i++) {
        c.fillStyle = grey(150, 0.18 + r() * 0.3);
        c.fillRect(r() * s, r() * s, 2 + r() * 12, 1 + r() * 2);
      }
      const wear = c.createLinearGradient(0, s * 0.48, 0, s * 0.74);
      wear.addColorStop(0, grey(255, 0));
      wear.addColorStop(0.5, grey(255, 0.2));
      wear.addColorStop(1, grey(255, 0));
      c.fillStyle = wear;
      c.fillRect(0, s * 0.48, s, s * 0.26);
    }),

  // Riveted metal: dense rows, so a structural plate is not a painted door.
  rivet: () =>
    paint(256, 29, (c, s, r) => {
      c.fillStyle = grey(218);
      c.fillRect(0, 0, s, s);
      for (let row = 0; row < 4; row++) {
        const y = s * (0.14 + row * 0.24);
        c.strokeStyle = grey(160, 0.5);
        c.lineWidth = 2;
        c.beginPath();
        c.moveTo(0, y + 8);
        c.lineTo(s, y + 8);
        c.stroke();
        for (let x = 6; x < s; x += 22) {
          c.fillStyle = grey(130);
          c.beginPath();
          c.arc(x, y, 4.2, 0, Math.PI * 2);
          c.fill();
          c.fillStyle = grey(240, 0.85);
          c.beginPath();
          c.arc(x - 1.2, y - 1.2, 1.8, 0, Math.PI * 2);
          c.fill();
        }
      }
      for (let i = 0; i < 260; i++) {
        c.fillStyle = grey(r() > 0.5 ? 255 : 60, 0.05);
        c.fillRect(r() * s, r() * s, 2, 2);
      }
    }),

  // Cast iron: coarse, pitted, with the dark skin of a casting.
  iron: () =>
    paint(256, 41, (c, s, r) => {
      c.fillStyle = grey(206);
      c.fillRect(0, 0, s, s);
      for (let i = 0; i < 1800; i++) {
        const v = r() > 0.42 ? 120 : 230;
        c.fillStyle = grey(v, 0.06 + r() * 0.16);
        c.beginPath();
        c.arc(r() * s, r() * s, 1 + r() * 3, 0, Math.PI * 2);
        c.fill();
      }
      for (let i = 0; i < 26; i++) {
        const x = r() * s;
        const y = r() * s;
        c.strokeStyle = grey(120, 0.22);
        c.lineWidth = 1;
        c.beginPath();
        c.moveTo(x, y);
        c.lineTo(x + (r() - 0.5) * 40, y + (r() - 0.5) * 40);
        c.stroke();
      }
    }),

  // Plank board: four boards, grain, a nail at each end of each board.
  wood: () =>
    paint(256, 53, (c, s, r) => {
      c.fillStyle = grey(232);
      c.fillRect(0, 0, s, s);
      for (let b = 0; b < 4; b++) {
        const y = (b * s) / 4;
        c.strokeStyle = grey(160, 0.55);
        c.lineWidth = 2;
        c.beginPath();
        c.moveTo(0, y);
        c.lineTo(s, y);
        c.stroke();
        c.fillStyle = grey(232, 0.25);
        c.fillRect(0, y + 3, s, 4);
        for (let g = 0; g < 7; g++) {
          const gy = y + 8 + r() * (s / 4 - 14);
          c.strokeStyle = grey(170, 0.2 + r() * 0.2);
          c.lineWidth = 1;
          c.beginPath();
          c.moveTo(0, gy);
          const amp = 1 + r() * 3;
          for (let x = 0; x <= s; x += 8) c.lineTo(x, gy + Math.sin(x * 0.05 + b) * amp);
          c.stroke();
        }
        c.fillStyle = grey(110, 0.6);
        c.beginPath();
        c.arc(18 + r() * 20, y + (s / 4) * 0.5, 2.2, 0, Math.PI * 2);
        c.fill();
        c.beginPath();
        c.arc(s - 20 - r() * 20, y + (s / 4) * 0.5, 2.2, 0, Math.PI * 2);
        c.fill();
      }
    }),

  // Cloth: a coarse weave and a few stains, matte so it never reads as a machine.
  cloth: () =>
    paint(256, 67, (c, s, r) => {
      c.fillStyle = grey(222);
      c.fillRect(0, 0, s, s);
      for (let x = 0; x < s; x += 4) {
        c.fillStyle = grey(x % 8 === 0 ? 186 : 220, 0.35);
        c.fillRect(x, 0, 2, s);
      }
      for (let y = 0; y < s; y += 4) {
        c.fillStyle = grey(y % 8 === 0 ? 186 : 220, 0.35);
        c.fillRect(0, y, s, 2);
      }
      for (let i = 0; i < 5; i++) {
        const x = r() * s;
        const y = r() * s;
        const rad = 10 + r() * 30;
        const g = c.createRadialGradient(x, y, 0, x, y, rad);
        g.addColorStop(0, grey(120, 0.18));
        g.addColorStop(1, grey(120, 0));
        c.fillStyle = g;
        c.beginPath();
        c.arc(x, y, rad, 0, Math.PI * 2);
        c.fill();
      }
    }),

  // Tin: bright metal, dents, and the dark bloom of old rust.
  tin: () =>
    paint(256, 79, (c, s, r) => {
      c.fillStyle = grey(238);
      c.fillRect(0, 0, s, s);
      for (let i = 0; i < 14; i++) {
        const x = r() * s;
        const y = r() * s;
        const rad = 14 + r() * 44;
        const g = c.createRadialGradient(x - rad * 0.3, y - rad * 0.3, 0, x, y, rad);
        g.addColorStop(0, grey(255, 0.3));
        g.addColorStop(0.7, grey(190, 0.18));
        g.addColorStop(1, grey(150, 0.12));
        c.fillStyle = g;
        c.beginPath();
        c.arc(x, y, rad, 0, Math.PI * 2);
        c.fill();
      }
      for (let i = 0; i < 7; i++) {
        const x = r() * s;
        const y = r() * s;
        c.fillStyle = grey(120, 0.35);
        c.beginPath();
        c.ellipse(x, y, 4 + r() * 12, 3 + r() * 8, r() * 3, 0, Math.PI * 2);
        c.fill();
      }
    }),

  // Grating: bars and cross ties. Transparent between them where the page asks for it.
  grate: () =>
    paint(128, 91, (c, s) => {
      c.fillStyle = grey(88);
      c.fillRect(0, 0, s, s);
      c.fillStyle = grey(190);
      for (let x = 0; x < s; x += 12) c.fillRect(x, 0, 6, s);
      for (let y = 0; y < s; y += 32) c.fillRect(0, y, s, 5);
    }),

  // The institutional sign: a pale plate, one dark band, one painted mark. No words.
  plate: () =>
    paint(128, 103, (c, s, r) => {
      c.fillStyle = grey(232);
      c.fillRect(0, 0, s, s);
      c.fillStyle = grey(90, 0.85);
      c.fillRect(0, s * 0.1, s, s * 0.16);
      c.strokeStyle = grey(80, 0.8);
      c.lineWidth = 6;
      c.beginPath();
      c.arc(s * 0.5, s * 0.62, s * 0.2, 0, Math.PI * 2);
      c.stroke();
      for (let i = 0; i < 40; i++) {
        c.fillStyle = grey(140, 0.12);
        c.fillRect(r() * s, r() * s, 2 + r() * 6, 2);
      }
    }),

  // The wall plan: rooms and a corridor, drawn. A drawing, not a label.
  plan: () =>
    paint(256, 113, (c, s) => {
      c.fillStyle = grey(226);
      c.fillRect(0, 0, s, s);
      c.strokeStyle = grey(110, 0.85);
      c.lineWidth = 4;
      c.strokeRect(s * 0.12, s * 0.12, s * 0.32, s * 0.3);
      c.strokeRect(s * 0.56, s * 0.12, s * 0.3, s * 0.48);
      c.strokeRect(s * 0.12, s * 0.56, s * 0.32, s * 0.3);
      c.strokeRect(s * 0.56, s * 0.68, s * 0.3, s * 0.18);
      c.strokeStyle = grey(120, 0.5);
      c.lineWidth = 3;
      c.beginPath();
      c.moveTo(s * 0.44, s * 0.27);
      c.lineTo(s * 0.56, s * 0.27);
      c.moveTo(s * 0.28, s * 0.42);
      c.lineTo(s * 0.28, s * 0.56);
      c.stroke();
    }),

  // The shift board: slots with cards, and the one slot with no card.
  board: () =>
    paint(256, 127, (c, s, r) => {
      c.fillStyle = grey(196);
      c.fillRect(0, 0, s, s);
      for (let row = 0; row < 3; row++) {
        for (let col = 0; col < 4; col++) {
          const x = s * (0.08 + col * 0.23);
          const y = s * (0.1 + row * 0.27);
          if (row === 1 && col === 2) continue;
          c.fillStyle = grey(228);
          c.fillRect(x, y, s * 0.17, s * 0.2);
          c.strokeStyle = grey(140, 0.7);
          c.lineWidth = 1;
          c.strokeRect(x, y, s * 0.17, s * 0.2);
          c.fillStyle = grey(150, 0.4);
          c.fillRect(x + 5, y + s * 0.07, s * 0.11, 2);
          c.fillRect(x + 5, y + s * 0.11, s * 0.09, 2);
        }
      }
      for (let i = 0; i < 40; i++) {
        c.fillStyle = grey(r() > 0.5 ? 255 : 90, 0.05);
        c.fillRect(r() * s, r() * s, 3, 3);
      }
    }),

  // A punched card: pale, ruled, a punched hole and a colour band.
  card: () =>
    paint(128, 139, (c, s, r) => {
      c.fillStyle = grey(236);
      c.fillRect(0, 0, s, s);
      c.fillStyle = grey(150, 0.55);
      c.fillRect(0, 0, s, s * 0.18);
      for (let y = s * 0.3; y < s * 0.9; y += s * 0.12) {
        c.fillStyle = grey(180, 0.55);
        c.fillRect(s * 0.14, y, s * 0.72, 2);
      }
      c.fillStyle = grey(90, 0.9);
      c.beginPath();
      c.arc(s * 0.5, s * 0.24, 3, 0, Math.PI * 2);
      c.fill();
      for (let i = 0; i < 6; i++) {
        c.fillStyle = grey(120, 0.4);
        c.fillRect(s * (0.2 + i * 0.1), s * 0.06, 4, 5);
      }
    }),

  // A locker: painted, with vent slots and a handle.
  locker: () =>
    paint(128, 151, (c, s) => {
      c.fillStyle = grey(228);
      c.fillRect(0, 0, s, s);
      c.strokeStyle = grey(150, 0.7);
      c.lineWidth = 2;
      c.strokeRect(4, 4, s - 8, s - 8);
      c.fillStyle = grey(120, 0.6);
      for (let i = 0; i < 4; i++) c.fillRect(s * 0.3, s * (0.16 + i * 0.05), s * 0.4, 4);
      c.fillRect(s * 0.78, s * 0.5, 6, s * 0.12);
    }),

  // A door: painted steel, a lap seam and wear. The hazard band is not in this map: a leaf's two
  // faces are mirrored vertically, so a band painted into the map sits at the foot on one side of
  // the wall and at the head on the other. The band is its own geometry, below.
  door: () =>
    paint(128, 163, (c, s, r) => {
      c.fillStyle = grey(238);
      c.fillRect(0, 0, s, s);
      c.fillStyle = grey(226);
      c.fillRect(s * 0.52, 0, s * 0.48, s);
      c.strokeStyle = grey(160, 0.55);
      c.lineWidth = 2;
      c.beginPath();
      c.moveTo(s * 0.52, 0);
      c.lineTo(s * 0.52, s);
      c.stroke();
      for (let i = 0; i < 18; i++) {
        c.fillStyle = grey(150, 0.16 + r() * 0.2);
        c.fillRect(r() * s, r() * s, 2 + r() * 8, 1 + r() * 2);
      }
    }),

  // A hazard band: diagonal stripes on a pale ground, worn through in patches.
  chevron: () =>
    paint(128, 199, (c, s) => {
      c.fillStyle = grey(214, 0.85);
      c.fillRect(0, 0, s, s);
      c.fillStyle = grey(96, 0.9);
      for (let x = -s; x < s * 2; x += 40) {
        c.beginPath();
        c.moveTo(x, s);
        c.lineTo(x + 20, 0);
        c.lineTo(x + 40, 0);
        c.lineTo(x + 20, s);
        c.closePath();
        c.fill();
      }
      for (let i = 0; i < 40; i++) {
        c.clearRect((i * 37) % s, (i * 53) % s, 3, 3);
      }
    }),

  // A painted floor lane: pale, worn through in patches, transparent elsewhere.
  lane: () =>
    paint(128, 173, (c, s, r) => {
      c.clearRect(0, 0, s, s);
      c.fillStyle = grey(210, 0.75);
      c.fillRect(0, s * 0.2, s, s * 0.6);
      for (let i = 0; i < 90; i++) {
        c.clearRect(r() * s, s * 0.2 + r() * s * 0.6, 1 + r() * 7, 1 + r() * 3);
      }
    }),

  // A lamp's glow, for the halo a lit bulb throws into the air.
  glow: () =>
    paint(128, 181, (c, s) => {
      const g = c.createRadialGradient(s * 0.5, s * 0.5, 0, s * 0.5, s * 0.5, s * 0.5);
      g.addColorStop(0, 'rgba(255,255,255,1)');
      g.addColorStop(0.35, 'rgba(255,255,255,0.45)');
      g.addColorStop(1, 'rgba(255,255,255,0)');
      c.clearRect(0, 0, s, s);
      c.fillStyle = g;
      c.fillRect(0, 0, s, s);
    }),

  // A dust mote.
  dust: () =>
    paint(32, 191, (c, s) => {
      const g = c.createRadialGradient(s * 0.5, s * 0.5, 0, s * 0.5, s * 0.5, s * 0.5);
      g.addColorStop(0, 'rgba(255,255,255,0.9)');
      g.addColorStop(1, 'rgba(255,255,255,0)');
      c.clearRect(0, 0, s, s);
      c.fillStyle = g;
      c.fillRect(0, 0, s, s);
    }),
};

export function map(name: string): THREE.Texture {
  let t = MAPS.get(name);
  if (!t) {
    const draw = MAP_DRAW[name];
    if (!draw) throw new Error(`no material map: ${name}`);
    t = draw();
    MAPS.set(name, t);
  }
  return t;
}

type Look = { tex: string; shininess: number; specular: number; bump: number };

/// What each material family answers the light with. Painted steel and cast metal take a low
/// sheen; concrete, ruin, wood and cloth stay matte, so a domestic object never reads as a
/// machine (`:319`).
const LOOK: Record<number, Look> = {
  [MAT_CONCRETE]: { tex: 'concrete', shininess: 2, specular: 0x101315, bump: 0.05 },
  [MAT_STEEL]: { tex: 'steel', shininess: 28, specular: 0x3a444a, bump: 0.02 },
  [MAT_GRATE]: { tex: 'grate', shininess: 18, specular: 0x40484c, bump: 0.02 },
  [MAT_DOOR]: { tex: 'door', shininess: 26, specular: 0x39424a, bump: 0.02 },
  [MAT_PUMP]: { tex: 'rivet', shininess: 10, specular: 0x222a2b, bump: 0.04 },
  [MAT_FOUNDRY]: { tex: 'iron', shininess: 14, specular: 0x2a2a28, bump: 0.05 },
  [MAT_RUINED]: { tex: 'concrete', shininess: 2, specular: 0x121413, bump: 0.06 },
  [MAT_SIGN]: { tex: 'plate', shininess: 8, specular: 0x1c1f20, bump: 0.01 },
  [MAT_MAP]: { tex: 'plan', shininess: 4, specular: 0x151a1c, bump: 0.01 },
  [MAT_DOOR_PUMP]: { tex: 'door', shininess: 26, specular: 0x39424a, bump: 0.02 },
  [MAT_DOOR_FOUNDRY]: { tex: 'door', shininess: 26, specular: 0x39424a, bump: 0.02 },
  [MAT_PERSONAL_WOOD]: { tex: 'wood', shininess: 4, specular: 0x141210, bump: 0.02 },
  [MAT_PERSONAL_CLOTH]: { tex: 'cloth', shininess: 1, specular: 0x101210, bump: 0.02 },
  [MAT_PERSONAL_TIN]: { tex: 'tin', shininess: 22, specular: 0x33393a, bump: 0.02 },
  [MAT_TRACE_BOARD]: { tex: 'board', shininess: 6, specular: 0x1a1714, bump: 0.01 },
  [MAT_TRACE_PEG]: { tex: 'wood', shininess: 6, specular: 0x1a1714, bump: 0.01 },
  [MAT_TRACE_CARD]: { tex: 'card', shininess: 2, specular: 0x14130f, bump: 0.01 },
  [MAT_TRACE_LOCKER]: { tex: 'locker', shininess: 24, specular: 0x353d40, bump: 0.02 },
};

const MATERIALS = new Map<number, THREE.Material>();

/// One material per brush family, so the palette is data and not a per-mesh decision.
export function surface(mat: number): THREE.Material {
  let m = MATERIALS.get(mat);
  if (m) return m;
  const look = LOOK[mat] ?? LOOK[MAT_CONCRETE];
  const mMap = map(look.tex);
  m = new THREE.MeshPhongMaterial({
    color: MAT_COLOR[mat] ?? 0x777777,
    map: mMap,
    bumpMap: mMap,
    bumpScale: look.bump,
    shininess: look.shininess,
    specular: look.specular,
  });
  MATERIALS.set(mat, m);
  return m;
}

/// The ladder is the one drawn thing that is seen through: it collides as a grate, and the bars
/// are the map's own bars.
export function ladderSurface(): THREE.Material {
  const m = new THREE.MeshLambertMaterial({
    color: MAT_COLOR[MAT_GRATE],
    map: map('grate'),
    transparent: true,
    opacity: 0.85,
    side: THREE.DoubleSide,
  });
  return m;
}

const GEOMETRY = new Map<string, THREE.BufferGeometry>();

/// A box whose texture is measured in metres, not in face widths: a 12 m wall and a 0.4 m tin get
/// the same size of formwork, rivet and plank. The UVs are the only thing changed.
export function boxGeometry(w: number, h: number, d: number, tile = TILE): THREE.BufferGeometry {
  const key = `${w.toFixed(3)}|${h.toFixed(3)}|${d.toFixed(3)}|${tile}`;
  let g = GEOMETRY.get(key);
  if (g) return g;
  g = new THREE.BoxGeometry(w, h, d);
  const uv = g.getAttribute('uv') as THREE.BufferAttribute;
  const faces: Array<[number, number]> = [
    [d, h],
    [d, h],
    [w, d],
    [w, d],
    [w, h],
    [w, h],
  ];
  for (let f = 0; f < 6; f++) {
    for (let v = 0; v < 4; v++) {
      const i = f * 4 + v;
      uv.setXY(i, (uv.getX(i) * faces[f][0]) / tile, (uv.getY(i) * faces[f][1]) / tile);
    }
  }
  uv.needsUpdate = true;
  GEOMETRY.set(key, g);
  return g;
}

/// One brush from the core's pack, as the detail pass reads it.
export type BrushRec = {
  min: [number, number, number];
  max: [number, number, number];
  kind: number;
  mat: number;
};

const WALL_MATS = new Set<number>([MAT_CONCRETE, MAT_PUMP, MAT_FOUNDRY, MAT_RUINED]);

export type Adder = (o: THREE.Object3D) => void;

/// The runs that make a wall a wall: a conduit and a cable at the height a fitter lays them, on
/// both faces, so a corridor reads as a service route and not as two planes (`:307` cables, pipes).
function wallRuns(recs: BrushRec[], add: Adder): void {
  const steel = new THREE.MeshPhongMaterial({ color: 0x5d6568, shininess: 34, specular: 0x2e3538 });
  const cable = new THREE.MeshLambertMaterial({ color: 0x24282c });
  for (const b of recs) {
    if (b.kind !== 0 || !WALL_MATS.has(b.mat)) continue;
    const sx = b.max[0] - b.min[0];
    const sy = b.max[1] - b.min[1];
    const sz = b.max[2] - b.min[2];
    const run = Math.max(sx, sz);
    const thick = Math.min(sx, sz);
    if (sy < 2.3 || thick > 0.55 || run < 3.2) continue;
    const alongX = sx >= sz;
    for (const side of [-1, 1]) {
      const face = alongX ? (side < 0 ? b.min[2] : b.max[2]) : side < 0 ? b.min[0] : b.max[0];
      const centre = face - side * 0.03;
      const length = run - 0.8;
      const mid = alongX
        ? [(b.min[0] + b.max[0]) * 0.5, 0, centre]
        : [centre, 0, (b.min[2] + b.max[2]) * 0.5];
      for (const [size, height, material] of [
        [0.075, 2.26, steel],
        [0.045, 2.5, cable],
      ] as const) {
        const box = new THREE.Mesh(
          boxGeometry(alongX ? length : size, size, alongX ? size : length, 1),
          material,
        );
        box.position.set(mid[0], b.min[1] + height, mid[2]);
        add(box);
      }
    }
  }
}

/// A painted lane on the floor, and the hazard band a doorway wears. Both are marks; neither is a
/// word.
function floorPaint(recs: BrushRec[], add: Adder): void {
  const laneMat = new THREE.MeshLambertMaterial({
    color: 0xc0ad83,
    map: map('lane'),
    transparent: true,
    opacity: 0.5,
    depthWrite: false,
    polygonOffset: true,
    polygonOffsetFactor: -2,
  });
  const hazard = new THREE.MeshLambertMaterial({
    color: 0xbdae91,
    map: map('door'),
    transparent: true,
    opacity: 0.75,
    depthWrite: false,
    polygonOffset: true,
    polygonOffsetFactor: -2,
  });
  const plane = (w: number, d: number, x: number, z: number, y: number, m: THREE.Material) => {
    const p = new THREE.Mesh(new THREE.PlaneGeometry(w, d), m);
    p.rotation.x = -Math.PI / 2;
    p.position.set(x, y, z);
    add(p);
  };

  // The thresholds: every door brush gets a band across its opening, where a boot wears it.
  for (const b of recs) {
    if (b.kind !== KIND_DOOR) continue;
    const sx = b.max[0] - b.min[0];
    const sz = b.max[2] - b.min[2];
    const cx = (b.min[0] + b.max[0]) * 0.5;
    const cz = (b.min[2] + b.max[2]) * 0.5;
    if (sx >= sz) plane(sx - 0.1, 0.34, cx, cz, 0.006, hazard);
    else plane(0.34, sz - 0.1, cx, cz, 0.006, hazard);
  }

  // The lanes. A hand's width of paint down the middle of the ways people walk.
  const lines: Array<[number, number, number, number]> = [
    [-0.62, -3.9, -0.62, 3.9],
    [0.62, -3.9, 0.62, 3.9],
    [-1.1, 4.6, -1.1, 11.6],
    [0.9, -15.5, 0.9, -4.5],
    [27.6, -12.5, 38.4, -12.5],
  ];
  for (const [x1, z1, x2, z2] of lines) {
    const w = Math.abs(x2 - x1) || 0.12;
    const d = Math.abs(z2 - z1) || 0.12;
    plane(w, d === 0 ? 0.12 : d, (x1 + x2) / 2, (z1 + z2) / 2, 0.005, laneMat);
  }
}

/// The painted band at a door's foot: its own geometry, on both faces, so it is at the foot from
/// either side of the wall.
export function hazardBand(width: number): THREE.Group {
  const group = new THREE.Group();
  const material = new THREE.MeshLambertMaterial({
    map: map('chevron'),
    transparent: true,
    opacity: 0.85,
    depthWrite: false,
    polygonOffset: true,
    polygonOffsetFactor: -2,
  });
  for (const side of [1, -1]) {
    const band = new THREE.Mesh(new THREE.PlaneGeometry(width, 0.28), material);
    band.position.z = side * 0.004;
    if (side < 0) band.rotation.y = Math.PI;
    group.add(band);
  }
  return group;
}

/// A district's mark, painted on its door: a square, a triangle, a circle. Abstract on purpose —
/// a mark cannot invent lore the way a word can.
export function doorMark(mat: number): THREE.Mesh {
  const colour = mat === MAT_DOOR_PUMP ? 0xdfe8e2 : mat === MAT_DOOR_FOUNDRY ? 0xf0dcc0 : 0xe8e2cf;
  const el = document.createElement('canvas');
  el.width = 64;
  el.height = 64;
  const c = el.getContext('2d');
  if (!c) throw new Error('no canvas 2d context for a door mark');
  c.clearRect(0, 0, 64, 64);
  c.strokeStyle = `#${colour.toString(16).padStart(6, '0')}`;
  c.lineWidth = 5;
  c.beginPath();
  if (mat === MAT_DOOR_PUMP) {
    for (let i = 0; i < 3; i++) {
      c.moveTo(14, 20 + i * 12);
      c.lineTo(50, 20 + i * 12);
    }
  } else if (mat === MAT_DOOR_FOUNDRY) {
    c.moveTo(32, 14);
    c.lineTo(52, 48);
    c.lineTo(12, 48);
    c.closePath();
  } else {
    c.arc(32, 32, 18, 0, Math.PI * 2);
  }
  c.stroke();
  const tex = new THREE.CanvasTexture(el);
  tex.colorSpace = THREE.SRGBColorSpace;
  const mark = new THREE.Mesh(
    new THREE.PlaneGeometry(0.3, 0.3),
    new THREE.MeshBasicMaterial({ map: tex, transparent: true, opacity: 0.7, depthWrite: false }),
  );
  return mark;
}

/// The facility's ordinary lights that are not a lamp brush: the warning beacon beside a door, the
/// instrument panel with its electrical indicators, and the emergency light in the ruin. They are
/// fixtures, so they add no colliding geometry and no new control (`:285`).
function fixtures(add: Adder): void {
  const housing = new THREE.MeshPhongMaterial({ color: 0x3d4145, shininess: 30, specular: 0x22282b });
  const cage = new THREE.MeshPhongMaterial({ color: 0x2c3033, shininess: 20, specular: 0x1a1f21 });
  const panel = new THREE.MeshPhongMaterial({ color: 0x5d666b, shininess: 18, specular: 0x272d30 });

  const beacon = (x: number, y: number, z: number, facing: number) => {
    const g = new THREE.Group();
    const body = new THREE.Mesh(boxGeometry(0.16, 0.2, 0.12, 1), housing);
    g.add(body);
    const lens = new THREE.Mesh(
      new THREE.SphereGeometry(0.075, 10, 8),
      new THREE.MeshBasicMaterial({ color: 0xff3d26 }),
    );
    lens.position.set(0, 0.02, 0.08);
    g.add(lens);
    for (const dx of [-0.06, 0.06]) {
      const bar = new THREE.Mesh(boxGeometry(0.014, 0.2, 0.014, 1), cage);
      bar.position.set(dx, 0.02, 0.1);
      g.add(bar);
    }
    const light = new THREE.PointLight(0xff3a22, 1.0, 4.0, 2);
    light.position.set(0, 0, 0.14);
    g.add(light);
    const glow = new THREE.Sprite(
      new THREE.SpriteMaterial({
        map: map('glow'),
        color: 0xff5a3a,
        transparent: true,
        opacity: 0.4,
        blending: THREE.AdditiveBlending,
        depthWrite: false,
      }),
    );
    glow.scale.setScalar(0.42);
    glow.position.set(0, 0.02, 0.12);
    g.add(glow);
    g.position.set(x, y, z);
    g.rotation.y = facing;
    add(g);
  };

  // A warning light at each way into a working district: the corridor's mouth, the machine hall's
  // door, and the ruin's broken wall.
  beacon(1.22, 2.38, 3.7, -Math.PI / 2);
  beacon(0.95, 2.52, -4.34, Math.PI);
  beacon(-0.95, 2.35, 12.02, 0);

  const instrument = (x: number, y: number, z: number, facing: number, indicators: number[]) => {
    const g = new THREE.Group();
    const plate = new THREE.Mesh(boxGeometry(0.9, 0.62, 0.1, 1), panel);
    g.add(plate);
    for (let i = 0; i < 6; i++) {
      const col = i % 3;
      const row = Math.floor(i / 3);
      const dot = new THREE.Mesh(
        new THREE.PlaneGeometry(0.08, 0.08),
        new THREE.MeshBasicMaterial({ color: indicators[i] ?? 0x233026 }),
      );
      dot.position.set(-0.24 + col * 0.24, 0.12 - row * 0.24, 0.055);
      g.add(dot);
    }
    const gauge = new THREE.Mesh(
      new THREE.RingGeometry(0.09, 0.13, 16),
      new THREE.MeshBasicMaterial({ color: 0x8fa3a0, transparent: true, opacity: 0.8 }),
    );
    gauge.position.set(0.0, 0.0, 0.055);
    g.add(gauge);
    const light = new THREE.PointLight(0x9fe0c8, 0.5, 3.2, 2);
    light.position.set(0, 0, 0.25);
    g.add(light);
    g.position.set(x, y, z);
    g.rotation.y = facing;
    add(g);
  };
  // Instrument panels: one inside the machine hall's west wall, one in the pump house.
  instrument(-6.97, 1.5, -7.2, Math.PI / 2, [0x8fe08a, 0x8fe08a, 0x1e2a1e, 0xe0a04a, 0x1e2a1e, 0xe0d05a]);
  instrument(-7.33, 1.5, -10.2, -Math.PI / 2, [0x8fe08a, 0xe0a04a, 0x1e2a1e, 0x8fe08a, 0xe0d05a, 0x1e2a1e]);
}

/// Mechanical assemblies the facility is made of, at the places a still stands: a ceiling pipe run
/// in the machine hall, the pump house's risers, and the foundry's gantry.
function props(add: Adder): void {
  const pipe = new THREE.MeshPhongMaterial({ color: 0x646d6e, shininess: 36, specular: 0x2b3234 });
  const rusty = new THREE.MeshPhongMaterial({ color: 0x6a5a4a, shininess: 8, specular: 0x201b16 });
  const add2 = (mn: [number, number, number], mx: [number, number, number], m: THREE.Material) => {
    const w = mx[0] - mn[0];
    const h = mx[1] - mn[1];
    const d = mx[2] - mn[2];
    if (w <= 0 || h <= 0 || d <= 0) return;
    const mesh = new THREE.Mesh(boxGeometry(w, h, d, 1), m);
    mesh.position.set((mn[0] + mx[0]) / 2, (mn[1] + mx[1]) / 2, (mn[2] + mx[2]) / 2);
    add(mesh);
  };

  // Machine hall: a pipe run under the ceiling, with three hangers.
  add2([-6.8, 3.0, -13.5], [6.8, 3.14, -13.34], pipe);
  add2([-6.8, 2.86, -13.72], [6.8, 2.98, -13.62], rusty);
  for (const x of [-5.0, 0.0, 5.0]) add2([x - 0.03, 3.14, -13.5], [x + 0.03, 3.3, -13.34], pipe);

  // Pump house: risers on the west wall and a valve manifold.
  for (const z of [-12.4, -11.6, -10.8]) add2([-25.62, 0.0, z - 0.08], [-25.44, 3.8, z + 0.08], pipe);
  add2([-25.62, 1.2, -12.5], [-25.44, 1.36, -10.7], rusty);
  add2([-25.7, 0.0, -9.4], [-24.4, 0.5, -8.6], rusty);

  // Foundry: the gantry over the pour floor.
  add2([27.4, 5.4, -9.1], [38.6, 5.6, -8.9], pipe);
  add2([31.6, 4.9, -9.05], [32.4, 5.4, -8.95], rusty);
}

/// Everything this file draws that is not a brush: the wall runs, the paint, the fixtures and the
/// props. Called once per world build, so a rebuild (a card leaving a tin) redraws it too.
export function buildDetail(recs: BrushRec[], add: Adder): void {
  wallRuns(recs, add);
  floorPaint(recs, add);
  fixtures(add);
  props(add);
}

// ---- Machines ------------------------------------------------------------------------------

const PART_MATS = new Map<number, THREE.Material>();
function partMaterial(colour: number, shininess = 30): THREE.Material {
  let m = PART_MATS.get(colour);
  if (!m) {
    m = new THREE.MeshPhongMaterial({ color: colour, shininess, specular: 0x2c3439 });
    PART_MATS.set(colour, m);
  }
  return m;
}

export type MachineRig = { group: THREE.Group; spin: (distance: number) => void };

/// One machine's model, built to its role: a porter is a tall carrying frame with a load, a fitter
/// is a low bench with a vice and a pipe frame, a sweeper is a drum on a handle. The silhouette is
/// the identity, so a still names the role with no label (`:1361`, `:1227`).
export function makeMachine(role: number, half: [number, number, number]): MachineRig {
  const group = new THREE.Group();
  const paint = partMaterial(MACHINE_COLOR[role] ?? 0x8a8f94);
  const dark = partMaterial(0x3c4145, 16);
  const metal = partMaterial(0x8d9498, 44);
  const rubber = partMaterial(0x22262a, 6);
  const lamp = new THREE.MeshBasicMaterial({ color: 0xffd79a });

  const box = (
    w: number,
    h: number,
    d: number,
    x: number,
    y: number,
    z: number,
    m: THREE.Material = paint,
  ) => {
    const mesh = new THREE.Mesh(boxGeometry(w, h, d, 0.6), m);
    mesh.position.set(x, y, z);
    group.add(mesh);
    return mesh;
  };
  const spinParts: Array<{ mesh: THREE.Object3D; radius: number }> = [];

  if (role === 0) {
    // Porter: tall, narrow, a load in front and a head lamp that says where it is looking.
    for (const x of [-0.13, 0.13]) {
      const wheel = new THREE.Mesh(new THREE.CylinderGeometry(0.09, 0.09, 0.05, 12), rubber);
      wheel.rotation.z = Math.PI / 2;
      wheel.position.set(x, 0.09, 0);
      group.add(wheel);
      spinParts.push({ mesh: wheel, radius: 0.09 });
    }
    box(0.3, 0.12, 0.3, 0, 0.2, 0, dark);
    box(0.28, 0.58, 0.26, 0, 0.56, 0);
    box(0.3, 0.3, 0.26, 0, 1.04, 0);
    box(0.36, 0.09, 0.28, 0, 1.23, 0, metal);
    box(0.15, 0.16, 0.15, 0, 1.35, 0.01, dark);
    const eye = box(0.06, 0.05, 0.02, 0.05, 1.38, 0.1, lamp);
    eye.rotation.x = 0;
    for (const x of [-0.2, 0.2]) box(0.07, 0.44, 0.07, x, 1.0, 0.04);
    // The load: a crate held against the chest, wider than the body, so the role reads in outline.
    box(0.3, 0.24, 0.22, 0, 1.02, 0.25);
    box(0.32, 0.03, 0.24, 0, 1.14, 0.25, metal);
  } else if (role === 1) {
    // Fitter: a bench, a vice, a pipe frame and stock. Low and wide, working at hand height.
    for (const x of [-0.16, 0.16]) {
      for (const z of [-0.14, 0.14]) box(0.06, 0.7, 0.06, x, 0.35, z, dark);
    }
    box(0.44, 0.1, 0.4, 0, 0.72, 0);
    box(0.4, 0.04, 0.34, 0, 0.32, 0, dark);
    box(0.2, 0.13, 0.14, -0.08, 0.4, 0, metal);
    box(0.1, 0.12, 0.1, 0.16, 0.83, 0.1, metal);
    box(0.06, 0.1, 0.06, 0.24, 0.83, 0.1, dark);
    for (const x of [-0.17, 0.17]) {
      const riser = new THREE.Mesh(new THREE.CylinderGeometry(0.032, 0.032, 0.44, 8), metal);
      riser.position.set(x, 0.95, -0.16);
      group.add(riser);
    }
    const cross = new THREE.Mesh(new THREE.CylinderGeometry(0.03, 0.03, 0.34, 8), metal);
    cross.rotation.z = Math.PI / 2;
    cross.position.set(0, 1.14, -0.16);
    group.add(cross);
    box(0.14, 0.12, 0.12, 0, 1.02, -0.16, dark);
    const lens = box(0.05, 0.04, 0.02, 0, 1.04, -0.09, lamp);
    lens.rotation.x = 0;
    for (let i = 0; i < 3; i++) {
      const pipe = new THREE.Mesh(new THREE.CylinderGeometry(0.035, 0.035, 0.3, 8), metal);
      pipe.rotation.z = Math.PI / 2;
      pipe.position.set(0.02, 0.36, -0.1 + i * 0.07);
      group.add(pipe);
    }
  } else {
    // Sweeper: a drum on a chassis, a bag, a handle. Small, and lower than a person's waist.
    box(0.3, 0.14, 0.3, 0, 0.18, 0, dark);
    const drum = new THREE.Group();
    drum.position.set(0, 0.17, 0.15);
    group.add(drum);
    const barrel = new THREE.Mesh(new THREE.CylinderGeometry(0.135, 0.135, 0.34, 14), rubber);
    barrel.rotation.z = Math.PI / 2;
    drum.add(barrel);
    spinParts.push({ mesh: drum, radius: 0.145 });
    for (let i = 0; i < 6; i++) {
      const a = (i * Math.PI) / 3;
      const bristle = new THREE.Mesh(boxGeometry(0.36, 0.03, 0.03, 0.5), partMaterial(0xb9ac8e, 4));
      bristle.position.set(0, Math.cos(a) * 0.14, Math.sin(a) * 0.14);
      bristle.rotation.x = a;
      drum.add(bristle);
    }
    box(0.2, 0.3, 0.16, 0, 0.42, -0.1);
    for (const x of [-0.1, 0.1]) {
      const bar = new THREE.Mesh(boxGeometry(0.03, 0.62, 0.03, 0.6), metal);
      bar.position.set(x, 0.62, -0.24);
      bar.rotation.x = -0.3;
      group.add(bar);
    }
    box(0.26, 0.04, 0.05, 0, 0.9, -0.33, metal);
  }

  // The footprint is the core's: a machine is as wide and as deep as the body it collides with,
  // so the model may not be built to a size of its own.
  group.scale.set(1, 1, 1);
  void half;
  return {
    group,
    spin: (distance: number) => {
      for (const p of spinParts) p.mesh.rotation.x += distance / p.radius;
    },
  };
}

// ---- The entity ----------------------------------------------------------------------------

export type EntityRig = {
  root: THREE.Group;
  torso: THREE.Group;
  head: THREE.Object3D;
  arms: THREE.Object3D[];
  legs: THREE.Object3D[];
  shadow: THREE.Mesh;
};

/// The thing that comes looking: a long body, too many ribs, arms past its knees and a head that
/// is mostly jaw. Thin and dark, so a corridor shows it as an outline and a limb (`:355`).
export function makeEntity(): EntityRig {
  const root = new THREE.Group();
  const skin = new THREE.MeshPhongMaterial({ color: 0x1e1613, shininess: 34, specular: 0x33231d });
  const bone = new THREE.MeshPhongMaterial({ color: 0x2b211c, shininess: 18, specular: 0x241a15 });
  const part = (
    w: number,
    h: number,
    d: number,
    x: number,
    y: number,
    z: number,
    m: THREE.Material,
    parent: THREE.Object3D,
  ) => {
    const mesh = new THREE.Mesh(boxGeometry(w, h, d, 0.5), m);
    mesh.position.set(x, y, z);
    parent.add(mesh);
    return mesh;
  };
  // Limbs are round. A body built of boxes reads as furniture; a body built of tapers reads as a
  // body, and that difference is what `:355` is about.
  const tube = (
    top: number,
    bottom: number,
    h: number,
    x: number,
    y: number,
    z: number,
    m: THREE.Material,
    parent: THREE.Object3D,
    sides = 7,
  ) => {
    const mesh = new THREE.Mesh(new THREE.CylinderGeometry(top, bottom, h, sides), m);
    mesh.position.set(x, y, z);
    parent.add(mesh);
    return mesh;
  };

  // Legs: hips at 0.92, thigh and shin, the knee a joint the pose can bend.
  const legs: THREE.Object3D[] = [];
  for (const x of [-0.12, 0.12]) {
    const hip = new THREE.Group();
    hip.position.set(x, 0.92, 0);
    root.add(hip);
    tube(0.085, 0.065, 0.44, 0, -0.22, 0, skin, hip);
    const knee = new THREE.Group();
    knee.position.set(0, -0.44, 0);
    hip.add(knee);
    tube(0.062, 0.05, 0.42, 0, -0.21, 0, skin, knee);
    // The foot is long and flat: the contact is the read.
    part(0.09, 0.05, 0.24, 0, -0.44, 0.06, bone, knee);
    legs.push(hip);
  }

  const torso = new THREE.Group();
  torso.position.y = 0.92;
  root.add(torso);
  // Pelvis, then a tapered chest: six sides, so the light breaks on a body and not on a crate.
  part(0.38, 0.2, 0.24, 0, 0.02, 0, skin, torso);
  tube(0.26, 0.17, 0.5, 0, 0.33, 0, skin, torso, 6);
  // Ribs: three bands the chest carries, not shelves on it.
  for (let i = 0; i < 3; i++) {
    const rib = tube(0.255 - i * 0.012, 0.255 - i * 0.012, 0.028, 0, 0.2 + i * 0.13, 0, bone, torso, 6);
    rib.rotation.y = Math.PI / 6;
  }
  // The spine runs down the back, so a side view is not a flat panel.
  part(0.07, 0.52, 0.07, 0, 0.3, -0.13, bone, torso);
  part(0.5, 0.09, 0.22, 0, 0.62, 0, skin, torso);

  const head = new THREE.Group();
  head.position.set(0, 0.68, 0.02);
  torso.add(head);
  tube(0.055, 0.05, 0.14, 0, 0.0, 0, skin, head); // the neck
  // A head that is mostly jaw: too long, too low, and tipped towards what it is looking at.
  part(0.15, 0.13, 0.24, 0, 0.1, 0.07, skin, head);
  tube(0.06, 0.045, 0.14, 0, 0.06, 0.18, bone, head, 5);
  part(0.17, 0.03, 0.07, 0, 0.16, 0.05, bone, head);

  const arms: THREE.Object3D[] = [];
  for (const x of [-0.3, 0.3]) {
    const shoulder = new THREE.Group();
    shoulder.position.set(x, 1.48, 0);
    root.add(shoulder);
    tube(0.05, 0.042, 0.42, 0, -0.21, 0, skin, shoulder);
    const elbow = new THREE.Group();
    elbow.position.set(0, -0.42, 0);
    shoulder.add(elbow);
    tube(0.042, 0.032, 0.46, 0, -0.23, 0, skin, elbow);
    // Fingers, barely: three long boxes off the wrist, so the hand is a hand.
    for (const f of [-0.03, 0, 0.03]) part(0.018, 0.14, 0.018, f, -0.5, 0.01, bone, elbow);
    arms.push(shoulder);
  }

  const shadow = new THREE.Mesh(
    new THREE.CircleGeometry(0.6, 20),
    new THREE.MeshBasicMaterial({ color: 0x000000, transparent: true, opacity: 0.42, depthWrite: false }),
  );
  shadow.rotation.x = -Math.PI / 2;
  shadow.position.y = 0.012;
  root.add(shadow);

  return { root, torso, head, arms, legs, shadow };
}

/// The pose. A walking body swings; a compressed body folds; a standing one is still and wrong.
export function poseEntity(rig: EntityRig, height: number, walk: number, speed: number): void {
  const squash = Math.max(0.34, Math.min(1.02, height / 1.9));
  rig.root.scale.set(1, squash, 1);
  const fold = (1 - squash) * 1.1;
  rig.torso.rotation.x = fold;
  const swing = Math.min(1, speed / 1.6) * 0.62;
  const s = Math.sin(walk);
  rig.legs[0].rotation.x = s * swing;
  rig.legs[1].rotation.x = -s * swing;
  rig.arms[0].rotation.x = -s * swing * 0.8 - 0.12;
  rig.arms[1].rotation.x = s * swing * 0.8 - 0.12;
  rig.head.rotation.z = Math.sin(walk * 0.35) * 0.1;
  rig.head.rotation.x = 0.2 + Math.sin(walk * 0.21) * 0.06;
  rig.shadow.scale.setScalar(1 - (1 - squash) * 0.35);
}

// ---- Lamps and dust ------------------------------------------------------------------------

export type LampRig = { group: THREE.Group; setOn: (on: boolean) => void };

/// A lamp's fixture: a housing, a guard, a halo, and the shaft of lit air under it. The halo and
/// the shaft go out with the bulb, because they are the bulb's, not the room's.
export function makeLampFixture(tone: LampTone, centre: THREE.Vector3): LampRig {
  const group = new THREE.Group();
  group.position.copy(centre);
  const metal = new THREE.MeshPhongMaterial({ color: 0x454b4d, shininess: 30, specular: 0x262c2e });
  const housing = new THREE.Mesh(boxGeometry(0.46, 0.1, 0.46, 0.5), metal);
  housing.position.y = 0.16;
  group.add(housing);
  const shade = new THREE.Mesh(new THREE.CylinderGeometry(0.09, 0.3, 0.14, 12, 1, true), metal);
  shade.position.y = 0.09;
  group.add(shade);
  for (const dx of [-0.16, 0.16]) {
    const bar = new THREE.Mesh(boxGeometry(0.012, 0.012, 0.34, 0.5), metal);
    bar.position.set(dx, 0.0, 0);
    group.add(bar);
  }

  const glow = new THREE.Sprite(
    new THREE.SpriteMaterial({
      map: map('glow'),
      color: tone.bulb,
      transparent: true,
      opacity: 0.4,
      blending: THREE.AdditiveBlending,
      depthWrite: false,
    }),
  );
  glow.scale.setScalar(0.85);
  group.add(glow);

  const shaftHeight = Math.min(3.4, tone.range * 0.34);
  const shaft = new THREE.Mesh(
    new THREE.CylinderGeometry(0.26, 1.35, shaftHeight, 14, 1, true),
    new THREE.MeshBasicMaterial({
      color: tone.light,
      transparent: true,
      opacity: 0.04,
      blending: THREE.AdditiveBlending,
      depthWrite: false,
      side: THREE.DoubleSide,
      fog: true,
    }),
  );
  shaft.position.y = -shaftHeight / 2 - 0.02;
  group.add(shaft);

  return {
    group,
    setOn: (on: boolean) => {
      glow.visible = on;
      shaft.visible = on;
    },
  };
}

export type Dust = { points: THREE.Points; update: (dt: number, at: THREE.Vector3) => void };

/// Dust in the air, wrapped in a box around the viewer so it is always near: the fine float that
/// makes a lamp a volume instead of a dot (`:1231`).
export function makeDust(count = 700): Dust {
  const positions = new Float32Array(count * 3);
  const drift = new Float32Array(count * 3);
  const r = seeded(2026);
  for (let i = 0; i < count; i++) {
    positions[i * 3] = (r() - 0.5) * 18;
    positions[i * 3 + 1] = r() * 4.2;
    positions[i * 3 + 2] = (r() - 0.5) * 18;
    drift[i * 3] = (r() - 0.5) * 0.06;
    drift[i * 3 + 1] = (r() - 0.5) * 0.03;
    drift[i * 3 + 2] = (r() - 0.5) * 0.06;
  }
  const geo = new THREE.BufferGeometry();
  geo.setAttribute('position', new THREE.BufferAttribute(positions, 3));
  const points = new THREE.Points(
    geo,
    new THREE.PointsMaterial({
      size: 0.032,
      map: map('dust'),
      color: 0xd6dcd8,
      transparent: true,
      opacity: 0.3,
      depthWrite: false,
      blending: THREE.AdditiveBlending,
      sizeAttenuation: true,
    }),
  );
  points.frustumCulled = false;
  return {
    points,
    update: (dt: number, at: THREE.Vector3) => {
      const p = geo.getAttribute('position') as THREE.BufferAttribute;
      for (let i = 0; i < count; i++) {
        for (let a = 0; a < 3; a++) {
          const i3 = i * 3 + a;
          positions[i3] += drift[i3] * dt;
        }
        if (positions[i * 3] > 9) positions[i * 3] = -9;
        if (positions[i * 3] < -9) positions[i * 3] = 9;
        if (positions[i * 3 + 1] > 4.2) positions[i * 3 + 1] = 0;
        if (positions[i * 3 + 1] < 0) positions[i * 3 + 1] = 4.2;
        if (positions[i * 3 + 2] > 9) positions[i * 3 + 2] = -9;
        if (positions[i * 3 + 2] < -9) positions[i * 3 + 2] = 9;
      }
      p.needsUpdate = true;
      points.position.set(at.x, 0, at.z);
    },
  };
}
