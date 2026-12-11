// Walk the ruined wing with real keys and report the cells the body covered and the edges it met.
//
// **Nothing here places the body.** One page load, a real W hold and the mouse to aim, from the
// spawn through the fallen opening at (0, 12) and across the ruin to the tally on the ramp at
// (4.2, 19.6). The cells are read from the path the body actually walked and the edges are read
// from attempts into them, not from a map kept beside the collision world: `__civSolid` is the
// core's own `civ_solid_at`, at chest and knee height.
//
// A tally route is not the whole ruin (`:1467`), so the walk covers the north-west bay, the
// partition gap, the south-west bay, the south wall and the ramp, and then probes eight edges.
//
// Usage:
//   CIV_URL=http://127.0.0.1:4173 node tools/probe-ruin.mjs
//   OUT=docs/evidence node tools/probe-ruin.mjs
//
// It writes docs/evidence/phase8-ruin-walk.json and ruinw-NN-*.png, and exits non-zero when a leg
// moved less than a metre or the tally was not reached.
import { chromium } from 'playwright';
import fs from 'node:fs';
import path from 'node:path';

const URL = process.env.CIV_URL || 'http://127.0.0.1:4173';
const OUT = process.env.OUT || 'docs/evidence';
fs.mkdirSync(OUT, { recursive: true });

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

const log = {
  url: URL,
  tool: 'tools/probe-ruin.mjs',
  spawn: null,
  legs: [],
  cells: null,
  edges: [],
  stuck: [],
  stills: [],
  errors,
  verdict: '',
};
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const play = () => page.evaluate(() => window.__civPlay());

await page.goto(URL + '/', { waitUntil: 'load' });
await page.waitForSelector('canvas', { timeout: 30000 });
await page.waitForFunction(() => typeof window.__civPlay === 'function', { timeout: 30000 });
// A fresh browser has no save; the body starts at the spawn. The lock overlay is hidden only so
// the mouse can reach the canvas; the click is the gesture the page needs to keep time.
await page.evaluate(() => document.querySelector('#lock')?.classList.add('hidden'));
await page.mouse.click(640, 360);
await sleep(700);
const spawn = await play();
log.spawn = { x: spawn.x, z: spawn.z, yaw: spawn.yaw, found: spawn.found };
if (Math.hypot(spawn.x, spawn.z - 9.5) > 0.6) {
  console.error('the body did not spawn at the intake hall: ' + spawn.x + ', ' + spawn.z);
  process.exit(2);
}

// ---- Aiming and walking, the page's own input ----------------------------------------------
const PER_PIXEL = -0.0022;
const wrap = (a) => {
  while (a > Math.PI) a -= 2 * Math.PI;
  while (a < -Math.PI) a += 2 * Math.PI;
  return a;
};
let pointerX = 640;
async function turn(delta) {
  if (Math.abs(delta) < 0.03) return;
  const px = Math.max(-300, Math.min(300, delta / PER_PIXEL));
  const steps = Math.max(1, Math.round(Math.abs(px) / 30));
  for (let i = 0; i < steps; i++) {
    pointerX += px / steps;
    await page.mouse.move(pointerX, 360);
    await sleep(8);
  }
}
/// Aim at a point until the body's own yaw is on it. One `turn` can never move more than 0.66 rad
/// (the pointer is clamped at 300 px a call), so the long turns are repeated; measured 2026-12-10,
/// a single call left a 90-degree aim 2.5 rad short and every edge attempt walked past its wall.
async function aimAt(x, z) {
  for (let i = 0; i < 12; i++) {
    const s = await play();
    const err = wrap(Math.atan2(x - s.x, z - s.z) - s.yaw);
    if (Math.abs(err) < 0.05) break;
    await turn(err);
    await sleep(40);
  }
  await sleep(60);
}
async function press(code, ms = 80) {
  await page.keyboard.down(code);
  await sleep(ms);
  await page.keyboard.up(code);
  await sleep(180);
}

const samples = [];
let lastSample = null;
function note(s) {
  if (!lastSample || Math.hypot(s.x - lastSample.x, s.z - lastSample.z) > 0.05) {
    samples.push([Number(s.x.toFixed(2)), Number(s.z.toFixed(2))]);
    lastSample = { x: s.x, z: s.z };
  }
}

