// Play the deployed page from spawn to the ending with real input: a click to take the view, the
// mouse to look, KeyW to walk, KeyE at what the body stands at. The route is planned on the page's
// own collision world (`__civSolid`, the core's `civ_solid_at`), and every metre is walked. Nothing
// here teleports the body or calls an engine step.
//
// The look sensitivity is the one `tools/play-probe.mjs` measured through the locked pointer
// (-0.0022 rad per pixel); yaw 0 looks at -z and yaw pi/2 at -x.
//
// Usage: node tools/play.mjs
//        CIV_URL=https://alacripose.github.io/civilians node tools/play.mjs
import { chromium } from 'playwright';
import fs from 'node:fs';

const URL = process.env.CIV_URL || 'http://127.0.0.1:4173';
const LOG = process.env.CIV_PLAY_LOG || 'docs/evidence/phase7-play-run.log';
const lines = [];
const say = (s) => {
  lines.push(s);
  console.log(s);
  fs.writeFileSync(LOG, lines.join('\n') + '\n');
};

// A door leaf is passable to this session because the body opens it: the driver presses KeyE when
// the page says it stands at a door. The boxes are the ones the core prints in
// `the_complex_doors_and_discoveries_by_number`.
const DOORS = [
  [-0.8, 0.8, 4.09, 4.21],
  [-0.8, 0.8, -4.21, -4.09],
  [-6.91, -6.79, -9.8, -8.2],
  [-7.21, -7.09, -9.8, -8.2],
  [6.79, 6.91, -12.8, -11.2],
  [13.09, 13.21, -12.8, -11.2],
  [20.79, 20.91, -8.8, -7.2],
  [27.09, 27.21, -8.8, -7.2],
];

// `low`: the card is under the bunk, and the core refuses a low discovery to a body that is standing
// (`:477`), so the body crouches to reach it. The other three are at standing height.
// Each stop is a list of corridor points and then the discovery itself. The corridor points are the
// openings the collision map shows (`tools/play-map.mjs`), and A* fills in between them. A point in
// the middle of an opening matters: measured 2026-12-10, the fitter's alcove is entered by a 1.4 m
// opening with no leaf, so the aim loop had no door to centre on and walked into the wall beside it;
// the last two points thread that opening. The stand point is inside the discovery's 1.2 m reach and
// not at its edge: the fitter's tin 1.19 m away failed on a 0.4 m miss.
// The ruin is second, not last: its leg is short and clean from the hall, and the leg that is long
// is left at the end where the run stops. Measured 2026-12-10: the long return from the far
// district, followed by the ruin, was the leg that kept failing.
const STOPS = [
  ['the card in the tin', [[-5.6, 6.6], [-7.0, 5.9]], -7.9, 5.35, true],
  [
    'the ruin tally',
    [[-5.6, 6.6], [-4.0, 6.6], [0.0, 8.0], [0.0, 11.6], [0.0, 14.5]],
    4.2,
    19.6,
    false,
  ],
  [
    "the fitter's tin",
    // The tin is reached from the corridor, not from inside its nook: the discovery's reach is
    // 1.2 m, and a body that walks into the nook cannot turn round in it.
    [[0.0, 14.5], [0.0, 11.6], [0.0, 8.0], [0.0, 5.6], [0.0, 3.0], [0.0, -3.0], [0.0, -5.5], [-6.2, -9.0], [-8.8, -9.0], [-11.6, -11.2], [-12.3, -13.2], [-14.0, -13.5], [-13.7, -14.7]],
    -12.6,
    -14.8,
    false,
  ],
  [
    "the sweeper's tin",
    [[-12.3, -13.0], [-8.8, -9.0], [-5.5, -9.0], [6.2, -12.0], [8.4, -12.0], [12.6, -12.0], [14.6, -11.2], [16.8, -8.6], [19.4, -8.0], [20.2, -8.0], [22.5, -8.0], [26.4, -8.0], [28.5, -8.0], [33.0, -6.0]],
    37.85,
    -2.35,
    false,
  ],
];

