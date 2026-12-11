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
import { surface as vmatSurface } from './vmat';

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

/// Which surface each of the core's material numbers draws with. The value is a `.vmat` name under
/// `materials/`: a surface's colour, tint, roughness, metalness and flags live there, and nothing
/// in this file holds them (`:310`-`:312` the material language).
export const SURFACE: Record<number, string> = {
  [MAT_CONCRETE]: 'industrial-concrete',
  [MAT_STEEL]: 'painted-steel',
  [MAT_GRATE]: 'riveted-metal',
  [MAT_DOOR]: 'painted-steel',
  [MAT_LAMP]: 'cast-iron',
  [MAT_PUMP]: 'cast-iron',
  [MAT_FOUNDRY]: 'riveted-metal',
  // The ruined wing's own render (`:1347` a ruin that still walks): soot over the same concrete
  // maps, so the ruin is a surface of its own and not the intake hall's wall painted red.
  [MAT_RUINED]: 'ruin-render',
  [MAT_SIGN]: 'institutional-furnishing',
  [MAT_MAP]: 'institutional-furnishing',
  [MAT_LAMP_SODIUM]: 'cast-iron',
  [MAT_LAMP_COOL]: 'cast-iron',
  [MAT_LAMP_RED]: 'cast-iron',
  [MAT_DOOR_PUMP]: 'painted-steel',
  [MAT_DOOR_FOUNDRY]: 'painted-steel',
  [MAT_PERSONAL_WOOD]: 'institutional-furnishing',
  [MAT_PERSONAL_CLOTH]: 'cable-sheathing',
  [MAT_PERSONAL_TIN]: 'painted-steel',
  [MAT_LAMP_PERSONAL]: 'cast-iron',
  [MAT_TRACE_BOARD]: 'institutional-furnishing',
  [MAT_TRACE_PEG]: 'institutional-furnishing',
  [MAT_TRACE_CARD]: 'institutional-furnishing',
  [MAT_TRACE_LOCKER]: 'painted-steel',
};

/// Every `.vmat` the level draws with, so the reader loads them before the world is built. The
/// last four are not a brush material's own name: the floor slab, the entity, the pipe a prop run
/// wears and the paint a machine part wears.
export const SURFACES: string[] = [
  ...new Set(Object.values(SURFACE)),
  'floor',
  'entity',
  'pipe',
  'mechanical-assembly',
  // The ruin's broken slab and the pit's wet iron, which are drawn over brushes the core gives a
  // shared material: a surface is still its own `.vmat` (`:310`-`:312`).
  'ruin-floor',
  'pit-iron',
  'pit-wet',
];

