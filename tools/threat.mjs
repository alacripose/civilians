// The threat balance, measured on the page with real keys.
//
// `:1471` threat balance asks for numbers, not an impression: the sight range, the time from the
// first sighting to the catch, the distance of the catch, the distance at which a lit body is safe,
// and what the player can do about it — move, hide, or take the light away (`:334`, `:338`). This
// tool runs one page per take, walks the player with the keys, and reads the core's own values
// through `__civThreat`. The player is never placed; the entity is placed at a start point for a
// take and the evidence says so, because the walk that follows is the core's.
//
// Usage:
//   CIV_URL=http://127.0.0.1:4173 node tools/threat.mjs
//   OUT=docs/evidence node tools/threat.mjs
//
// It writes docs/evidence/phase8-threat-balance.json and threat-caught.png, and exits non-zero
// when a take did not produce the state it measures.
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
  tool: 'tools/threat.mjs',
  takes: {},
  rows: [],
  stills: [],
  errors,
  verdict: '',
};
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const play = () => page.evaluate(() => window.__civPlay());
const threat = () => page.evaluate(() => window.__civThreat());
const lamps = () => page.evaluate(() => (window.__civLamps ? window.__civLamps() : []));

async function loadFresh() {
  await page.goto(URL + '/', { waitUntil: 'load' });
  await page.waitForFunction(
    () => typeof window.__civPlay === 'function' && typeof window.__civThreat === 'function',
    { timeout: 30000 },
  );
  // A fresh save: the previous take's switch or find is not this take's.
  await page.evaluate(() => localStorage.clear());
  await page.goto(URL + '/', { waitUntil: 'load' });
  await page.waitForFunction(() => typeof window.__civThreat === 'function', { timeout: 30000 });
  await page.evaluate(() => document.querySelector('#lock')?.classList.add('hidden'));
  await page.mouse.click(640, 360);
  await sleep(700);
}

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
async function aimAt(x, z) {
  const s = await play();
  await turn(wrap(Math.atan2(x - s.x, z - s.z) - s.yaw));
  await sleep(80);
}
async function press(code, ms = 80) {
  await page.keyboard.down(code);
  await sleep(ms);
  await page.keyboard.up(code);
  await sleep(180);
}

/// Walk with the keys, opening a shut leaf at the hand. **Aim first, then walk:** a body that holds
/// W while it turns walks the way it was facing, and a 76-degree turn at the spawn took it through
/// the corridor door instead of across the hall. The route stops the walk to aim for the same
/// reason; this is that rule, and the key only turns a leaf that is not already out of the way.
async function walkTo(x, z, deadline = 30000, tol = 0.4) {
  const began = Date.now();
  await aimAt(x, z);
  let walking = false;
  try {
    while (Date.now() - began < deadline) {
      const s = await play();
      const d = Math.hypot(s.x - x, s.z - z);
      if (d < tol) break;
      if (s.near >= 0 && (s.doors[s.near] ?? 0) < 0.5) {
        if (walking) {
          await page.keyboard.up('KeyW');
          walking = false;
        }
        await press('KeyE');
        await sleep(500);
        continue;
      }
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
      await sleep(50);
    }
  } finally {
    if (walking) await page.keyboard.up('KeyW');
  }
  return play();
}

/// Walk west into the service stub with the crouch held. It is a straight 1.6 m through a 1.3 m
/// hatch, so the aim is set once and the keys are held: the walking loop's repeated aim is what a
/// long turn needs, and a short straight entry does not. The last metre is the pose: the body keeps
/// Shift down and the world decides whether it fits.
async function crouchTo(x, z, deadline = 6000) {
  await aimAt(x, z);
  await page.keyboard.down('ShiftLeft');
  await page.keyboard.down('KeyW');
  const began = Date.now();
  let s = await play();
  try {
    while (Date.now() - began < deadline) {
      s = await play();
      if (Math.hypot(s.x - x, s.z - z) < 0.35) break;
      await sleep(80);
    }
  } finally {
    await page.keyboard.up('KeyW');
    await page.keyboard.up('ShiftLeft');
    await sleep(200);
  }
  return play();
}