const browser = await chromium.launch({
  channel: 'msedge',
  headless: true,
  args: ['--enable-gpu', '--ignore-gpu-blocklist', '--hide-scrollbars'],
});
const page = await browser.newPage({ viewport: { width: 1280, height: 720 }, deviceScaleFactor: 1 });
page.on('pageerror', (e) => say(`page error: ${e.message}`));
await page.goto(URL + '/', { waitUntil: 'load' });
await page.waitForSelector('canvas', { timeout: 30000 });
await page.waitForFunction(() => typeof window.__civPlay === 'function' && typeof window.__civSolid === 'function', { timeout: 30000 });
await page.evaluate(() => document.querySelector('#lock')?.classList.add('hidden'));
const state = () => page.evaluate(() => window.__civPlay());
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

await page.mouse.click(640, 360);
await sleep(700);
let s = await state();
say(`spawn: (${s.x.toFixed(2)}, ${s.z.toFixed(2)}) yaw ${s.yaw.toFixed(3)} locked ${s.locked} found ${s.found} central ${s.central}`);

// One pass of the core's collision test over the whole complex: 0.3 m cells, the doors cleared.
const STEP = 0.3;
const X0 = -24, X1 = 46, Z0 = -24, Z1 = 26;
const grid = await page.evaluate(
  ({ STEP, X0, X1, Z0, Z1, DOORS }) => {
    const nx = Math.ceil((X1 - X0) / STEP);
    const nz = Math.ceil((Z1 - Z0) / STEP);
    const solid = new Uint8Array(nx * nz);
    for (let ix = 0; ix < nx; ix++) {
      for (let iz = 0; iz < nz; iz++) {
        const x = X0 + (ix + 0.5) * STEP;
        const z = Z0 + (iz + 0.5) * STEP;
        solid[ix * nz + iz] = window.__civSolid(x, z) ? 1 : 0;
      }
    }
    for (const [x0, x1, z0, z1] of DOORS) {
      for (let ix = 0; ix < nx; ix++) {
        for (let iz = 0; iz < nz; iz++) {
          const x = X0 + (ix + 0.5) * STEP;
          const z = Z0 + (iz + 0.5) * STEP;
          if (x >= x0 - 0.2 && x <= x1 + 0.2 && z >= z0 - 0.2 && z <= z1 + 0.2) solid[ix * nz + iz] = 0;
        }
      }
    }
    return { nx, nz, solid: Array.from(solid) };
  },
  { STEP, X0, X1, Z0, Z1, DOORS },
);
const { nx, nz } = grid;
const solid = Uint8Array.from(grid.solid);
const cell = (ix, iz) => solid[ix * nz + iz] === 1;
const toCell = (x, z) => [Math.floor((x - X0) / STEP), Math.floor((z - Z0) / STEP)];
const toWorld = (ix, iz) => [X0 + (ix + 0.5) * STEP, Z0 + (iz + 0.5) * STEP];
say(`collision world: ${nx} x ${nz} cells at ${STEP} m, ${solid.reduce((a, b) => a + b, 0)} solid`);

function freeNear(ix, iz) {
  for (let r = 0; r <= 3; r++) {
    for (let dx = -r; dx <= r; dx++) {
      for (let dz = -r; dz <= r; dz++) {
        const a = ix + dx, b = iz + dz;
        if (a >= 0 && b >= 0 && a < nx && b < nz && !cell(a, b)) return [a, b];
      }
    }
  }
  return null;
}