/// Walk toward a point with the keys. The aim is refreshed from the body's own yaw, so a knock
/// off course is corrected by the same camera the player uses. A stall is reported only when the
/// body is not at a solid: a body against a wall is not stuck, it is at a wall.
async function walkTo(x, z, deadline = 30000, tol = 0.35) {
  const began = Date.now();
  let stillSince = null;
  let stalled = false;
  // Aim first and stop to turn: a 180-degree turn made while W is held walks the body the way it
  // was facing, and the north-wall attempt spent its stand against the partition instead.
  await aimAt(x, z);
  let walking = false;
  try {
    while (Date.now() - began < deadline) {
      const s = await play();
      note(s);
      const d = Math.hypot(s.x - x, s.z - z);
      if (d < tol) break;
      const err = wrap(Math.atan2(x - s.x, z - s.z) - s.yaw);
      if (Math.abs(err) > 0.10) {
        if (walking) {
          await page.keyboard.up('KeyW');
          walking = false;
        }
        await turn(err);
        await sleep(40);
        continue;
      }
      if (!walking) {
        await page.keyboard.down('KeyW');
        walking = true;
      }
      // **A stall is a body that holds W and does not move.** The nearest solid in the facing
      // direction says whether it is a wall (fine) or a body wedged on nothing (a fault).
      const ahead = await page.evaluate(
        ({ x, z, yaw }) => {
          for (const r of [0.5, 1.0, 1.5]) {
            if (window.__civSolid(x + Math.sin(yaw) * r, z + Math.cos(yaw) * r)) return r;
          }
          return 0;
        },
        { x: s.x, z: s.z, yaw: s.yaw },
      );
      if (stillSince === null) stillSince = { at: Date.now(), x: s.x, z: s.z, ahead };
      const moved = Math.hypot(s.x - stillSince.x, s.z - stillSince.z);
      const held = Date.now() - stillSince.at;
      if (held > 1500 && moved < 0.05 && ahead === 0 && !stalled) {
        stalled = true;
        log.stuck.push({
          at: [Number(s.x.toFixed(2)), Number(s.z.toFixed(2))],
          seconds: Number((held / 1000).toFixed(1)),
          why: 'W held, body moved under 0.05 m, no solid within 1.5 m ahead',
        });
        // A wedge on nothing is freed by one step back and a new aim, and the attempt is recorded.
        await page.keyboard.up('KeyW');
        walking = false;
        await press('KeyS', 400);
        await page.keyboard.down('KeyW');
        walking = true;
        stillSince = null;
      } else if (moved > 0.08) {
        stillSince = null;
      }
      await sleep(60);
    }
  } finally {
    if (walking) await page.keyboard.up('KeyW');
  }
  const s = await play();
  note(s);
  return s;
}

let stillNo = 0;
async function still(name) {
  stillNo += 1;
  const s = await play();
  const file = 'ruinw-' + String(stillNo).padStart(2, '0') + '-' + name + '.png';
  await page.screenshot({ path: path.join(OUT, file) });
  log.stills.push({
    file,
    at: [Number(s.x.toFixed(2)), Number(s.z.toFixed(2))],
    yaw: Number(s.yaw.toFixed(3)),
    found: s.found,
  });
  console.log('still ' + file + ' at (' + s.x.toFixed(2) + ', ' + s.z.toFixed(2) + ')');
  return s;
}

/// A leg with a still at its end. Every leg is walked; a leg that moved less than a metre is a
/// failed route and the tool exits non-zero.
async function leg(name, x, z, lookX, lookZ, deadline = 30000) {
  const a = await play();
  const b = await walkTo(x, z, deadline);
  const moved = Math.hypot(b.x - a.x, b.z - a.z);
  await aimAt(lookX, lookZ);
  const s = await still(name);
  log.legs.push({
    name,
    from: [Number(a.x.toFixed(2)), Number(a.z.toFixed(2))],
    to: [Number(b.x.toFixed(2)), Number(b.z.toFixed(2))],
    metres: Number(moved.toFixed(2)),
    off: Number(Math.hypot(b.x - x, b.z - z).toFixed(2)),
    reached: moved >= 1.0,
  });
  console.log(
    'leg ' + name + ': (' + a.x.toFixed(2) + ', ' + a.z.toFixed(2) + ') -> (' + b.x.toFixed(2) + ', ' + b.z.toFixed(2) + '), ' + moved.toFixed(2) + ' m',
  );
  return s;
}