async function startSampler() {
  await page.evaluate(() => {
    window.__threatLog = [];
    window.__threatSampler = setInterval(() => {
      const t = window.__civThreat();
      window.__threatLog.push({ t: performance.now(), ...t });
    }, 25);
  });
}
async function stopSampler() {
  return page.evaluate(() => {
    clearInterval(window.__threatSampler);
    return window.__threatLog;
  });
}

// ---- Take 1: the sight, the catch, the safe distance and the outrun -----------------------------
// The player walks to the machine hall from the spawn, through the two corridor doors, with the
// entity left where the level put it. It is then placed at the hall's south end and sent at the
// player: the sight line is the hall's own length, the lamp over the west machines lights the
// player, and the chase is the core's.
await loadFresh();
let s = await play();
log.spawn = { x: s.x, z: s.z, yaw: s.yaw, found: s.found };
await walkTo(0.0, 5.0, 20000);
await walkTo(0.0, -4.9, 25000);
const stand = await play();
console.log('player in the machine hall at (' + stand.x.toFixed(2) + ', ' + stand.z.toFixed(2) + ')');
await aimAt(0.0, -15.0);
await page.evaluate(() => {
  window.__civEntityPlace(0.0, -15.0);
  const p = window.__civPlay();
  window.__civEntityGo(p.x, p.z);
});
await startSampler();
const seenFirst = await (async () => {
  for (let i = 0; i < 400; i++) {
    const t = await threat();
    if (t.seen) return t;
    await sleep(25);
  }
  return null;
})();
if (!seenFirst) {
  log.takes.sight = { error: 'the entity never saw the player in 10 s' };
} else {
  console.log('first seen at ' + seenFirst.gap.toFixed(2) + ' m');
  // Stand still: the entity walks the gap down. The caught state is the core's.
  let caught = null;
  for (let i = 0; i < 600; i++) {
    const t = await threat();
    if (t.caught) {
      caught = t;
      break;
    }
    await sleep(25);
  }
  const overlay = await page.evaluate(() => document.body.className);
  if (caught) {
    await page.screenshot({ path: path.join(OUT, 'threat-caught.png') });
    log.stills.push({ file: 'threat-caught.png', note: 'the frame at the catch: the body at arm\'s length and the page\'s caught edge' });
    console.log('caught at ' + caught.gap.toFixed(2) + ' m');
  } else {
    console.log('the entity never caught the standing player in 15 s');
  }
  const samples = await stopSampler();
  const firstSeen = samples.find((p) => p.seen);
  const beforeSeen = samples[Math.max(0, samples.indexOf(firstSeen) - 1)];
  const firstCaught = samples.find((p, i) => i > samples.indexOf(firstSeen) && p.caught);
  // The outrun: the player holds S with the camera on the entity, so the gap opens at the
  // difference of the two walks. This is the "move" defence as a number.
  const a = caught ?? (await threat());
  await page.keyboard.down('KeyS');
  await sleep(2500);
  await page.keyboard.up('KeyS');
  const b = await threat();
  const outrun = {
    seconds: 2.5,
    gap_before: a.gap,
    gap_after: b.gap,
    metres_per_second: Number(((b.gap - a.gap) / 2.5).toFixed(3)),
    caught_after: b.caught,
    seen_after: b.seen,
  };
  // Keep backing until the sight ends: the gap at the last seen sample is the safe distance.
  await page.keyboard.down('KeyS');
  let safe = null;
  for (let i = 0; i < 60; i++) {
    await sleep(50);
    const t = await threat();
    if (!t.seen) {
      safe = t;
      break;
    }
  }
  await page.keyboard.up('KeyS');
  const after = await threat();
  log.takes.sight = {
    entity_start: [0.0, -15.0],
    player_stand: [Number(stand.x.toFixed(2)), Number(stand.z.toFixed(2))],
    first_seen: firstSeen
      ? { gap: firstSeen.gap, entity: firstSeen.entity, player: firstSeen.player }
      : null,
    last_unseen: beforeSeen ? { gap: beforeSeen.gap, seen: beforeSeen.seen } : null,
    caught: caught ? { gap: caught.gap, entity: caught.entity, player: caught.player } : null,
    seconds_from_first_sight_to_catch: firstCaught
      ? Number(((firstCaught.t - firstSeen.t) / 1000).toFixed(3))
      : null,
    overlay_at_catch: overlay,
    outrun,
    safe_lit_gap: safe ? safe.gap : null,
    gap_after: after.gap,
    samples: samples.length,
  };
  console.log(
    'seen at ' + (firstSeen ? firstSeen.gap.toFixed(2) : '-') + ' m; caught at ' + (caught ? caught.gap.toFixed(2) : '-') +
      ' m after ' + (firstCaught ? ((firstCaught.t - firstSeen.t) / 1000).toFixed(2) : '-') + ' s; outrun ' +
      outrun.metres_per_second + ' m/s; sight lost at ' + (safe ? safe.gap.toFixed(2) : '-') + ' m',
  );
}