/// What a district's light gives: the panel colour, the light colour, its power and its reach.
export type LampTone = { bulb: number; light: number; power: number; range: number };
export const LAMP_TONE: Record<number, LampTone> = {
  [MAT_LAMP]: { bulb: 0xffe7b8, light: 0xffdca8, power: 12, range: 20 },
  [MAT_LAMP_SODIUM]: { bulb: 0xffc76b, light: 0xffb45a, power: 9, range: 16 },
  [MAT_LAMP_COOL]: { bulb: 0xe4eaee, light: 0xd6e0e6, power: 14, range: 24 },
  [MAT_LAMP_RED]: { bulb: 0xff8a76, light: 0xff6a52, power: 7, range: 12 },
  [MAT_LAMP_PERSONAL]: { bulb: 0xffd9a0, light: 0xffc27a, power: 6, range: 9 },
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

  // The dirt a floor collects where it meets a wall: dark at the foot, gone by knee height.
  grime: () =>
    paint(64, 233, (c, s, r) => {
      c.clearRect(0, 0, s, s);
      const g = c.createLinearGradient(0, s, 0, 0);
      g.addColorStop(0, 'rgba(14,16,17,0.85)');
      g.addColorStop(0.45, 'rgba(16,18,19,0.45)');
      g.addColorStop(1, 'rgba(18,20,21,0)');
      c.fillStyle = g;
      c.fillRect(0, 0, s, s);
      // Splashes and wear: a band with an even edge is a stripe, not dirt.
      for (let i = 0; i < 26; i++) {
        c.fillStyle = `rgba(10,12,13,${0.12 + r() * 0.22})`;
        c.fillRect(r() * s, s * 0.45 + r() * s * 0.55, 2 + r() * 10, 1 + r() * 5);
      }
    }),

  // A drain: a dark plate with bars across it, so a floor has somewhere for water to go.
  drain: () =>
    paint(64, 239, (c, s) => {
      c.clearRect(0, 0, s, s);
      c.fillStyle = 'rgba(10,12,13,0.9)';
      c.fillRect(s * 0.08, s * 0.08, s * 0.84, s * 0.84);
      c.fillStyle = 'rgba(120,130,132,0.75)';
      for (let i = 0; i < 7; i++) c.fillRect(s * 0.12, s * (0.14 + i * 0.11), s * 0.76, s * 0.035);
      c.strokeStyle = 'rgba(150,160,162,0.6)';
      c.lineWidth = 2;
      c.strokeRect(s * 0.08, s * 0.08, s * 0.84, s * 0.84);
    }),

  // A district's mark, stencilled on a wall: the same square, triangle and circle its door carries,
  // so the facility names a place by shape and not by a word (`:1584`).
  stencil: () =>
    paint(128, 241, (c, s) => {
      c.clearRect(0, 0, s, s);
      c.strokeStyle = 'rgba(232,227,212,0.85)';
      c.lineWidth = 7;
      c.beginPath();
      c.moveTo(s * 0.2, s * 0.72);
      c.lineTo(s * 0.5, s * 0.24);
      c.lineTo(s * 0.8, s * 0.72);
      c.closePath();
      c.stroke();
      c.fillStyle = 'rgba(232,227,212,0.8)';
      c.fillRect(s * 0.22, s * 0.82, s * 0.56, s * 0.07);
      // Worn through, because a stencil in a working room is not new paint.
      for (let i = 0; i < 30; i++) c.clearRect((i * 41) % s, (i * 67) % s, 4, 4);
    }),

  // Marks drawn by hand: a ring of short strokes, a few crosses beside it. Non-verbal on purpose.
  chalk: () =>
    paint(128, 251, (c, s, r) => {
      c.clearRect(0, 0, s, s);
      c.strokeStyle = 'rgba(226,222,206,0.8)';
      c.lineWidth = 3;
      for (let i = 0; i < 44; i++) {
        const a = (i / 44) * Math.PI * 2;
        const rr = s * (0.34 + r() * 0.04);
        const x = s * 0.5 + Math.cos(a) * rr;
        const y = s * 0.5 + Math.sin(a) * rr;
        c.beginPath();
        c.moveTo(x, y);
        c.lineTo(x + Math.cos(a + 0.3) * 6, y + Math.sin(a + 0.3) * 6);
        c.stroke();
      }
      for (let i = 0; i < 5; i++) {
        const x = s * (0.5 + Math.cos((i / 5) * Math.PI * 2 + 0.5) * 0.18);
        const y = s * (0.5 + Math.sin((i / 5) * Math.PI * 2 + 0.5) * 0.18);
        c.beginPath();
        c.moveTo(x - 4, y - 4);
        c.lineTo(x + 4, y + 4);
        c.moveTo(x + 4, y - 4);
        c.lineTo(x - 4, y + 4);
        c.stroke();
      }
    }),

  // A dust mote.
  // **The shadow of a body, from the body's shape.** A round glow on a wall reads as a smudge on
  // the paint; this is a head, shoulders, a narrow waist and two legs, drawn dark with a soft edge,
  // so what a room shows is the shadow of someone standing between the light and the wall.
  // **A fire's mark.** Soot thrown up a wall, darkest at the centre and feathered at the edge, with
  // streaks where the heat ran: a wall that burned, not a wall with a dark shape on it.
  scorch: () =>
    paint(160, 269, (c, s, r) => {
      c.clearRect(0, 0, s, s);
      const g = c.createRadialGradient(s * 0.5, s * 0.62, s * 0.04, s * 0.5, s * 0.58, s * 0.5);
      g.addColorStop(0, 'rgba(8,9,10,0.92)');
      g.addColorStop(0.45, 'rgba(12,13,14,0.6)');
      g.addColorStop(1, 'rgba(16,17,18,0)');
      c.fillStyle = g;
      c.fillRect(0, 0, s, s);
      // The streaks: soot is carried upward and left where the draw was.
      for (let i = 0; i < 26; i++) {
        const x = s * (0.2 + r() * 0.6);
        const h = s * (0.1 + r() * 0.42);
        c.fillStyle = `rgba(9,10,11,${0.05 + r() * 0.14})`;
        c.fillRect(x, s * 0.5 - h, 1 + r() * 3, h);
      }
    }),

  // **Water that dried and came back.** A tide line with a dark wet band below it and a pale salt
  // rim above, because a cellar wall records where the water stood.
  wet: () =>
    paint(128, 271, (c, s, r) => {
      c.clearRect(0, 0, s, s);
      const g = c.createLinearGradient(0, s, 0, 0);
      g.addColorStop(0, 'rgba(9,12,13,0.8)');
      g.addColorStop(0.55, 'rgba(12,15,16,0.42)');
      g.addColorStop(0.72, 'rgba(196,200,196,0.16)');
      g.addColorStop(1, 'rgba(18,20,21,0)');
      c.fillStyle = g;
      c.fillRect(0, 0, s, s);
      for (let i = 0; i < 30; i++) {
        c.fillStyle = `rgba(8,11,12,${0.08 + r() * 0.2})`;
        c.fillRect(r() * s, s * (0.5 + r() * 0.5), 2 + r() * 12, 1 + r() * 4);
      }
    }),

  // **A circle with a bar through it.** A place is closed. A shape and no word (`:1584`).
  bars: () =>
    paint(128, 273, (c, s) => {
      c.clearRect(0, 0, s, s);
      c.strokeStyle = 'rgba(238,120,96,0.85)';
      c.lineWidth = 9;
      c.beginPath();
      c.arc(s * 0.5, s * 0.5, s * 0.36, 0, Math.PI * 2);
      c.stroke();
      c.lineWidth = 11;
      c.beginPath();
      c.moveTo(s * 0.26, s * 0.74);
      c.lineTo(s * 0.74, s * 0.26);
      c.stroke();
      // Paint on a working wall is worn through.
      for (let i = 0; i < 24; i++) c.clearRect((i * 43) % s, (i * 71) % s, 4, 4);
    }),

  // **A pointer with no number on it.** A chevron and a tail: the way through, in paint.
  arrow: () =>
    paint(96, 277, (c, s) => {
      c.clearRect(0, 0, s, s);
      c.fillStyle = 'rgba(232,227,212,0.8)';
      c.beginPath();
      c.moveTo(s * 0.12, s * 0.42);
      c.lineTo(s * 0.58, s * 0.42);
      c.lineTo(s * 0.58, s * 0.24);
      c.lineTo(s * 0.9, s * 0.5);
      c.lineTo(s * 0.58, s * 0.76);
      c.lineTo(s * 0.58, s * 0.58);
      c.lineTo(s * 0.12, s * 0.58);
      c.closePath();
      c.fill();
      for (let i = 0; i < 26; i++) c.clearRect((i * 37) % s, (i * 61) % s, 3, 3);
    }),

  // **A hand, pressed on the wall and stencilled.** Not a symbol and not a word: the mark a person
  // leaves when they put a hand on wet paint and walk on.
  hand: () =>
    paint(128, 281, (c, s) => {
      c.clearRect(0, 0, s, s);
      c.fillStyle = 'rgba(22,24,24,0.85)';
      // Palm.
      c.beginPath();
      c.ellipse(s * 0.5, s * 0.66, s * 0.17, s * 0.15, 0, 0, Math.PI * 2);
      c.fill();
      // Four fingers and a thumb, splayed.
      for (let i = 0; i < 4; i++) {
        const x = s * (0.37 + i * 0.09);
        c.save();
        c.translate(x, s * 0.55);
        c.rotate((i - 1.5) * 0.12);
        c.fillRect(-s * 0.022, -s * 0.28, s * 0.044, s * 0.28);
        c.restore();
      }
      c.save();
      c.translate(s * 0.3, s * 0.68);
      c.rotate(-0.8);
      c.fillRect(-s * 0.02, -s * 0.16, s * 0.04, s * 0.16);
      c.restore();
      for (let i = 0; i < 18; i++) c.clearRect((i * 29) % s, (i * 47) % s, 2, 2);
    }),

  silhouette: () =>
    paint(256, 3, (c, s) => {
      c.clearRect(0, 0, s, s);
      // The figure fills the tall middle of a square map: 40 px of transparent air above the head
      // and below the feet, 128 px across the shoulders.
      c.fillStyle = '#000000';
      c.shadowColor = 'rgba(0,0,0,0.9)';
      c.shadowBlur = 9;
      const cx = s * 0.5;
      const sy = (v: number) => (40 + v * 176) / 256 * s;
      // Head, then the neck that carries it.
      c.beginPath();
      c.ellipse(cx, sy(0.06), s * 0.062, s * 0.075, 0, 0, Math.PI * 2);
      c.fill();
      c.fillRect(cx - s * 0.028, sy(0.16), s * 0.056, s * 0.05);
      // Shoulders, waist and hips: wide at the top, narrow below the ribs.
      c.beginPath();
      c.moveTo(cx - s * 0.125, sy(0.2));
      c.lineTo(cx + s * 0.125, sy(0.2));
      c.lineTo(cx + s * 0.094, sy(0.46));
      c.lineTo(cx + s * 0.070, sy(0.72));
      c.lineTo(cx - s * 0.070, sy(0.72));
      c.lineTo(cx - s * 0.094, sy(0.46));
      c.closePath();
      c.fill();
      // Arms, past the knees as the body's are (`:355` a limb that is too long).
      for (const side of [-1, 1]) {
        c.beginPath();
        c.moveTo(cx + side * s * 0.125, sy(0.22));
        c.lineTo(cx + side * s * 0.172, sy(0.74));
        c.lineTo(cx + side * s * 0.146, sy(0.76));
        c.lineTo(cx + side * s * 0.100, sy(0.28));
        c.closePath();
        c.fill();
      }
      // Two legs, and the gap between them so the wall shows through.
      for (const side of [-1, 1]) {
        c.beginPath();
        c.moveTo(cx + side * s * 0.014, sy(0.71));
        c.lineTo(cx + side * s * 0.070, sy(0.71));
        c.lineTo(cx + side * s * 0.062, sy(0.99));
        c.lineTo(cx + side * s * 0.014, sy(0.99));
        c.closePath();
        c.fill();
      }
    }),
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

/// One material per brush family. The material is the `.vmat`'s (`src/vmat.ts`), so this is a name
/// lookup and not a catalog of colours.
export function surface(mat: number): THREE.Material {
  return vmatSurface(SURFACE[mat] ?? 'industrial-concrete');
}

/// The ladder is the one drawn thing that is seen through: it collides as a grate, and the bars
/// are the map's own bars.
export function ladderSurface(): THREE.Material {
  // The lattice is the core's grate. Its colour and roughness are still the `.vmat`'s; only the
  // see-through, which the ladder needs and the surface does not carry, is set here.
  const m = vmatSurface('riveted-metal').clone();
  m.transparent = true;
  m.opacity = 0.85;
  m.side = THREE.DoubleSide;
  m.depthWrite = false;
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
  const steel = vmatSurface('riveted-metal');
  const cable = vmatSurface('cable-sheathing');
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
export function hazardBand(width: number): THREE.Mesh {
  // A painted band is seen from both sides of the wall, so the plane is double-sided and unlit: a
  // marking is paint, not a lit surface of its own.
  const material = new THREE.MeshBasicMaterial({
    map: map('chevron'),
    transparent: true,
    opacity: 0.9,
    depthWrite: false,
    side: THREE.DoubleSide,
  });
  return new THREE.Mesh(new THREE.PlaneGeometry(width, 0.28), material);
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
    new THREE.PlaneGeometry(0.34, 0.34),
    new THREE.MeshBasicMaterial({
      map: tex,
      transparent: true,
      opacity: 0.85,
      depthWrite: false,
      side: THREE.DoubleSide,
    }),
  );
  return mark;
}

/// The facility's ordinary lights that are not a lamp brush: the warning beacon beside a door, the
/// instrument panel with its electrical indicators, and the emergency light in the ruin. They are
/// fixtures, so they add no colliding geometry and no new control (`:285`).
function fixtures(add: Adder): void {
  const housing = vmatSurface('cast-iron');
  const cage = vmatSurface('riveted-metal');
  const panel = vmatSurface('painted-steel');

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

  // **A caged emergency box**, the kind a ruin keeps because the power is not coming back: a red
  // case on the wall, its lens behind bars, and the light it gives is its own. `:332` a district's
  // light is the district's kind, so the ruin's red is a box and not a lamp shade.
  const emergencyBox = (x: number, y: number, z: number, facing: number) => {
    const g = new THREE.Group();
    const case_ = new THREE.Mesh(boxGeometry(0.36, 0.46, 0.16, 0.5), housing);
    g.add(case_);
    const lens = new THREE.Mesh(
      new THREE.PlaneGeometry(0.22, 0.28),
      new THREE.MeshBasicMaterial({ color: 0xff3a22 }),
    );
    lens.position.set(0, 0.01, 0.085);
    g.add(lens);
    for (const dx of [-0.075, 0, 0.075]) {
      const bar = new THREE.Mesh(boxGeometry(0.014, 0.34, 0.014, 0.5), cage);
      bar.position.set(dx, 0.01, 0.1);
      g.add(bar);
    }
    for (const dy of [-0.14, 0.14]) {
      const bar = new THREE.Mesh(boxGeometry(0.24, 0.014, 0.014, 0.5), cage);
      bar.position.set(0, dy, 0.1);
      g.add(bar);
    }
    const light = new THREE.PointLight(0xff3a22, 0.8, 3.2, 2);
    light.position.set(0, 0, 0.22);
    g.add(light);
    const glow = new THREE.Sprite(
      new THREE.SpriteMaterial({
        map: map('glow'),
        color: 0xff5a3a,
        transparent: true,
        opacity: 0.3,
        blending: THREE.AdditiveBlending,
        depthWrite: false,
      }),
    );
    glow.scale.setScalar(0.5);
    glow.position.set(0, 0.01, 0.18);
    g.add(glow);
    g.position.set(x, y, z);
    g.rotation.y = facing;
    add(g);
  };
  // Two of them, one each side of the ruin's broken way in, so the room is the red room.
  emergencyBox(-5.66, 2.15, 15.2, Math.PI / 2);
  emergencyBox(-4.62, 2.15, 22.66, Math.PI);

  // **A sodium bulkhead with its guard**, under the pit's sodium lamp: a body, a wire hoop and a
  // gutter lip. The lamp brush gives the light; this is the fitting the light comes out of.
  const sodiumGuard = (x: number, y: number, z: number, facing: number) => {
    const g = new THREE.Group();
    const body = new THREE.Mesh(boxGeometry(0.54, 0.26, 0.24, 0.5), housing);
    g.add(body);
    const face = new THREE.Mesh(
      new THREE.PlaneGeometry(0.44, 0.16),
      new THREE.MeshBasicMaterial({ color: 0xffc76b }),
    );
    face.position.set(0, -0.02, 0.125);
    face.rotation.x = -0.35;
    g.add(face);
    const hoop = new THREE.Mesh(new THREE.TorusGeometry(0.2, 0.012, 4, 16), cage);
    hoop.rotation.x = Math.PI / 2;
    hoop.position.set(0, -0.16, 0.02);
    g.add(hoop);
    for (const dx of [-0.24, 0.24]) {
      const bracket = new THREE.Mesh(boxGeometry(0.04, 0.08, 0.3, 0.5), cage);
      bracket.position.set(dx, 0.06, -0.12);
      g.add(bracket);
    }
    const gutter = new THREE.Mesh(boxGeometry(0.56, 0.03, 0.1, 0.5), cage);
    gutter.position.set(0, -0.14, 0.16);
    gutter.rotation.x = 0.3;
    g.add(gutter);
    g.position.set(x, y, z);
    g.rotation.y = facing;
    add(g);
  };
  sodiumGuard(-20.96, -0.62, -9.0, 0);
}

/// Mechanical assemblies the facility is made of, at the places a still stands: a ceiling pipe run
/// in the machine hall, the pump house's risers, and the foundry's gantry.
function props(add: Adder): void {
  const pipe = vmatSurface('pipe');
  const rusty = vmatSurface('cast-iron');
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

/// The facility's own machines, which do not walk: a pump, a press, a hoist and a control cabinet.
/// Each is built to what it does, so its silhouette names it — a barrel and a volute, a frame and a
/// ram, a mast and a hook, a door and a column of indicators (`:1221`-`:1232`).
function plantProps(add: Adder): void {
  const plate = vmatSurface('riveted-metal');
  const iron = vmatSurface('cast-iron');
  const pipeMat = vmatSurface('pipe');
  const paint = vmatSurface('mechanical-assembly');
  const skin = vmatSurface('painted-steel');

  const box = (
    g: THREE.Group,
    w: number,
    h: number,
    d: number,
    x: number,
    y: number,
    z: number,
    m: THREE.Material,
  ) => {
    const mesh = new THREE.Mesh(boxGeometry(w, h, d, 0.75), m);
    mesh.position.set(x, y, z);
    g.add(mesh);
    return mesh;
  };
  const tube = (
    g: THREE.Group,
    rt: number,
    rb: number,
    h: number,
    x: number,
    y: number,
    z: number,
    m: THREE.Material,
    axis: 'x' | 'y' | 'z' = 'y',
  ) => {
    const mesh = new THREE.Mesh(new THREE.CylinderGeometry(rt, rb, h, 14), m);
    mesh.position.set(x, y, z);
    if (axis === 'x') mesh.rotation.z = Math.PI / 2;
    if (axis === 'z') mesh.rotation.x = Math.PI / 2;
    g.add(mesh);
    return mesh;
  };
  // The pump house's floor is a pit 3.45 m down, so a machine there is placed on that floor and not
  // on the rim above it. Measured from the brush list: the pit's slab is at y -3.6.
  const place = (g: THREE.Group, x: number, z: number, facing: number, y = 0) => {
    g.position.set(x, y, z);
    g.rotation.y = facing;
    add(g);
  };

  // A pump: a plinth, a horizontal barrel, a volute at the drive end and two pipe stubs. Low, wide
  // and horizontal, so it reads against the tall risers it stands among.
  const pump = new THREE.Group();
  pump.scale.setScalar(1.4);
  box(pump, 1.5, 0.16, 0.9, 0, 0.08, 0, iron);
  tube(pump, 0.34, 0.34, 1.0, -0.1, 0.56, 0, plate, 'x');
  tube(pump, 0.44, 0.44, 0.22, 0.48, 0.56, 0, skin, 'x');
  box(pump, 0.34, 0.3, 0.3, -0.66, 0.56, 0, paint);
  tube(pump, 0.11, 0.11, 0.52, -0.1, 1.0, 0, pipeMat);
  tube(pump, 0.13, 0.13, 0.46, 0.52, 0.36, 0, pipeMat, 'x');
  for (const x of [-0.5, 0.5]) box(pump, 0.1, 0.14, 0.1, x, 0.23, 0.3, iron);
  // South of the pit's structural column at (-20.6, -9.2), so a still of the pump is not a still of
  // the column in front of it.
  // Broadside to the pit's walkway, so a still shows the barrel and the volute and not the end cap.
  place(pump, -22.4, -11.4, Math.PI / 2, -3.45);

  // A press: two uprights, a crown, a ram between them and a bolster. Tall and open in the middle,
  // the one shape in the foundry a body could stand inside.
  const press = new THREE.Group();
  box(press, 1.9, 0.3, 1.2, 0, 0.15, 0, plate);
  for (const x of [-0.75, 0.75]) box(press, 0.36, 2.3, 0.9, x, 1.3, 0, iron);
  box(press, 1.9, 0.4, 1.0, 0, 2.55, 0, plate);
  // The ram and its slide: a press has a gap a body could stand in, and the ram is what fills it.
  box(press, 0.5, 0.85, 0.5, 0, 2.0, 0, paint);
  tube(press, 0.14, 0.14, 0.6, 0, 2.4, 0, pipeMat);
  box(press, 0.8, 0.12, 0.7, 0, 1.55, 0, iron);
  box(press, 1.1, 0.16, 0.9, 0, 1.75, 0, plate);
  // A flywheel on the side, so the silhouette is a press and not a gateway.
  const wheel = new THREE.Mesh(new THREE.CylinderGeometry(0.62, 0.62, 0.14, 18), paint);
  wheel.rotation.z = Math.PI / 2;
  wheel.position.set(0.78, 1.9, -0.75);
  press.add(wheel);
  box(press, 0.5, 0.9, 0.5, -1.2, 0.55, 0.45, paint);
  place(press, 29.6, -11.2, -Math.PI / 2);

  // A hoist: a mast, a jib arm, a chain of links, a hook and a winding drum. Thin and tall, with
  // the load hanging where a body would not stand.
  const hoist = new THREE.Group();
  box(hoist, 0.7, 0.22, 0.7, 0, 0.11, 0, iron);
  tube(hoist, 0.1, 0.13, 4.2, 0, 2.2, 0, plate);
  box(hoist, 2.2, 0.16, 0.2, -1.0, 4.2, 0, plate);
  box(hoist, 0.4, 0.3, 0.3, 0.35, 0.7, 0, paint);
  for (let i = 0; i < 8; i++) {
    const link = new THREE.Mesh(new THREE.TorusGeometry(0.045, 0.012, 4, 8), iron);
    link.position.set(-1.9, 3.55 - i * 0.16, 0);
    link.rotation.y = i % 2 === 0 ? 0 : Math.PI / 2;
    hoist.add(link);
  }
  const hook = new THREE.Mesh(new THREE.TorusGeometry(0.09, 0.025, 5, 10, Math.PI * 1.4), iron);
  hook.position.set(-1.9, 2.3, 0);
  hoist.add(hook);
  place(hoist, 36.9, -11.9, Math.PI);

  // A control cabinet: a tall door, a handle and a column of indicators. A panel, not a machine, so
  // its shape is flat and its light is a row of dots.
  const cabinet = new THREE.Group();
  box(cabinet, 0.9, 2.0, 0.5, 0, 1.0, 0, skin);
  box(cabinet, 0.8, 0.06, 0.02, 0, 1.9, 0.26, iron);
  const dotColours = [0x8fe08a, 0x1e2a1e, 0xe0a04a, 0x1e2a1e, 0xe0d05a];
  for (let i = 0; i < 5; i++) {
    const dot = new THREE.Mesh(
      new THREE.CircleGeometry(0.03, 8),
      new THREE.MeshBasicMaterial({ color: dotColours[i] }),
    );
    dot.position.set(-0.3 + i * 0.15, 1.55, 0.252);
    cabinet.add(dot);
  }
  box(cabinet, 0.05, 0.18, 0.05, 0.34, 1.1, 0.27, iron);
  place(cabinet, -6.2, -5.2, Math.PI / 2);
}

/// What a working facility carries on its surfaces: dirt at the foot of a wall, a drain in the
/// floor, a district's mark stencilled on a wall, and marks someone drew by hand in the ruin. None
/// of them is a word: prose belongs to the family writer (`:1584`), so every mark here is a shape.
function markings(recs: BrushRec[], add: Adder): void {
  const grime = new THREE.MeshBasicMaterial({
    map: map('grime'),
    transparent: true,
    opacity: 0.6,
    depthWrite: false,
    polygonOffset: true,
    polygonOffsetFactor: -2,
  });
  const stencil = new THREE.MeshBasicMaterial({
    map: map('stencil'),
    transparent: true,
    opacity: 0.55,
    depthWrite: false,
    polygonOffset: true,
    polygonOffsetFactor: -3,
  });
  const drain = new THREE.MeshBasicMaterial({
    map: map('drain'),
    transparent: true,
    opacity: 0.7,
    depthWrite: false,
    polygonOffset: true,
    polygonOffsetFactor: -3,
  });
  const chalk = new THREE.MeshBasicMaterial({
    map: map('chalk'),
    transparent: true,
    opacity: 0.7,
    depthWrite: false,
    polygonOffset: true,
    polygonOffsetFactor: -3,
  });

  for (const b of recs) {
    if (b.kind !== 0) continue;
    const sx = b.max[0] - b.min[0];
    const sy = b.max[1] - b.min[1];
    const sz = b.max[2] - b.min[2];
    const thin = Math.min(sx, sz);
    const run = Math.max(sx, sz);
    const cx = (b.min[0] + b.max[0]) * 0.5;
    const cz = (b.min[2] + b.max[2]) * 0.5;

    // A wall: dirt at its foot on both faces, and a mark where a person would read it.
    if (sy >= 2.2 && thin <= 0.6 && run >= 4.0) {
      const alongX = sx >= sz;
      for (const side of [-1, 1]) {
        const face = alongX ? (side < 0 ? b.min[2] : b.max[2]) : side < 0 ? b.min[0] : b.max[0];
        const yaw = alongX ? (side < 0 ? Math.PI : 0) : side > 0 ? Math.PI / 2 : -Math.PI / 2;
        const at = face + side * 0.012;
        const band = new THREE.Mesh(new THREE.PlaneGeometry(run, 0.8), grime);
        band.position.set(alongX ? cx : at, b.min[1] + 0.4, alongX ? at : cz);
        band.rotation.y = yaw;
        add(band);
        // One mark per face, off centre: a wall covered in stencils is a notice board.
        const mark = new THREE.Mesh(new THREE.PlaneGeometry(0.66, 0.66), stencil);
        mark.position.set(
          alongX ? cx + run * 0.24 : at,
          b.min[1] + 1.55,
          alongX ? at : cz + run * 0.24,
        );
        mark.rotation.y = yaw;
        add(mark);
      }
    }

    // A floor slab: a drain on the grid a cleaner would use.
    if (sy <= 0.35 && Math.min(sx, sz) >= 2.5) {
      for (let x = b.min[0] + 3.0; x <= b.max[0] - 2.0; x += 6.0) {
        for (let z = b.min[2] + 3.0; z <= b.max[2] - 2.0; z += 6.0) {
          const grate = new THREE.Mesh(new THREE.PlaneGeometry(0.5, 0.5), drain);
          grate.rotation.x = -Math.PI / 2;
          grate.position.set(x, b.max[1] + 0.006, z);
          add(grate);
        }
      }
    }
  }

  // The ruin: a ring someone drew on the floor and left. Occult markings are a visual element the
  // contract allows, and this one says nothing.
  const ring = new THREE.Mesh(new THREE.PlaneGeometry(2.2, 2.2), chalk);
  ring.rotation.x = -Math.PI / 2;
  ring.position.set(0.6, 0.012, 16.9);
  add(ring);
}

/// **The ruin and the pit, brought up to the intake hall's level.** `:1455` complete visual
/// production, and these were the two spaces the hole was in: they had a brush, a lamp colour and
/// nothing that a still could read. Five things, the same five the hall has: a surface of its own
/// (`ruin-render`, `ruin-floor`, `pit-iron`, `pit-wet`), a fitting of its light's own kind, machine
/// parts that read by function, marks that are shapes and not words, and air where the light falls.
/// Nothing here collides: every part is drawn beside a brush, never instead of one, so the route
/// the tally is reached by is the route the core already walks (`:1347`).
function ruinAndPit(recs: BrushRec[], add: Adder): void {
  const ruinFloor = vmatSurface('ruin-floor');
  const pitIron = vmatSurface('pit-iron');
  const pitWet = vmatSurface('pit-wet');
  const iron = vmatSurface('cast-iron');
  const plate = vmatSurface('riveted-metal');
  const pipeMat = vmatSurface('pipe');

  const mark = (name: string, opacity: number) =>
    new THREE.MeshBasicMaterial({
      map: map(name),
      transparent: true,
      opacity,
      depthWrite: false,
      polygonOffset: true,
      polygonOffsetFactor: -3,
    });
  const scorch = mark('scorch', 0.65);
  const wet = mark('wet', 0.45);
  const barred = mark('bars', 0.8);
  const handMark = mark('hand', 0.75);
  const arrowMark = mark('arrow', 0.7);
  const hazard = new THREE.MeshBasicMaterial({
    map: map('chevron'),
    transparent: true,
    opacity: 0.8,
    depthWrite: false,
    side: THREE.DoubleSide,
    polygonOffset: true,
    polygonOffsetFactor: -3,
  });

  /// A quad standing on a wall face at `at`, `yaw` radians about the world's up.
  const panel = (w: number, h: number, m: THREE.Material, x: number, y: number, z: number, yaw: number) => {
    const p = new THREE.Mesh(new THREE.PlaneGeometry(w, h), m);
    p.position.set(x, y, z);
    p.rotation.y = yaw;
    add(p);
  };
  /// A quad lying on a floor, turned by `turn` radians about the world's up.
  const flat = (w: number, h: number, m: THREE.Material, x: number, y: number, z: number, turn = 0) => {
    const g = new THREE.Group();
    const p = new THREE.Mesh(new THREE.PlaneGeometry(w, h), m);
    p.rotation.x = -Math.PI / 2;
    g.add(p);
    g.position.set(x, y, z);
    g.rotation.y = turn;
    add(g);
  };

  const inPit = (x: number, z: number) => x > -25.4 && x < -16.6 && z > -13.4 && z < -4.6;
  const inRuin = (x: number, z: number) => x > -6.4 && x < 6.4 && z > 11.6 && z < 23.4;

  // ---- The surfaces ----------------------------------------------------------------
  // The pit is a wet iron box: every tall brush in it wears a 1.3 m plate skirt on the face that
  // looks into the room, with the water line above the skirt. The ruin's own walls take their
  // `ruin-render` from the material the core gives them; this pass adds its floor, which the core
  // gives the shared concrete, and the stains that floor has.
  for (const b of recs) {
    if (b.kind !== 0) continue;
    const sx = b.max[0] - b.min[0];
    const sy = b.max[1] - b.min[1];
    const sz = b.max[2] - b.min[2];
    const cx = (b.min[0] + b.max[0]) * 0.5;
    const cz = (b.min[2] + b.max[2]) * 0.5;

    if (inPit(cx, cz) && sy >= 2.0 && Math.min(sx, sz) <= 0.7) {
      const alongX = sx >= sz;
      const run = alongX ? sx : sz;
      const side = alongX ? (cz > -9 ? -1 : 1) : cx > -21 ? -1 : 1;
      const face = alongX ? (side < 0 ? b.min[2] : b.max[2]) : side < 0 ? b.min[0] : b.max[0];
      const yaw = alongX ? (side < 0 ? Math.PI : 0) : side > 0 ? Math.PI / 2 : -Math.PI / 2;
      const at = face + side * 0.014;
      panel(
        run - 0.4,
        1.3,
        pitIron,
        alongX ? cx : at,
        b.min[1] + 0.65,
        alongX ? at : cz,
        yaw,
      );
      panel(
        run - 0.4,
        0.9,
        wet,
        alongX ? cx : at + side * 0.002,
        b.min[1] + 1.95,
        alongX ? at + side * 0.002 : cz,
        yaw,
      );
    }

    // A floor inside either space, laid with the space's own slab.
    if (sy <= 0.4 && Math.min(sx, sz) >= 3.0 && b.min[1] < 0.1) {
      // The skin runs to the wall's foot: an inset skin leaves a seam of the old surface round the
      // room, and a floor with a border is a floor with a mat on it.
      if (inPit(cx, cz) && b.min[1] <= -3.0) {
        flat(sx - 0.06, sz - 0.06, pitWet, cx, b.max[1] + 0.008, cz);
      } else if (inRuin(cx, cz) && b.max[1] <= 0.05) {
        flat(sx - 0.06, sz - 0.06, ruinFloor, cx, b.max[1] + 0.008, cz);
      }
    }
  }

  // ---- Machine parts that read by function -------------------------------------------
  // The pit's risers get flanges and a valve wheel: a pipe is a pipe because it is bolted and can
  // be shut off, and the wheel is what a hand turns.
  const flange = (x: number, y: number, z: number) => {
    const ring = new THREE.Mesh(new THREE.TorusGeometry(0.15, 0.035, 6, 14), plate);
    ring.rotation.x = Math.PI / 2;
    ring.position.set(x, y, z);
    add(ring);
  };
  for (const z of [-12.4, -11.6, -10.8]) {
    for (const y of [-3.0, -1.6]) flange(-25.53, y, z);
  }
  // The valve sits on the pump's own rising stem, not on the wall run: measured 2026-12-10, the
  // pit's structural column at (-20.6, -9.2) hid a wall valve from every place a body can stand.
  const valve = new THREE.Group();
  const wheel = new THREE.Mesh(new THREE.TorusGeometry(0.24, 0.032, 6, 18), iron);
  wheel.rotation.x = Math.PI / 2;
  valve.add(wheel);
  for (let i = 0; i < 3; i++) {
    const spoke = new THREE.Mesh(boxGeometry(0.44, 0.03, 0.03, 0.5), iron);
    spoke.rotation.y = (i * Math.PI) / 3;
    valve.add(spoke);
  }
  const hub = new THREE.Mesh(new THREE.CylinderGeometry(0.05, 0.05, 0.14, 10), plate);
  valve.add(hub);
  // On the top of the pump's discharge stub, which is where the stem comes out: the barrel's own
  // top is at y -2.19 and a wheel at -2.5 would be inside the casting.
  valve.position.set(-22.54, -1.26, -11.4);
  add(valve);
  const stem = new THREE.Mesh(new THREE.CylinderGeometry(0.035, 0.035, 0.62, 8), plate);
  stem.position.set(-22.54, -1.62, -11.4);
  add(stem);
  for (const y of [-1.9, -1.36]) flange(-22.54, y, -11.4);

  // A sump strainer: the plate the water goes through, so the pit has a floor that is working and
  // not only a floor that is wet.
  const strainer = new THREE.Mesh(new THREE.CircleGeometry(0.55, 24), plate);
  strainer.rotation.x = -Math.PI / 2;
  strainer.position.set(-21.4, -3.388, -9.6);
  add(strainer);
  for (let i = 0; i < 7; i++) {
    const slot = new THREE.Mesh(
      new THREE.PlaneGeometry(0.9, 0.035),
      new THREE.MeshBasicMaterial({ color: 0x0a0d0e, transparent: true, opacity: 0.8, depthWrite: false }),
    );
    slot.rotation.x = -Math.PI / 2;
    slot.position.set(-21.4, -3.385, -9.6 - 0.24 + i * 0.08);
    add(slot);
  }
  const rim = new THREE.Mesh(new THREE.TorusGeometry(0.56, 0.03, 4, 22), iron);
  rim.rotation.x = Math.PI / 2;
  rim.position.set(-21.4, -3.386, -9.6);
  add(rim);

  // The ruin's fallen gantry: a beam on rubble, the two things it fell between still bolted to it.
  const beam = new THREE.Group();
  const span = new THREE.Mesh(boxGeometry(3.6, 0.24, 0.3, 1), pipeMat);
  span.position.y = 0.12;
  beam.add(span);
  for (const dx of [-1.5, 1.5]) {
    const end = new THREE.Mesh(boxGeometry(0.26, 0.3, 0.34, 0.5), iron);
    end.position.set(dx, 0.12, 0);
    beam.add(end);
  }
  beam.position.set(-3.2, 0.3, 13.7);
  beam.rotation.y = 0.28;
  beam.rotation.z = 0.05;
  add(beam);

  // Rubble: no two pieces alike, because a box is a crate and rubble is what a wall leaves. It is
  // the wall's own material — what fell is what stood — so it reads as broken render and not as
  // dark iron pebbles on the floor.
  const broken = vmatSurface('ruin-render');
  const rubble = (x: number, z: number, size: number, seed: number, m: THREE.Material = broken) => {
    const r = seeded(seed);
    const rock = new THREE.Mesh(new THREE.IcosahedronGeometry(size, 0), m);
    rock.scale.set(1 + r() * 0.5, 0.5 + r() * 0.6, 1 + r() * 0.6);
    rock.rotation.set(r() * 1.2, r() * Math.PI * 2, r() * 1.2);
    rock.position.set(x, size * 0.42, z);
    add(rock);
  };
  // The beam's bed, then the drift at the ruin's west wall and the fall by the south.
  rubble(-4.5, 13.5, 0.48, 11);
  rubble(-3.9, 14.1, 0.36, 12);
  rubble(-2.2, 13.4, 0.42, 13);
  rubble(-1.6, 14.0, 0.3, 14);
  rubble(-5.3, 18.4, 0.46, 15);
  rubble(-5.0, 19.0, 0.34, 16);
  rubble(-5.35, 20.2, 0.4, 17);
  rubble(-4.3, 22.3, 0.36, 18);
  rubble(-1.2, 22.5, 0.44, 19);
  rubble(1.1, 22.2, 0.32, 20);
  // A few pieces of the fallen gantry among the wall: iron, and smaller, because a beam breaks.
  rubble(-2.9, 14.6, 0.2, 21, iron);
  rubble(-4.0, 13.0, 0.17, 22, pipeMat);
  rubble(-5.6, 17.6, 0.19, 23, iron);

  // **The roof that fell in.** The shaft over the ruin is a light well, and it is drawn with a
  // buckled lip and two torn stubs of the run that used to cross it, so the hole reads as a
  // collapse and not as a black rectangle in the ceiling (`:1347`).
  const lip = new THREE.Group();
  for (const [w, d, x, z] of [
    [4.4, 0.16, -1.0, 16.92],
    [4.4, 0.16, -1.0, 20.58],
    [0.16, 3.8, -3.08, 18.75],
    [0.16, 3.8, 1.08, 18.75],
  ] as const) {
    const bar = new THREE.Mesh(boxGeometry(w, 0.14, d, 0.5), plate);
    bar.position.set(x, 3.28, z);
    bar.rotation.z = 0.03;
    lip.add(bar);
  }
  add(lip);
  for (const [x, z, yaw] of [
    [-3.3, 18.2, 0.2],
    [1.3, 19.4, -0.35],
  ] as const) {
    const stub = new THREE.Mesh(new THREE.CylinderGeometry(0.09, 0.09, 0.7, 10), pipeMat);
    stub.position.set(x, 2.95, z);
    stub.rotation.z = yaw;
    add(stub);
  }

  // A buckled rail: three lengths of it, each on a different line, because a rail that is straight
  // is a rail that is in use.
  for (const [z, turn] of [
    [16.7, 0.06],
    [17.5, -0.14],
    [18.2, 0.22],
  ] as const) {
    const rail = new THREE.Mesh(boxGeometry(1.3, 0.09, 0.08, 0.5), plate);
    rail.position.set(-1.6, 0.06, z as number);
    rail.rotation.y = turn;
    add(rail);
  }

  // ---- Marks that are shapes, not words ----------------------------------------------
  // A hand pressed on the partition, the way through marked on the floor, a place shut and barred,
  // where the fire was, and where the water stood.
  panel(0.42, 0.42, handMark, -3.4, 1.5, 15.78, Math.PI);
  panel(0.42, 0.42, handMark, -2.6, 1.32, 15.78, Math.PI);
  flat(1.1, 0.5, arrowMark, 1.4, 0.014, 14.2, -Math.PI / 2);
  panel(0.9, 0.9, barred, -5.684, 1.55, 21.0, Math.PI / 2);
  panel(1.8, 1.8, scorch, -5.682, 1.8, 18.2, Math.PI / 2);
  panel(1.7, 1.7, scorch, 1.4, 1.7, 22.68, Math.PI);
  panel(0.9, 0.9, barred, 5.684, 1.6, 16.9, -Math.PI / 2);
  flat(2.6, 1.6, wet, -4.2, 0.014, 17.2, 0.2);
  flat(2.2, 1.2, wet, 2.0, 0.014, 21.0, -0.5);
  flat(1.0, 0.32, hazard, 3.4, 0.014, 18.7, Math.PI / 2);
  flat(0.9, 0.9, scorch, -1.0, 0.014, 20.6, 0.4);

  // The pit: hazard paint round the sump, and the water line where it stands.
  for (const [w, d, x, z, turn] of [
    [1.8, 0.3, -21.4, -8.7, 0],
    [1.8, 0.3, -21.4, -10.5, 0],
    [0.3, 2.1, -22.3, -9.6, 0],
    [0.3, 2.1, -20.5, -9.6, 0],
  ] as const) {
    flat(w as number, d as number, hazard, x as number, -3.386, z as number, turn as number);
  }
  flat(3.4, 2.0, wet, -22.6, -3.386, -6.4, 0.1);
  panel(0.9, 0.9, barred, -18.684, -1.7, -8.2, -Math.PI / 2);
}

/// Everything this file draws that is not a brush: the wall runs, the paint, the fixtures, the
/// facility's machines and the markings. Called once per world build, so a rebuild (a card leaving
/// a tin) redraws it too.
export function buildDetail(recs: BrushRec[], add: Adder): void {
  wallRuns(recs, add);
  floorPaint(recs, add);
  fixtures(add);
  props(add);
  plantProps(add);
  markings(recs, add);
  ruinAndPit(recs, add);
}

// ---- Machines ------------------------------------------------------------------------------

/// A machine part's material. A role's paint is a surface like any other, so it is named by its
/// `.vmat` and not by a number here (`:1227` machine models, `:311` mechanical assemblies).
function partMaterial(name: string): THREE.Material {
  return vmatSurface(name);
}

export type MachineRig = { group: THREE.Group; spin: (distance: number) => void };

/// One machine's model, built to its role: a porter is a tall carrying frame with a load, a fitter
/// is a low bench with a vice and a pipe frame, a sweeper is a drum on a handle. The silhouette is
/// the identity, so a still names the role with no label (`:1361`, `:1227`).
export function makeMachine(role: number, half: [number, number, number]): MachineRig {
  const group = new THREE.Group();
  const paint = partMaterial('mechanical-assembly');
  const dark = partMaterial('cast-iron');
  const metal = partMaterial('riveted-metal');
  const rubber = partMaterial('cable-sheathing');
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
      const bristle = new THREE.Mesh(boxGeometry(0.36, 0.03, 0.03, 0.5), partMaterial('institutional-furnishing'));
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
  /// The arm that goes through an opening ahead of a folded body, so a room shows a limb.
  reach: THREE.Object3D;
  /// The shadow it throws on the wall it is walking at: seen before the body is.
  ahead: THREE.Mesh;
};

/// The thing that comes looking: a long body, too many ribs, arms past its knees and a head that
/// is mostly jaw. Thin and dark, so a corridor shows it as an outline and a limb (`:355`).
export function makeEntity(): EntityRig {
  const root = new THREE.Group();
  const skin = vmatSurface('entity');
  const bone = vmatSurface('entity');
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
  // Ribs: two bands the chest carries, in the body's own surface, not shelves bolted on it.
  for (let i = 0; i < 2; i++) {
    const rib = tube(0.262 - i * 0.014, 0.262 - i * 0.014, 0.02, 0, 0.22 + i * 0.15, 0, skin, torso, 6);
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

  // A contact shadow that fades at its edge: a hard black disc under a body reads as a hole in the
  // floor, and this one has to hold the body down without drawing attention to itself.
  const shadow = new THREE.Mesh(
    new THREE.PlaneGeometry(1.5, 1.5),
    new THREE.MeshBasicMaterial({
      map: map('glow'),
      color: 0x000000,
      transparent: true,
      opacity: 0.55,
      depthWrite: false,
    }),
  );
  shadow.rotation.x = -Math.PI / 2;
  shadow.position.y = 0.012;
  root.add(shadow);

  // **A limb through the opening** (`:355` nothing whole in a room). When the body folds into a
  // hatch or a duct it puts one arm out ahead of itself, so what the room shows is an arm and not
  // a whole body. It lies along the body's own forward, which is its local +x, and it is hidden
  // unless the body is compressed.
  const reach = new THREE.Group();
  reach.position.set(0.1, 0.52, 0);
  const forearm = tube(0.055, 0.042, 0.72, 0.36, 0, 0, skin, reach, 6);
  forearm.rotation.z = -Math.PI / 2;
  for (const f of [-0.05, 0, 0.05]) {
    const finger = part(0.12, 0.016, 0.016, 0.76, f * 0.4, f, bone, reach);
    finger.rotation.y = f * 2.2;
  }
  reach.visible = false;
  root.add(reach);

  // **The shadow it throws on the wall it walks at.** A flat dark thing on the wall, placed by the
  // page where the body's line meets the geometry, so a room can show the shadow while the body is
  // still in the doorway beside it.
  const ahead = new THREE.Mesh(
    new THREE.PlaneGeometry(1.15, 1.7),
    new THREE.MeshBasicMaterial({
      // A body's shape, not a round glow: the room reads a figure between the light and the wall.
      map: map('silhouette'),
      color: 0x070a0d,
      transparent: true,
      opacity: 0,
      depthWrite: false,
    }),
  );
  ahead.visible = false;

  return { root, torso, head, arms, legs, shadow, reach, ahead };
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
  // The spine carries the walk, and the head is always turned a little off the body's facing: a
  // body that swings from the hips reads as a body, a stack of parts reads as a model (`:355`).
  rig.torso.rotation.z = s * 0.05 * Math.min(1, speed / 1.6);
  rig.torso.position.x = s * 0.02;
  rig.torso.position.y = 0.92 + Math.abs(Math.cos(walk)) * 0.018;
  rig.head.rotation.z = Math.sin(walk * 0.35) * 0.1;
  rig.head.rotation.x = 0.2 + Math.sin(walk * 0.21) * 0.06;
  rig.shadow.scale.setScalar(1 - (1 - squash) * 0.35);
  // The arm reaches further the lower the body folds, so a body in a hatch is a limb in a hatch.
  rig.reach.visible = height < 1.3;
  if (rig.reach.visible) {
    rig.reach.position.x = 0.08 + (1.3 - height) * 0.55;
    rig.reach.rotation.z = (1.3 - height) * 0.2;
  }
}

// ---- Lamps and dust ------------------------------------------------------------------------

export type LampRig = {
  group: THREE.Group;
  setOn: (on: boolean) => void;
  /// The dust in the lamp's own beam, moved on the frame clock.
  update: (dt: number) => void;
};

export type LampKind = 'warm' | 'sodium' | 'cool' | 'red';

/// A lamp's fixture, built to the kind of light it is: a caged bulkhead for sodium, a long trough
/// for a work light, a small domed guard for a warning, a shade for an ordinary lamp. The shaft of
/// lit air fades at both ends, because a shaft with an even alpha is a glass wedge and not air.
/// The halo and the shaft go out with the bulb, because they are the bulb's, not the room's.
export function makeLampFixture(
  tone: LampTone,
  centre: THREE.Vector3,
  kind: LampKind = 'warm',
): LampRig {
  const group = new THREE.Group();
  group.position.copy(centre);
  const metal = vmatSurface('cast-iron');
  const guard = vmatSurface('riveted-metal');

  if (kind === 'cool') {
    // A work light: a long trough with a diffuser face, so its pool is wide and flat.
    const trough = new THREE.Mesh(boxGeometry(0.92, 0.1, 0.24, 0.5), metal);
    trough.position.y = 0.16;
    group.add(trough);
    const face = new THREE.Mesh(
      boxGeometry(0.84, 0.02, 0.18, 0.5),
      new THREE.MeshBasicMaterial({ color: tone.bulb }),
    );
    face.position.y = 0.1;
    group.add(face);
    for (const dx of [-0.4, 0.4]) {
      const hook = new THREE.Mesh(boxGeometry(0.02, 0.14, 0.02, 0.5), guard);
      hook.position.set(dx, 0.24, 0);
      group.add(hook);
    }
  } else {
    const size = kind === 'red' ? 0.3 : 0.46;
    const housing = new THREE.Mesh(boxGeometry(size, 0.1, size, 0.5), metal);
    housing.position.y = 0.16;
    group.add(housing);
    const shade = new THREE.Mesh(
      new THREE.CylinderGeometry(
        kind === 'red' ? 0.14 : 0.09,
        kind === 'red' ? 0.2 : 0.3,
        0.14,
        12,
        1,
        true,
      ),
      metal,
    );
    shade.position.y = 0.09;
    group.add(shade);
    const r = kind === 'red' ? 0.19 : 0.3;
    for (let i = 0; i < 4; i++) {
      const bar = new THREE.Mesh(boxGeometry(0.012, 0.012, r * 2, 0.5), guard);
      bar.rotation.y = (i * Math.PI) / 2;
      group.add(bar);
    }
    if (kind === 'sodium') {
      // A caged bulkhead: two rings round the shade, so the still says which light it is.
      for (const y of [0.03, -0.05]) {
        const ring = new THREE.Mesh(new THREE.TorusGeometry(r * 0.92, 0.008, 4, 16), guard);
        ring.rotation.x = Math.PI / 2;
        ring.position.y = y;
        group.add(ring);
      }
    }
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
  glow.scale.setScalar(kind === 'cool' ? 1.15 : kind === 'red' ? 0.55 : 0.85);
  (glow.material as THREE.SpriteMaterial).opacity = 0.26;
  group.add(glow);

  const shaftHeight = kind === 'cool' ? 2.4 : Math.min(2.6, tone.range * 0.26);
  const shaftRadius = kind === 'cool' ? 1.1 : kind === 'red' ? 0.4 : 0.6;
  const shaft = new THREE.Mesh(
    new THREE.CylinderGeometry(0.2, shaftRadius, shaftHeight, 16, 1, true),
    // The falloff is the point: bright at the bulb, gone at the floor, so the cone reads as air and
    // not as a pane of tinted glass. Measured 2026-12-10: an even alpha drew glass wedges across the
    // foundry, and the light read as a stained window.
    new THREE.ShaderMaterial({
      uniforms: {
        uColor: { value: new THREE.Color(tone.light) },
        uStrength: { value: kind === 'red' ? 0.014 : 0.026 },
      },
      vertexShader: `
        varying float vH;
        void main() {
          vH = uv.y;
          gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
        }`,
      fragmentShader: `
        uniform vec3 uColor;
        uniform float uStrength;
        varying float vH;
        void main() {
          // A band that is strong under the bulb and gone by the floor, and gone again at the bulb.
          float fade = smoothstep(0.0, 0.22, vH) * (1.0 - smoothstep(0.45, 1.0, vH));
          gl_FragColor = vec4(uColor, fade * uStrength);
        }`,
      transparent: true,
      depthWrite: false,
      blending: THREE.AdditiveBlending,
      side: THREE.DoubleSide,
    }),
  );
  shaft.position.y = -shaftHeight / 2 - 0.02;
  group.add(shaft);

  // **Dust in the beam, and only in the beam** (`civilians_game_contract.md:1221`). The particles
  // are born inside the cone and die at its foot, so a lamp is a volume with air moving in it and
  // not a coloured wedge. The room's own float is `makeDust`; this is the part the light catches.
  // The ruin's red guards are small and few, so each one carries enough motes for a still of the
  // ruin to show air in its beam and not a bare bulb (`:1221` the light catches the air).
  const moteCount = kind === 'cool' ? 130 : kind === 'red' ? 40 : 96;
  const motePos = new Float32Array(moteCount * 3);
  const moteDrift = new Float32Array(moteCount * 3);
  const mr = seeded(90210 + Math.round(Math.abs(centre.x) * 31 + Math.abs(centre.z) * 17));
  const resetMote = (i: number) => {
    // The cone is narrow at the bulb and `shaftRadius` at the floor, so a particle's height sets
    // how far from the axis it may sit: that is what makes the cloud a cone and not a cylinder.
    const h = mr();
    const spread = 0.16 + (shaftRadius - 0.16) * h;
    const angle = mr() * Math.PI * 2;
    const radius = Math.sqrt(mr()) * spread;
    motePos[i * 3] = Math.cos(angle) * radius;
    motePos[i * 3 + 1] = -0.04 - h * (shaftHeight - 0.06);
    motePos[i * 3 + 2] = Math.sin(angle) * radius;
    moteDrift[i * 3] = (mr() - 0.5) * 0.035;
    moteDrift[i * 3 + 1] = -(0.03 + mr() * 0.06);
    moteDrift[i * 3 + 2] = (mr() - 0.5) * 0.035;
  };
  for (let i = 0; i < moteCount; i++) resetMote(i);
  const moteGeo = new THREE.BufferGeometry();
  moteGeo.setAttribute('position', new THREE.BufferAttribute(motePos, 3));
  const motes = new THREE.Points(
    moteGeo,
    new THREE.PointsMaterial({
      size: kind === 'cool' ? 0.028 : 0.034,
      map: map('dust'),
      color: new THREE.Color(tone.light).lerp(new THREE.Color(0xffffff), 0.45),
      transparent: true,
      opacity: 0.42,
      depthWrite: false,
      blending: THREE.AdditiveBlending,
      sizeAttenuation: true,
    }),
  );
  motes.frustumCulled = false;
  group.add(motes);

  return {
    group,
    setOn: (on: boolean) => {
      glow.visible = on;
      shaft.visible = on;
      motes.visible = on;
    },
    update: (dt: number) => {
      if (!motes.visible) return;
      for (let i = 0; i < moteCount; i++) {
        const i3 = i * 3;
        motePos[i3] += moteDrift[i3] * dt;
        motePos[i3 + 1] += moteDrift[i3 + 1] * dt;
        motePos[i3 + 2] += moteDrift[i3 + 2] * dt;
        if (motePos[i3 + 1] < -shaftHeight - 0.1) resetMote(i);
      }
      (moteGeo.getAttribute('position') as THREE.BufferAttribute).needsUpdate = true;
    },
  };
}

export type Steam = { group: THREE.Group; update: (dt: number, camera: THREE.Camera) => void };

/// Steam at a vent: a column of soft puffs that rises, spreads and thins (`:1229` vapour).
///
/// A plume is a vertical stack of sprites, because a still has to show it and a sprite always faces
/// the camera: six puffs from the vent mouth to the top of its rise, each one wider than the last
/// and fainter, and the whole column breathing on the frame clock. No words, no colour of its own —
/// it is the room's air catching a room's light.
export function makeSteam(spots: Array<[number, number, number]>, height = 1.5, puffs = 6): Steam {
  const group = new THREE.Group();
  // The puffs are planes turned to the camera on the frame clock, which is the same path the
  // lamp's halo takes: a sprite did not draw on this renderer, and a still that cannot show the
  // vapour is not evidence of it.
  const parts: Array<{ mesh: THREE.Mesh; opacity: number; phase: number; rise: number; x: number }> = [];
  spots.forEach(([x, y, z], s) => {
    for (let i = 0; i < puffs; i++) {
      const t = (i + 0.5) / puffs;
      const opacity = 0.5 * (1 - t) * (1 - t);
      const mesh = new THREE.Mesh(
        new THREE.PlaneGeometry(1, 1),
        new THREE.MeshBasicMaterial({
          map: map('glow'),
          color: 0xdfe7e4,
          transparent: true,
          opacity,
          depthWrite: false,
          blending: THREE.AdditiveBlending,
          side: THREE.DoubleSide,
        }),
      );
      mesh.position.set(x, y + t * height, z);
      mesh.scale.setScalar(0.42 + t * 1.1);
      group.add(mesh);
      parts.push({ mesh, opacity, phase: s * 0.9 + i * 0.42, rise: t, x });
    }
  });
  return {
    group,
    update: (dt: number, camera: THREE.Camera) => {
      for (const p of parts) {
        p.phase += dt * 0.55;
        const breathe = 0.85 + 0.15 * Math.sin(p.phase);
        p.mesh.scale.setScalar((0.42 + p.rise * 1.1) * breathe);
        (p.mesh.material as THREE.MeshBasicMaterial).opacity = p.opacity * breathe;
        // A slow sideways wander, so the column is air and not a stack of discs.
        p.mesh.position.x = p.x + Math.sin(p.phase * 0.7) * 0.12;
        p.mesh.quaternion.copy(camera.quaternion);
      }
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
      // A mote the camera nearly touches is a bokeh ball: small and faint keeps the float fine and
      // keeps the floor readable.
      size: 0.022,
      map: map('dust'),
      color: 0xd6dcd8,
      transparent: true,
      opacity: 0.16,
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