// ---- The walk: the entrance, both bays, the south wall and the tally --------------------------
await leg('entrance', 0.0, 12.6, 0.0, 18.0, 20000);
await leg('west-bay', -4.5, 14.4, -4.5, 20.0, 20000);
await leg('partition-gap', -0.4, 17.4, -0.4, 22.0, 20000);
await leg('south-west', -4.6, 21.8, 4.0, 21.8, 25000);
await leg('south-wall', 1.6, 21.8, 4.2, 19.6, 20000);
// The tally is a discovery: walk to it, face the object itself, press E, and read the count.
// The whole leg is logged like the others, so a route that stops short is a failed leg and not a
// still that happens to be near the tally.
const tallyStart = await play();
const before = await play();
let tally = await walkTo(4.2, 19.6, 25000, 0.5);
if (Math.hypot(tally.x - 4.2, tally.z - 19.6) > 0.6) {
  tally = await walkTo(4.2, 19.6, 8000, 0.45);
}
await aimAt(4.02, 19.43);
for (let i = 0; i < 4; i++) {
  await press('KeyE');
  const now = await play();
  if (now.found > before.found) break;
  await aimAt(4.02, 19.43);
}
const tallyStill = await still('tally');
const after = await play();
const tallyMoved = Math.hypot(after.x - tallyStart.x, after.z - tallyStart.z);
log.legs.push({
  name: 'tally',
  from: [Number(tallyStart.x.toFixed(2)), Number(tallyStart.z.toFixed(2))],
  to: [Number(after.x.toFixed(2)), Number(after.z.toFixed(2))],
  metres: Number(tallyMoved.toFixed(2)),
  off: Number(Math.hypot(after.x - 4.2, after.z - 19.6).toFixed(2)),
  reached: tallyMoved >= 1.0,
});
log.tally = {
  at: [Number(after.x.toFixed(2)), Number(after.z.toFixed(2))],
  found_before: before.found,
  found_after: after.found,
  reached: Math.hypot(after.x - 4.2, after.z - 19.6) <= 1.5,
  taken: after.found > before.found,
};
console.log('tally at (' + after.x.toFixed(2) + ', ' + after.z.toFixed(2) + '), found ' + before.found + ' -> ' + after.found);

// ---- The edges -------------------------------------------------------------------------------
// Each attempt stands inside the ruin, aims at the edge and holds W for 900 ms. A body stopped
// short of the plane is blocked; a body that crossed the plane is a way through; a body that
// moved a little and did not cross is a place that catches the feet.
/// Stand a metre inside an edge and walk straight at it for 900 ms. `dir` is the way the body
/// faces, `side` is the side of the plane it starts on (+1 or -1), and `crossed` means the body
/// ended on the other side by more than 0.3 m. A body that stops at the plane is blocked; a body
/// that slides along it is `slid` and is reported as such, not called a way through.
async function edge(name, from, dir, plane, side, noteText, via) {
  for (const [vx, vz] of via || []) await walkTo(vx, vz, 20000, 0.5);
  await walkTo(from[0], from[1], 20000, 0.4);
  const a = await play();
  await aimAt(a.x + dir[0] * 2.0, a.z + dir[1] * 2.0);
  const startDist = plane.axis === 'z' ? (a.z - plane.at) * side : (a.x - plane.at) * side;
  await page.keyboard.down('KeyW');
  await sleep(900);
  await page.keyboard.up('KeyW');
  await sleep(200);
  const b = await play();
  const dx = b.x - a.x;
  const dz = b.z - a.z;
  const moved = Math.hypot(dx, dz);
  const endDist = plane.axis === 'z' ? (b.z - plane.at) * side : (b.x - plane.at) * side;
  const toward = dx * dir[0] + dz * dir[1];
  const lateral = Math.abs(dx * dir[1] - dz * dir[0]);
  let verdict;
  if (endDist < -0.3) verdict = 'walked-through';
  else if (moved < 0.15) verdict = 'stuck';
  else if (endDist < 0.9) verdict = 'blocked';
  else if (lateral > 0.5) verdict = 'slid';
  else verdict = 'moved-without-crossing';
  log.edges.push({
    name,
    note: noteText,
    from: [Number(a.x.toFixed(2)), Number(a.z.toFixed(2))],
    to: [Number(b.x.toFixed(2)), Number(b.z.toFixed(2))],
    start_dist: Number(startDist.toFixed(2)),
    end_dist: Number(endDist.toFixed(2)),
    moved: Number(moved.toFixed(3)),
    toward: Number(toward.toFixed(3)),
    lateral: Number(lateral.toFixed(3)),
    plane,
    verdict,
  });
  console.log(
    'edge ' + name + ': ' + verdict + ', moved ' + moved.toFixed(2) + ' m (toward ' + toward.toFixed(2) + ', lateral ' + lateral.toFixed(2) + '), end ' + endDist.toFixed(2) + ' m from the plane',
  );
}