// ---- Take 2: the light taken away ---------------------------------------------------------------
// The player stands under the intake lamp; the entity is placed four metres south and sent at
// them. Seen in the light, not seen with the switch off, seen again with it on: the same bodies at
// the same distance, and only the lamp changes. `:334`, `:338`, `:1471`.
await loadFresh();
await walkTo(0.0, 9.8, 15000, 0.3);
const lampBefore = await lamps();
await page.evaluate(() => {
  window.__civEntityPlace(0.0, 5.6);
  const p = window.__civPlay();
  window.__civEntityGo(p.x, p.z);
});
let lightSeen = null;
for (let i = 0; i < 120; i++) {
  const t = await threat();
  if (t.seen) {
    lightSeen = t;
    break;
  }
  await sleep(25);
}
const near = await page.evaluate(() => window.__civNear());
await press('KeyE');
await sleep(250);
const lampOff = await lamps();
const dark = await threat();
await press('KeyE');
await sleep(300);
const lampOn = await lamps();
const lit = await threat();
const changed = lampBefore.map((v, i) => (v !== lampOff[i] ? i : -1)).filter((i) => i >= 0);
log.takes.light = {
  lamp_index_changed: changed,
  lamp_before: lampBefore,
  lamp_off: lampOff,
  lamp_on: lampOn,
  near,
  seen_in_light: lightSeen ? { gap: lightSeen.gap, seen: true } : null,
  seen_in_dark: { gap: dark.gap, seen: dark.seen },
  seen_with_light_back: { gap: lit.gap, seen: lit.seen },
};
console.log(
  'light: seen ' + (lightSeen ? lightSeen.gap.toFixed(2) : '-') + ' m; after the switch seen ' + dark.seen +
    ' at ' + dark.gap.toFixed(2) + ' m; with it back seen ' + lit.seen + ' at ' + lit.gap.toFixed(2) + ' m',
);

// ---- Take 3: hide ----------------------------------------------------------------------------
// The control is the same pair standing in the open at the hatch; then the player crouches into
// the service stub behind it. The hiding place's own cover is what changes, not the light: the
// stub's lamp is on. `:483`, `:490`, `:1471`.
await loadFresh();
await walkTo(-4.4, 10.6, 20000, 0.4);
await page.evaluate(() => {
  window.__civEntityPlace(-1.8, 10.6);
  const p = window.__civPlay();
  window.__civEntityGo(p.x, p.z);
});
let openSeen = null;
for (let i = 0; i < 160; i++) {
  const t = await threat();
  if (t.seen) {
    openSeen = t;
    break;
  }
  await sleep(25);
}
// Into the stub at the spot's own centre, then the entity is set outside again: the read is of the
// place and the posture, not of a body that spent the walk folding through the hatch behind the
// player. The control above is the same pair in the open.
const hidden = await crouchTo(-6.9, 10.6);
await page.evaluate(() => {
  window.__civEntityPlace(-1.6, 10.6);
  const p = window.__civPlay();
  window.__civEntityGo(p.x, p.z);
});
await sleep(400);
const hideRead = await threat();
const hidePose = await play();
log.takes.hide = {
  entity_start: [-1.8, 10.6],
  seen_in_the_open: openSeen ? { gap: openSeen.gap } : null,
  hidden_at: [Number(hidden.x.toFixed(2)), Number(hidden.z.toFixed(2))],
  hide_spot: hidePose.hide,
  crouched: hidePose.crouched,
  seen_hidden: hideRead.seen,
  gap_hidden: hideRead.gap,
};
console.log(
  'hide: seen in the open at ' + (openSeen ? openSeen.gap.toFixed(2) : '-') + ' m; in the stub spot ' +
    hidePose.hide + ' crouched ' + hidePose.crouched + ', seen ' + hideRead.seen + ' at ' + hideRead.gap.toFixed(2) + ' m',
);