function astar(from, to) {
  const a = freeNear(...toCell(from[0], from[1])) || toCell(from[0], from[1]);
  const b = freeNear(...toCell(to[0], to[1])) || toCell(to[0], to[1]);
  const start = a[0] * nz + a[1];
  const goal = b[0] * nz + b[1];
  const open = new Map([[start, 0]]);
  const came = new Map();
  const g = new Map([[start, 0]]);
  const h = (i) => {
    const ix = Math.floor(i / nz), iz = i % nz;
    return Math.hypot(ix - b[0], iz - b[1]);
  };
  const seen = new Set();
  while (open.size) {
    let best = null, bestF = Infinity;
    for (const [i, f] of open) if (f < bestF) { bestF = f; best = i; }
    open.delete(best);
    if (best === goal) {
      const path = [];
      let i = best;
      while (i !== undefined) {
        const ix = Math.floor(i / nz), iz = i % nz;
        path.push(toWorld(ix, iz));
        i = came.get(i);
      }
      return path.reverse();
    }
    if (seen.has(best)) continue;
    seen.add(best);
    const ix = Math.floor(best / nz), iz = best % nz;
    for (let dx = -1; dx <= 1; dx++) {
      for (let dz = -1; dz <= 1; dz++) {
        if (!dx && !dz) continue;
        const jx = ix + dx, jz = iz + dz;
        if (jx < 0 || jz < 0 || jx >= nx || jz >= nz || cell(jx, jz)) continue;
        if (dx && dz && (cell(ix + dx, iz) || cell(ix, iz + dz))) continue;
        const j = jx * nz + jz;
        const ng = (g.get(best) ?? Infinity) + Math.hypot(dx, dz);
        if (ng < (g.get(j) ?? Infinity)) {
          g.set(j, ng);
          came.set(j, best);
          open.set(j, ng + h(j));
        }
      }
    }
  }
  return null;
}

const PER_PIXEL = -0.0022;
const wrap = (a) => {
  while (a > Math.PI) a -= 2 * Math.PI;
  while (a < -Math.PI) a += 2 * Math.PI;
  return a;
};
// The camera's basis is forward `(sin yaw, cos yaw)` (`motion::camera_basis`), so the yaw that
// looks at a point is `atan2(dx, dz)`. The old negative form aimed the page's camera 180 degrees
// off the walk it was making.
const want = (fx, fz, tx, tz) => Math.atan2(tx - fx, tz - fz);

let pointerX = 640;
async function turn(delta) {
  if (Math.abs(delta) < 0.03) return;
  const px = Math.max(-300, Math.min(300, delta / PER_PIXEL));
  const steps = Math.max(1, Math.round(Math.abs(px) / 30));
  for (let i = 0; i < steps; i++) {
    pointerX += px / steps;
    await page.mouse.move(pointerX, 360);
    await sleep(10);
  }
}

async function press(code, ms = 80) {
  await page.keyboard.down(code);
  await sleep(ms);
  await page.keyboard.up(code);
  await sleep(150);
}

// A tight place is escaped the way a player escapes it: back out, strafe, turn, and go again. The
// body is 0.62 m wide and the foundry nook's doorway is 1.00 m clear, so there is 0.19 m each side
// and a walk that only turns runs the shoulder into the frame.
async function unstick(n) {
  await page.keyboard.up('KeyW');
  await page.keyboard.down('KeyS');
  await sleep(600 + (n % 2) * 250);
  await page.keyboard.up('KeyS');
  // No strafe. A side-step out of a doorway is a walk the aim loop did not ask for, and with the
  // camera's right now truly the camera's right a fixed side can carry the body out of the opening
  // and across the room behind it. Measured 2026-12-10: the fitter's doorway cost a 5.6 m walk west
  // into the pump house, and the key was pressed at a wall. Backing out and re-aiming is enough,
  // because the aim loop already goes for the middle of an opening it stands at.
  await sleep(250);
}

