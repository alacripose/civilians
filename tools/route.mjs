// One continuous walk through the facility, still by still, from the intake hall entrance to the
// ruin tally.
//
// **Nothing here places the body.** One page load, real key holds, the mouse to aim, `KeyE` at a
// door: a still in this series is a frame of the same run that took the one before it, so a reader
// can read the whole route without a jump. The route is planned on the page's own collision world
// (`__civSolid`, the core's `civ_solid_at`), the same way `tools/play.mjs` plans it.
//
// The planner below is the second copy of `tools/play.mjs`'s: that file owns the playthrough and the
// four discoveries, this one owns a framed series. A third copy is the rule of three and wants a
// shared module, not a fourth.
//
// **The pit is a trap, and this tool says so instead of hiding it.** The pump house's sump is a
// 3.4 m drop with the ladder in the middle of a 6 m hole (`level.rs:455` hole `-24..-18, -12..-6`,
// `level.rs:471` ladder `-21.2..-20.0, -9.8..-8.6`). A body that falls in climbs the rungs with W,
// reaches the top at `y = 0` with no floor within 2 m, and `motion.rs:502` ends the climb the moment
// the wish has a horizontal part (`feet < top - 0.02 || !horizontal`). Every step off the top is a
// fall back in. The save holds the body's feet (`save.rs:73`), so a reload returns the body to the
// sump as well. Measured 2026-12-10: after the fall the body stood at (-17.58, -8.98) and an 8.58 m
// plan could not leave it. So the series runs to the tally in one take, and the pit is its own take
// at the end, with the facility reset and every metre of that take walked too.
//
// Usage:
//   CIV_URL=https://alacripose.github.io/civilians node tools/route.mjs
//   OUT=docs/evidence ROUTE_PIT=0 node tools/route.mjs      # skip the pit take
//
// It writes route-NN-<name>.png per stop and route.json, and exits non-zero when a leg moved less
// than a metre or the tally was not reached.
import { chromium } from 'playwright';
import fs from 'node:fs';
import path from 'node:path';

const URL = process.env.CIV_URL || 'http://127.0.0.1:4173';
const OUT = process.env.OUT || 'docs/evidence';
const STILLS = process.env.ROUTE_STILLS === '0' ? false : true;
const TRY_PIT = process.env.ROUTE_PIT === '0' ? false : true;

fs.mkdirSync(OUT, { recursive: true });

// The door boxes the core prints in `the_complex_doors_and_discoveries_by_number`. A leaf is
// passable once the body opens it, and the driver presses the key when the page says it stands at
// one; the boxes are only here so a plan may cross a leaf it is about to open.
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

const browser = await chromium.launch({
  channel: 'msedge',
  headless: true,
  args: ['--use-angle=d3d11', '--enable-gpu', '--ignore-gpu-blocklist', '--hide-scrollbars'],
});
const page = await browser.newPage({ viewport: { width: 1280, height: 720 }, deviceScaleFactor: 1 });
const errors = [];
page.on('pageerror', (e) => errors.push(String(e)));
page.on('console', (m) => {
  if (m.type() === 'error') errors.push(m.text());
});

const log = { url: URL, out: OUT, stops: [], legs: [], takes: [], errors };
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const state = () => page.evaluate(() => window.__civPlay());

/// Load the page. `fresh` drops the save first: the save carries the body's feet, so a body that
/// fell into the sump comes back into the sump.
async function load(fresh = false) {
  await page.goto(URL + '/', { waitUntil: 'load' });
  await page.waitForSelector('canvas', { timeout: 30000 });
  await page.waitForFunction(() => typeof window.__civPlay === 'function', { timeout: 30000 });
  if (fresh) {
    await page.evaluate(() => localStorage.clear());
    await page.goto(URL + '/', { waitUntil: 'load' });
    await page.waitForFunction(() => typeof window.__civPlay === 'function', { timeout: 30000 });
  }
  await page.evaluate(() => document.querySelector('#lock')?.classList.add('hidden'));
  await page.mouse.click(640, 360);
  await sleep(700);
}