// ---- The table ---------------------------------------------------------------------------------
// The intended numbers come from the core through the page, not from a copy in this tool.
s = await threat();
const intended = { sight: s.sight, catch: s.catch, speed: s.speed, walk: 4.317 };
const sight = log.takes.sight || {};
log.intended = intended;
log.rows = [
  {
    quantity: 'sight range, lit and in front',
    intended: intended.sight + ' m',
    measured: sight.first_seen ? sight.first_seen.gap + ' m' : 'not seen',
  },
  {
    quantity: 'distance at which a lit body is safe',
    intended: intended.sight + ' m',
    measured: sight.safe_lit_gap !== null && sight.safe_lit_gap !== undefined ? sight.safe_lit_gap + ' m' : 'not reached',
  },
  {
    quantity: 'time from first sight to catch (standing still)',
    intended: ((intended.sight - intended.catch) / intended.speed).toFixed(2) + ' s',
    measured:
      sight.seconds_from_first_sight_to_catch !== null && sight.seconds_from_first_sight_to_catch !== undefined
        ? sight.seconds_from_first_sight_to_catch + ' s'
        : 'not caught',
  },
  {
    quantity: 'catch distance',
    intended: intended.catch + ' m',
    measured: sight.caught ? sight.caught.gap + ' m' : 'not caught',
  },
  {
    quantity: 'catch, what the player sees',
    intended: 'the body at arm\'s length, the page frame closes in',
    measured: sight.overlay_at_catch
      ? (sight.overlay_at_catch.includes('is-caught') ? 'body.is-caught' : 'no caught class') + '; threat-caught.png'
      : 'no still',
  },
  {
    quantity: 'move: the gap opens (player walk - entity walk)',
    intended: (intended.walk - intended.speed).toFixed(3) + ' m/s',
    measured: sight.outrun ? sight.outrun.metres_per_second + ' m/s over ' + sight.outrun.seconds + ' s' : 'not run',
  },
  {
    quantity: 'take the light away, at 4 m',
    intended: 'not seen, because the lamp is off',
    measured: log.takes.light ? 'seen ' + log.takes.light.seen_in_dark.seen + ' at ' + log.takes.light.seen_in_dark.gap + ' m' : 'not run',
  },
  {
    quantity: 'hide in the service stub, lit',
    intended: 'not seen, because the place covers the body',
    measured:
      log.takes.hide
        ? 'spot ' + log.takes.hide.hide_spot + ', crouched ' + log.takes.hide.crouched + ', seen ' + log.takes.hide.seen_hidden + ' at ' + log.takes.hide.gap_hidden + ' m'
        : 'not run',
  },
];
log.errors = errors;
const rowsOk =
  sight.first_seen && sight.caught && sight.seconds_from_first_sight_to_catch && sight.safe_lit_gap &&
  log.takes.light && log.takes.light.seen_in_dark.seen === false && log.takes.hide && log.takes.hide.seen_hidden === false;
log.verdict = rowsOk
  ? 'the run produced every row: sight, catch, safe distance, outrun, the switch and the hiding place'
  : 'a take did not produce the state it measures; see takes';
fs.writeFileSync(path.join(OUT, 'phase8-threat-balance.json'), JSON.stringify(log, null, 2) + '\n');
console.log(log.verdict);
await browser.close();
process.exit(rowsOk && errors.length === 0 ? 0 : 1);