// Pursuit of a planned route: aim at a point along it, advance that point as the body reaches it,
// and press KeyE whenever the page says the body stands at a door. One loop, one deadline, so a long
// leg is not cut into short walks that each run out of time.
async function walkPath(path, deadlineMs = 200000) {
  const start = Date.now();
  let i = 0;
  let last = await state();
  let still = 0;
  let walking = false;
  let wedges = 0;
  let aimSince = Date.now();
  while (Date.now() - start < deadlineMs) {
    const now = await state();
    let aim = path[Math.min(path.length - 1, i)];
    // In a doorway the body goes for the middle of the opening, not for the next plan point: a body
    // that walks at a plan point from the side of a frame pushes its shoulder into the jamb and
    // stays there. Measured 2026-12-10: the east door was open and the body stood at its south end
    // for a whole leg.
    if (now.near >= 0 && Date.now() - aimSince > 2500) {
      const [x0, x1, z0, z1] = DOORS[now.near];
      const cx = (x0 + x1) / 2;
      const cz = (z0 + z1) / 2;
      const acrossZ = x1 - x0 < z1 - z0;
      const off = acrossZ ? now.z - cz : now.x - cx;
      if (Math.abs(off) > 0.2) aim = acrossZ ? [now.x, cz] : [cx, now.z];
    }
    if (Math.hypot(now.x - aim[0], now.z - aim[1]) < 0.34) {
      if (i >= path.length - 1) break;
      i = Math.min(path.length - 1, i + 1);
      aimSince = Date.now();
      continue;
    }
    // The leaf at the body's hand. Only a leaf that is not yet out of the way takes the key: a key
    // at an open leaf toggles it shut, and a key at a moving leaf reverses it, so the body holds
    // the frame for ever. Measured 2026-12-10: a body that took the key at an open east door never
    // walked through it. An open leaf is walked through.
    if (now.near >= 0) {
      const leaf = now.doors[now.near] ?? 0;
      if (leaf < 0.95) {
        if (walking) {
          await page.keyboard.up('KeyW');
          walking = false;
        }
        if (leaf < 0.1) await press('KeyE');
        for (let k = 0; k < 20; k++) {
          await sleep(120);
          if (((await state()).doors[now.near] ?? 0) >= 0.95) break;
        }
        aimSince = Date.now();
        continue;
      }
    }
    const error = wrap(want(now.x, now.z, aim[0], aim[1]) - now.yaw);
    // Turn in place before walking: a body that walks while it turns arcs into the wall it is
    // turning away from, and the corridors here are 0.9 m wide.
    if (Math.abs(error) > 0.18) {
      if (walking) {
        await page.keyboard.up('KeyW');
        walking = false;
      }
      await turn(error);
      aimSince = Date.now();
      await sleep(40);
      continue;
    }
    if (!walking) {
      await page.keyboard.down('KeyW');
      walking = true;
    }
    if (Date.now() - aimSince > 15000) {
      // This point is not being reached: take the next one in the plan.
      i = Math.min(path.length - 1, i + 6);
      aimSince = Date.now();
    }
    if (Math.hypot(now.x - last.x, now.z - last.z) < 0.02) {
      still++;
      if (still === 15 && wedges < 4) {
        wedges += 1;
        walking = false;
        await unstick(wedges);
        still = 0;
        aimSince = Date.now();
      }
      if (still > 60) {
        i = Math.min(path.length - 1, i + 6);
        still = 0;
      }
    } else still = 0;
    last = now;
    await sleep(50);
  }
  if (walking) await page.keyboard.up('KeyW');
  return state();
}