// The tally is at the south-east; the attempts go round the room from there, so a body that has to
// cross the partition uses the gap and not a wall. Every wall's midpoint is tried, plus the fallen
// entrance, the partition and its gap, and the ramp from below.
await edge('east-wall', [4.4, 17.4], [1, 0], { axis: 'x', at: 6.0 }, -1, 'the east wall south of the partition');
await edge('ramp-foot', [4.2, 18.4], [0, 1], { axis: 'z', at: 19.0 }, -1, 'the tally ramp from below: the 0.25 m first step');
await edge('south-wall', [0.6, 21.6], [0, 1], { axis: 'z', at: 23.0 }, -1, 'the south wall');
await edge('west-wall', [-4.4, 20.0], [-1, 0], { axis: 'x', at: -6.0 }, 1, 'the west wall south of the partition');
await edge('partition-west', [-3.6, 17.4], [0, -1], { axis: 'z', at: 16.1 }, 1, 'the fallen partition slab, south face, west of the gap');
await edge('partition-gap', [-0.4, 15.4], [0, 1], { axis: 'z', at: 16.1 }, -1, 'the gap in the partition, walked south', [[-0.4, 14.8]]);
// The two north attempts start in the south bay, so they walk the gap first: a body that cannot
// reach its stand is a failed attempt, not a wall.
await edge('north-wall-west', [-3.6, 13.2], [0, -1], { axis: 'z', at: 12.0 }, 1, 'the north wall, west of the fallen opening', [[-0.4, 14.8]]);
await edge('north-opening', [0.0, 13.2], [0, -1], { axis: 'z', at: 12.0 }, 1, 'the fallen opening to the intake hall: the way in', [[-0.4, 14.8]]);

// ---- The cells -------------------------------------------------------------------------------
// A 0.5 m grid over the ruin. A cell is walkable when its centre is not solid; a cell is visited
// when the walked path came within 0.6 m of its centre. The map is written with `#` for solid,
// `.` for walkable and unvisited, and `o` for walkable and visited.
const CELL = 0.5;
const X0 = -6, X1 = 6, Z0 = 12, Z1 = 23;
const nx = Math.round((X1 - X0) / CELL);
const nz = Math.round((Z1 - Z0) / CELL);
const solid = [];
for (let ix = 0; ix < nx; ix++) {
  const row = [];
  for (let iz = 0; iz < nz; iz++) {
    const x = X0 + (ix + 0.5) * CELL;
    const z = Z0 + (iz + 0.5) * CELL;
    row.push((await page.evaluate(([x, z]) => (window.__civSolid(x, z) ? 1 : 0), [x, z])) === 1);
  }
  solid.push(row);
}
const visited = new Set();
const cellAt = (x, z) => [Math.floor((x - X0) / CELL), Math.floor((z - Z0) / CELL)];
for (const [x, z] of samples) {
  const [cix, ciz] = cellAt(x, z);
  for (let ix = Math.max(0, cix - 2); ix <= Math.min(nx - 1, cix + 2); ix++) {
    for (let iz = Math.max(0, ciz - 2); iz <= Math.min(nz - 1, ciz + 2); iz++) {
      if (solid[ix][iz]) continue;
      const cx = X0 + (ix + 0.5) * CELL;
      const cz = Z0 + (iz + 0.5) * CELL;
      if (Math.hypot(cx - x, cz - z) <= 0.6) visited.add(ix + ',' + iz);
    }
  }
}
let walkable = 0;
const map = [];
const visitedList = [];
for (let iz = 0; iz < nz; iz++) {
  let line = '';
  for (let ix = 0; ix < nx; ix++) {
    if (solid[ix][iz]) line += '#';
    else {
      walkable += 1;
      if (visited.has(ix + ',' + iz)) {
        line += 'o';
        visitedList.push([Number((X0 + (ix + 0.5) * CELL).toFixed(2)), Number((Z0 + (iz + 0.5) * CELL).toFixed(2))]);
      } else line += '.';
    }
  }
  map.push(line);
}
log.cells = {
  step: CELL,
  bounds: { x: [X0, X1], z: [Z0, Z1] },
  walkable,
  walked: visited.size,
  visited: visitedList,
  map,
  samples: samples.length,
};
console.log('cells walked ' + visited.size + ' / walkable ' + walkable + ' over ' + samples.length + ' path samples');

// ---- The verdict ------------------------------------------------------------------------------
log.errors = errors;
const failedLegs = log.legs.filter((l) => !l.reached);
const through = log.edges.filter((e) => e.verdict === 'walked-through' && !/opening|gap|ramp/.test(e.name));
const slid = log.edges.filter((e) => e.verdict === 'slid');
log.verdict =
  (failedLegs.length ? 'a leg moved under a metre (' + failedLegs.map((l) => l.name).join(', ') + '); ' : '') +
  (log.tally.reached ? 'the tally was reached at ' + log.tally.at.join(', ') + ' and ' + (log.tally.taken ? 'taken' : 'not taken') + '; ' : 'the tally was not reached; ') +
  (through.length ? 'an edge crossed a wall: ' + through.map((e) => e.name).join(', ') + '; ' : 'no attempt crossed a wall; ') +
  (log.stuck.length ? log.stuck.length + ' stuck spot(s); ' : 'no stuck spot; ') +
  (errors.length ? 'page errors: ' + errors.length : 'no page errors');
fs.writeFileSync(path.join(OUT, 'phase8-ruin-walk.json'), JSON.stringify(log, null, 2) + '\n');
console.log(log.verdict);
await browser.close();
process.exit(failedLegs.length === 0 && log.tally.reached ? 0 : 1);