await load();
const start = await state();
log.spawn = { x: start.x, z: start.z, yaw: start.yaw, found: start.found, save: start.save };

// ---- The collision world the route is planned on -------------------------------------------
const STEP = 0.3;
const X0 = -24, X1 = 46, Z0 = -24, Z1 = 26;
let world;
async function grid() {
  const g = await page.evaluate(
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
  world = { nx: g.nx, nz: g.nz, solid: Uint8Array.from(g.solid) };
  log.cells = { nx: g.nx, nz: g.nz, step: STEP, solid: world.solid.reduce((a, b) => a + b, 0) };
}
await grid();

const cell = (ix, iz) => world.solid[ix * world.nz + iz] === 1;
const toCell = (x, z) => [Math.floor((x - X0) / STEP), Math.floor((z - Z0) / STEP)];
const toWorld = (ix, iz) => [X0 + (ix + 0.5) * STEP, Z0 + (iz + 0.5) * STEP];

function freeNear(ix, iz) {
  for (let r = 0; r <= 3; r++) {
    for (let dx = -r; dx <= r; dx++) {
      for (let dz = -r; dz <= r; dz++) {
        const a = ix + dx, b = iz + dz;
        if (a >= 0 && b >= 0 && a < world.nx && b < world.nz && !cell(a, b)) return [a, b];
      }
    }
  }
  return null;
}

function astar(from, to) {
  const a = freeNear(...toCell(from[0], from[1])) || toCell(from[0], from[1]);
  const b = freeNear(...toCell(to[0], to[1])) || toCell(to[0], to[1]);
  const begin = a[0] * world.nz + a[1];
  const goal = b[0] * world.nz + b[1];
  const open = new Map([[begin, 0]]);
  const came = new Map();
  const g = new Map([[begin, 0]]);
  const h = (i) => {
    const ix = Math.floor(i / world.nz), iz = i % world.nz;
    return Math.hypot(ix - b[0], iz - b[1]);
  };
  const seen = new Set();
  while (open.size) {
    let best = null, bestF = Infinity;
    for (const [i, f] of open) if (f < bestF) { bestF = f; best = i; }
    open.delete(best);
    if (best === goal) {
      const out = [];
      let i = best;
      while (i !== undefined) {
        const ix = Math.floor(i / world.nz), iz = i % world.nz;
        out.push(toWorld(ix, iz));
        i = came.get(i);
      }
      return out.reverse();
    }
    if (seen.has(best)) continue;
    seen.add(best);
    const ix = Math.floor(best / world.nz), iz = best % world.nz;
    for (let dx = -1; dx <= 1; dx++) {
      for (let dz = -1; dz <= 1; dz++) {
        if (!dx && !dz) continue;
        const jx = ix + dx, jz = iz + dz;
        if (jx < 0 || jz < 0 || jx >= world.nx || jz >= world.nz || cell(jx, jz)) continue;
        if (dx && dz && (cell(ix + dx, iz) || cell(ix, iz + dz))) continue;
        const j = jx * world.nz + jz;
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

// ---- Looking and walking --------------------------------------------------------------------
const PER_PIXEL = -0.0022;
const wrap = (a) => {
  while (a > Math.PI) a -= 2 * Math.PI;
  while (a < -Math.PI) a += 2 * Math.PI;
  return a;
};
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

/// The pitch is the pointer's vertical travel and the page reports none, so it is moved by the same
/// rate the turn uses, one absolute step from level at a time.
let pitch = 0;
async function setPitch(target) {
  const dy = -(target - pitch) / 0.0022;
  if (Math.abs(dy) < 2) return;
  await page.mouse.move(pointerX, 360 + dy);
  await sleep(100);
  await page.mouse.move(pointerX, 360);
  pitch = target;
}

async function press(code, ms = 80) {
  await page.keyboard.down(code);
  await sleep(ms);
  await page.keyboard.up(code);
  await sleep(150);
}

async function unstick(n) {
  await page.keyboard.up('KeyW');
  await page.keyboard.down('KeyS');
  await sleep(600 + (n % 2) * 250);
  await page.keyboard.up('KeyS');
  await sleep(250);
}

/// The door box the body stands at, by geometry, for when the page's own `near` says -1: the reach
/// is measured from the body to the leaf, and a body pressed against a frame can be inside the
/// opening and out of that reach. Measured 2026-12-10: the foundry's west door held the return leg
/// at x 27.58 with the leaf shut and `near` -1.
function doorAt(x, z) {
  let best = -1;
  let bestD = 1.8;
  DOORS.forEach(([x0, x1, z0, z1], i) => {
    const d = Math.hypot(x - (x0 + x1) / 2, z - (z0 + z1) / 2);
    if (d < bestD) {
      bestD = d;
      best = i;
    }
  });
  return best;
}

/// Walk a planned path with the keys, opening a leaf at the body's hand. The door rule is
/// `tools/play.mjs`'s: only a leaf that is not already out of the way takes the key.
async function walkPath(plan, deadlineMs = 200000) {
  const began = Date.now();
  let i = 0;
  let last = await state();
  let still = 0;
  let walking = false;
  let wedges = 0;
  let aimSince = Date.now();
  while (Date.now() - began < deadlineMs) {
    const now = await state();
    let aim = plan[Math.min(plan.length - 1, i)];
    // The centring is the page's own `near` only: a body that has just walked through a leaf is
    // still within a metre of it, and aiming back at its centre turns the walk round.
    const door = now.near >= 0 ? now.near : doorAt(now.x, now.z);
    if (now.near >= 0 && Date.now() - aimSince > 2500) {
      const [x0, x1, z0, z1] = DOORS[now.near];
      const cx = (x0 + x1) / 2;
      const cz = (z0 + z1) / 2;
      const acrossZ = x1 - x0 < z1 - z0;
      const off = acrossZ ? now.z - cz : now.x - cx;
      if (Math.abs(off) > 0.2) aim = acrossZ ? [now.x, cz] : [cx, now.z];
    }
    if (Math.hypot(now.x - aim[0], now.z - aim[1]) < 0.34) {
      if (i >= plan.length - 1) break;
      i = Math.min(plan.length - 1, i + 1);
      aimSince = Date.now();
      continue;
    }
    // **Every shut leaf at the body's hand, not just the one the page calls nearest.** The pump
    // house door is two leaves 0.3 m apart: the core reported leaf 2 (already open) while the body
    // stood flush against leaf 3 and could not pass. Measured 2026-12-10: the body held at x -7.48,
    // which is exactly leaf 3's west face minus the body's radius. A key press toggles the core's
    // nearest leaf, so the leaves are opened one press at a time until none at the hand is shut.
    if (door >= 0) {
      const shut = () =>
        DOORS.map((_, i) => i).filter(
          (i) =>
            Math.hypot(now.x - (DOORS[i][0] + DOORS[i][1]) / 2, now.z - (DOORS[i][2] + DOORS[i][3]) / 2) < 1.9 &&
            ((now.doors[i] ?? 0) < 0.95),
        );
      // The key only reaches a leaf the core says is in reach (1.2 m). A body a little short of
      // the leaf walks closer instead of pressing at the wall for a whole deadline.
      const nearest = Math.min(
        ...DOORS.map((d) => Math.hypot(now.x - (d[0] + d[1]) / 2, now.z - (d[2] + d[3]) / 2)),
      );
      const left = shut();
      // **The key only reaches the leaf the core calls nearest.** Pressing it while that leaf is
      // already open shuts it: measured 2026-12-10, the pump house's two leaves 0.3 m apart held
      // the body on the west side for a whole deadline because every press toggled the open leaf.
      // One press at a shut nearest leaf, then the loop looks again; a shut leaf that is not the
      // nearest is walked to, so the core's own reach picks it.
      if (left.length && now.near >= 0 && (now.doors[now.near] ?? 0) < 0.5) {
        if (walking) {
          await page.keyboard.up('KeyW');
          walking = false;
        }
        await press('KeyE');
        await sleep(350);
        aimSince = Date.now();
        continue;
      }
      if (left.length && now.near >= 0 && (now.doors[now.near] ?? 0) >= 0.5) {
        // The nearest leaf is open and another leaf at the hand is shut: walk at the shut one
        // until the core's nearest is that leaf, and do not press the open one.
        let pick = left[0];
        let pickD = Infinity;
        for (const i of left) {
          const [x0, x1, z0, z1] = DOORS[i];
          const d = Math.hypot(now.x - (x0 + x1) / 2, now.z - (z0 + z1) / 2);
          if (d < pickD) {
            pickD = d;
            pick = i;
          }
        }
        const [x0, x1, z0, z1] = DOORS[pick];
        aim = [(x0 + x1) / 2, (z0 + z1) / 2];
      }
    }
    const error = wrap(want(now.x, now.z, aim[0], aim[1]) - now.yaw);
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
      i = Math.min(plan.length - 1, i + 6);
      aimSince = Date.now();
    }
    if (Math.hypot(now.x - last.x, now.z - last.z) < 0.02) {
      still++;
      if (still === 15 && wedges < 8) {
        wedges += 1;
        walking = false;
        // A machine walks the same floor, so a body held up by one is held up for a moment: every
        // other stall is a wait, and the others are a step back and a new aim.
        if (wedges % 2 === 0) await sleep(1400);
        else await unstick(wedges);
        still = 0;
        aimSince = Date.now();
      }
      if (still > 60) {
        i = Math.min(plan.length - 1, i + 6);
        still = 0;
      }
    } else still = 0;
    last = now;
    await sleep(50);
  }
  if (walking) await page.keyboard.up('KeyW');
  return state();
}

let stopNo = 0;
const files = [];
async function still(name, note) {
  stopNo += 1;
  const now = await state();
  const file = 'route-' + String(stopNo).padStart(2, '0') + '-' + name + '.png';
  if (STILLS) await page.screenshot({ path: path.join(OUT, file) });
  files.push(file);
  const entry = {
    stop: stopNo,
    name,
    note: note ?? '',
    file,
    x: Number(now.x.toFixed(2)),
    z: Number(now.z.toFixed(2)),
    yaw: Number(now.yaw.toFixed(3)),
    found: now.found,
    central: now.central,
    save: now.save,
  };
  log.stops.push(entry);
  console.log(
    String(stopNo).padStart(2, '0') + ' ' + name.padEnd(18) + ' (' + entry.x.toFixed(2) + ', ' + entry.z.toFixed(2) + ') yaw ' + entry.yaw.toFixed(2) + ' found ' + entry.found + ' -> ' + file,
  );
  return now;
}

/// Walk the waypoints and then the stop point. No still: a still is taken where the series names
/// one.
async function goTo(name, vias, tx, tz, deadline = 120000) {
  for (const [vx, vz] of vias) {
    const here = await state();
    let plan = astar([here.x, here.z], [vx, vz]);
    if (!plan) {
      log.legs.push({ name, target: [vx, vz], reached: false, why: 'no route' });
      continue;
    }
    let got = await walkPath(plan, deadline);
    if (Math.hypot(got.x - vx, got.z - vz) > 1.2) {
      const again = astar([got.x, got.z], [vx, vz]);
      if (again) got = await walkPath(again, 60000);
    }
    const off = Math.hypot(got.x - vx, got.z - vz);
    log.legs.push({
      name,
      target: [vx, vz],
      at: [Number(got.x.toFixed(2)), Number(got.z.toFixed(2))],
      off: Number(off.toFixed(2)),
      reached: off <= 1.2,
    });
    console.log('   via (' + vx.toFixed(2) + ', ' + vz.toFixed(2) + ') -> (' + got.x.toFixed(2) + ', ' + got.z.toFixed(2) + '), ' + off.toFixed(2) + ' m off');
  }
  if (tx === undefined) return state();
  const here = await state();
  const plan = astar([here.x, here.z], [tx, tz]);
  if (!plan) {
    log.legs.push({ name: name + ' (stop)', target: [tx, tz], reached: false, why: 'no route' });
    return state();
  }
  let got = await walkPath(plan, deadline);
  if (Math.hypot(got.x - tx, got.z - tz) > 1.0) {
    const again = astar([got.x, got.z], [tx, tz]);
    if (again) got = await walkPath(again, 45000);
  }
  const off = Math.hypot(got.x - tx, got.z - tz);
  log.legs.push({
    name: name + ' (stop)',
    target: [tx, tz],
    at: [Number(got.x.toFixed(2)), Number(got.z.toFixed(2))],
    off: Number(off.toFixed(2)),
    reached: off <= 1.0,
  });
  console.log('   stop (' + tx.toFixed(2) + ', ' + tz.toFixed(2) + ') -> (' + got.x.toFixed(2) + ', ' + got.z.toFixed(2) + '), ' + off.toFixed(2) + ' m off');
  return state();
}

/// A leg with a still at its end: the series' unit.
async function leg(name, vias, tx, tz, note) {
  const a = await state();
  await goTo(name, vias, tx, tz);
  const b = await state();
  const moved = Math.hypot(b.x - a.x, b.z - a.z);
  const stop = await still(name, note);
  log.legs.push({
    name: name + ' (leg)',
    from: [Number(a.x.toFixed(2)), Number(a.z.toFixed(2))],
    to: [Number(stop.x.toFixed(2)), Number(stop.z.toFixed(2))],
    metres: Number(moved.toFixed(2)),
    reached: moved >= 1.0,
  });
  return stop;
}

// ---- The series: the entrance to the tally, in one take --------------------------------------
await still('intake-hall', 'the entrance, before a key: the hall, its lamp and the corridor door');

await leg('corridor', [[0.0, 5.2]], 0.0, -0.5, 'the corridor, seen from the door the body just opened');
await leg('machine-hall', [[0.0, -9.0]], 0.0, -9.0, 'the machine hall, its machines at work');
// The pump house is not on the line to the tally: it is a side district behind its own door, and
// its two leaves held this walker twice. It has its own deployed stills (`p8d-42`, `p8d-50`); the
// series stays one continuous walk from the entrance to the tally, through the hall and the
// foundry, which is the route the order asks for.
await leg('foundry', [
  [0.0, -9.0], [6.2, -12.0], [8.4, -12.0], [12.6, -12.0],
  [14.6, -11.2], [16.8, -8.6], [19.4, -8.0], [20.2, -8.0], [22.5, -8.0], [26.4, -8.0], [28.5, -8.0],
], 33.0, -7.0, 'the foundry, the far end of the walk');

await leg('hall-return', [
  [28.5, -8.0], [26.4, -8.0], [22.5, -8.0], [20.2, -8.0], [19.4, -8.0], [16.8, -8.6], [14.6, -11.2],
  [12.6, -12.0], [8.4, -12.0], [6.2, -12.0], [0.0, -9.0], [0.0, -3.0], [0.0, 3.0], [0.0, 8.0],
], 0.0, 8.0, 'the intake hall again, from the west door');

await leg('ruin', [[0.0, 11.6], [0.0, 14.5]], 0.0, 16.5, 'the ruined wing, through its fallen opening');

const before = await state();
const stand = await leg('tally', [[1.5, 17.5], [3.0, 19.0]], 4.2, 19.6, 'the tally on the rubble ramp');
if (Math.hypot(stand.x - 4.2, stand.z - 19.6) > 0.25) {
  await walkPath([[4.2, 19.6]], 8000);
}
for (let i = 0; i < 4; i++) {
  await press('KeyE');
  const now = await state();
  if (now.found > before.found) break;
}
await still('tally-taken', 'the tally taken at the top of the ramp');
const end = await state();
log.end = {
  x: Number(end.x.toFixed(2)),
  z: Number(end.z.toFixed(2)),
  found: end.found,
  central: end.central,
  save: end.save,
  tally_reached: Math.hypot(end.x - 4.2, end.z - 19.6) <= 1.5 && end.found > before.found,
};

// ---- The pit take: the sump, and the way out that is not there ------------------------------
// A second load, because the save carries the body's feet and a trapped body loads back into the
// sump. Everything in this take is walked as well: hall, corridor, machine hall, pump house, and
// then west over the shaft hole.
if (TRY_PIT) {
  await load(true);
  await grid();
  await goTo('pit-walk', [[0.0, 5.2], [0.0, -9.0], [-9.0, -9.0], [-16.5, -9.0], [-17.0, -9.0]], -17.0, -9.0, 90000);
  const edge = await state();
  await turn(wrap(want(edge.x, edge.z, -20.6, -9.2) - edge.yaw));
  await page.keyboard.down('KeyW');
  await sleep(1800);
  await page.keyboard.up('KeyW');
  await sleep(500);
  const inPit = await state();
  // Look up the shaft from the sump floor: the still shows the ladder and the hole above it.
  await turn(wrap(want(inPit.x, inPit.z, -21.0, -9.2) - inPit.yaw));
  await setPitch(-0.5);
  const pitStill = await still('pit', 'the sump, down the pump house shaft: the ladder and the hole above, from the floor of the pit');
  await setPitch(0.0);
  log.pit = {
    edge: [Number(edge.x.toFixed(2)), Number(edge.z.toFixed(2))],
    inside: [Number(inPit.x.toFixed(2)), Number(inPit.z.toFixed(2))],
    walked_in: Number(Math.hypot(inPit.x - edge.x, inPit.z - edge.z).toFixed(2)),
    file: pitStill.file,
  };
  // The way out: onto the ladder, then up in short holds. W on a ladder is up, and at the top the
  // climb ends the moment the wish has a horizontal part (`motion.rs:502`).
  const here = await state();
  await turn(wrap(want(here.x, here.z, -20.6, -9.2) - here.yaw));
  for (let i = 0; i < 3; i++) {
    await page.keyboard.down('KeyW');
    await sleep(900);
    await page.keyboard.up('KeyW');
    await sleep(250);
  }
  const climbed = await state();
  const out = await goTo('pit-exit', [[-15.5, -9.0]], -15.5, -9.0, 25000);
  const escaped = Math.hypot(out.x + 15.5, out.z + 9.0) <= 2.0;
  log.pit.climbed_to = [Number(climbed.x.toFixed(2)), Number(climbed.z.toFixed(2))];
  log.pit.after_the_rungs = [Number(out.x.toFixed(2)), Number(out.z.toFixed(2))];
  log.pit.escaped = escaped;
  console.log('   pit: in at (' + inPit.x.toFixed(2) + ', ' + inPit.z.toFixed(2) + '), out ' + (escaped ? 'yes' : 'no') + ' at (' + out.x.toFixed(2) + ', ' + out.z.toFixed(2) + ')');
  if (!escaped) {
    log.takes.push({
      take: 'pit',
      why: 'the sump is a trap: the ladder top has no floor within 2 m and the climb ends when the wish has a horizontal part (motion.rs:502); the save carries the feet (save.rs:73), so a reload returns the body to the sump',
      recorded: 'the still is taken from inside the sump; the escape is attempted and reported',
    });
  }
}

log.files = files;
log.errors = errors;
fs.writeFileSync(path.join(OUT, 'route.json'), JSON.stringify(log, null, 2) + '\n');
console.log(JSON.stringify(log.end));
await browser.close();

const short = log.legs.filter((l) => l.reached === false);
if (short.length) {
  console.error('legs that did not arrive: ' + short.map((l) => l.name).join(', '));
  process.exit(1);
}
process.exit(log.end.tally_reached ? 0 : 1);