// `CIV_PLAY_ONLY` runs one stop, so a leg is tuned in two minutes instead of ten.
const only = process.env.CIV_PLAY_ONLY || '';
for (const [name, vias, tx, tz, low] of only ? STOPS.filter((s) => s[0] === only) : STOPS) {
  for (const [vx, vz] of vias) {
    const here = await state();
    const path = astar([here.x, here.z], [vx, vz]);
    if (!path) {
      say(`  no route to (${vx.toFixed(2)}, ${vz.toFixed(2)})`);
      continue;
    }
    let got = await walkPath(path, 90000);
    let off = Math.hypot(got.x - vx, got.z - vz);
    if (off > 1.5) {
      // A leg that ended short is walked again on a fresh plan from where the body actually is: the
      // first plan set out from a place the body had not reached.
      const again = astar([got.x, got.z], [vx, vz]);
      if (again) {
        got = await walkPath(again, 90000);
        off = Math.hypot(got.x - vx, got.z - vz);
        say(`  retried (${vx.toFixed(2)}, ${vz.toFixed(2)})`);
      }
    }
    say(
      `  via (${vx.toFixed(2)}, ${vz.toFixed(2)}): at (${got.x.toFixed(2)}, ${got.z.toFixed(2)}), ${off.toFixed(2)} m off`,
    );
  }
  const here = await state();
  const path = astar([here.x, here.z], [tx, tz]);
  if (!path) {
    say(`${name}: no route in the collision world from (${here.x.toFixed(2)}, ${here.z.toFixed(2)})`);
    continue;
  }
  say(`${name}: ${path.length} cells planned from (${here.x.toFixed(2)}, ${here.z.toFixed(2)})`);
  let end = await walkPath(path, 90000);
  let off = Math.hypot(end.x - tx, end.z - tz);
  say(`${name}: arrived at (${end.x.toFixed(2)}, ${end.z.toFixed(2)}), ${off.toFixed(2)} m off, found ${end.found}`);
  // A leg that ended somewhere else is walked again on a fresh plan from where the body actually
  // is, exactly as a corridor point is. Measured 2026-12-10: the fitter's tin leg planned 1.6 m and
  // ended 5.6 m away in the pump house, and the key was pressed at a wall.
  if (off > 1.0) {
    const again = astar([end.x, end.z], [tx, tz]);
    if (again) {
      end = await walkPath(again, 60000);
      off = Math.hypot(end.x - tx, end.z - tz);
      say(
        `  retried the leg: at (${end.x.toFixed(2)}, ${end.z.toFixed(2)}), ${off.toFixed(2)} m off, found ${end.found}`,
      );
    }
  }
  // The last step is a player's. A walk stops when it is near its point, and "near" is 0.34 m, so a
  // body can stop at the edge of a discovery's 1.2 m reach and press the key at nothing. Measured
  // 2026-12-10: the ruin tally's stand point is 1.0 m from the tally and the body stopped 0.41 m
  // short of the stand point, which put the tally 1.32 m away and the reach out of it.
  if (off > 0.25) {
    const closer = await walkPath([[tx, tz]], 8000);
    say(
      `  closer: at (${closer.x.toFixed(2)}, ${closer.z.toFixed(2)}), ${Math.hypot(closer.x - tx, closer.z - tz).toFixed(2)} m off`,
    );
  }
  let before = end.found;
  for (let i = 0; i < 4; i++) {
    if (low) await page.keyboard.down('ShiftLeft');
    await press('KeyE');
    if (low) await page.keyboard.up('ShiftLeft');
    const now = await state();
    if (now.found > before) {
      say(`  KeyE at ${name}${low ? ' (crouched)' : ''}: found ${now.found}, central ${now.central}, save ${now.save}`);
      before = now.found;
      break;
    }
    if (i === 3) say(`  KeyE at ${name}${low ? ' (crouched)' : ''}: found ${now.found}, central ${now.central}, save ${now.save}`);
  }
  const now = await state();
  say(`  standing at (${now.x.toFixed(2)}, ${now.z.toFixed(2)}), entity (${now.entity[0].toFixed(2)}, ${now.entity[1].toFixed(2)})`);
  // The way out is the way in, walked backwards: a nook the body entered is a nook a plan of its
  // own would route into the wall of, and the legs already walked are the route that works.
  const out = await walkPath(path.slice().reverse(), 90000);
  say(`  out of the nook: at (${out.x.toFixed(2)}, ${out.z.toFixed(2)})`);
}

const last = await state();
say(`end: found ${last.found}, central ${last.central}, save ${last.save} bytes, at (${last.x.toFixed(2)}, ${last.z.toFixed(2)})`);

// The save and the reload: the page keeps what the civilian changed, so a reload must show the same
// discoveries. The click is the real gesture the page needs again after a load.
await page.reload({ waitUntil: 'load' });
await page.waitForFunction(() => typeof window.__civPlay === 'function', { timeout: 30000 });
await page.evaluate(() => document.querySelector('#lock')?.classList.add('hidden'));
await page.mouse.click(640, 360);
await sleep(900);
const after = await state();
say(`reload: found ${last.found} -> ${after.found}, save ${last.save} -> ${after.save} bytes, central ${after.central}`);

// The entity is live, not a still: two reads two seconds apart, and how far it walked between them.
const e1 = (await state()).entity;
await sleep(2000);
const e2 = (await state()).entity;
say(
  `entity live: (${e1[0].toFixed(2)}, ${e1[1].toFixed(2)}) -> (${e2[0].toFixed(2)}, ${e2[1].toFixed(2)}), ${Math.hypot(e2[0] - e1[0], e2[1] - e1[1]).toFixed(2)} m in 2 s`,
);
await browser.close();
process.exit(after.central && after.found >= 4 ? 0 : 1);
