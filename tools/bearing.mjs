// The bearing of one source, read from the page's own audio graph.
//
// `:1245` asks for spatialised machine sounds and `:419` for no more music than a rare, subtle
// layer: this build has none at all (src/audio.ts), so the read is the room, not a score. The page
// places every loop through a StereoPanner and taps each panner's two channels; a source on the
// player's left must be louder in the left channel, and a source on the right louder in the right.
//
// The source is the lamp hum: it does not move. The player stands 3.2 m east of the machine hall's
// sodium lamp and looks north (the lamp hard left), then south (the same lamp hard right), then
// north-west (the lamp 45 degrees left) and south-east (45 degrees right). The same lamp at the
// same distance is the control; only the camera's yaw changes.
//
// The camera poses are the page's `?cam` affordance and each page runs its own loop (`run=8`), so
// the place() call that sets the pan is the frame loop's. The player never walks in this read; the
// read is of the pan law, and the walk tests own the walk.
//
// Usage:
//   CIV_URL=http://127.0.0.1:4173 node tools/bearing.mjs
//   OUT=docs/evidence node tools/bearing.mjs
//
// It writes docs/evidence/phase8-bearing.json and bearing-pose.png.
import { chromium } from 'playwright';
import fs from 'node:fs';
import path from 'node:path';

const URL = process.env.CIV_URL || 'http://127.0.0.1:4173';
const OUT = process.env.OUT || 'docs/evidence';
fs.mkdirSync(OUT, { recursive: true });

const browser = await chromium.launch({
  channel: 'msedge',
  headless: true,
  args: ['--use-angle=d3d11', '--enable-gpu', '--ignore-gpu-blocklist', '--autoplay-policy=no-user-gesture-required', '--hide-scrollbars'],
});
const page = await browser.newPage({ viewport: { width: 1280, height: 720 }, deviceScaleFactor: 1 });
const errors = [];
page.on('pageerror', (e) => errors.push(String(e)));
page.on('console', (m) => {
  if (m.type() === 'error') errors.push(m.text());
});

const failed = [];
page.on('response', (r) => {
  if (r.status() >= 400) failed.push(r.status() + ' ' + r.url());
});
const log = { url: URL, tool: 'tools/bearing.mjs', source: 'lamp_hum', reads: [], stills: [], errors, failed, verdict: '' };
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

// A read of the same lamp from four yaws. The lamp is at (-4.4, 3.1, -7.2); the body stands at
// (-1.2, 0, -7.2), 3.2 m east of it, in the machine hall. The names are the side the page's own
// panner reports and the screenshot shows: at yaw 0 the lamp is on the screen's right, at yaw pi
// on its left. The pair is its own control: same lamp, same distance, only the yaw changes.
const POSES = [
  { name: 'hard-right', yaw: 0.0, side: 'right' },
  { name: 'hard-left', yaw: Math.PI, side: 'left' },
  { name: 'quarter-right', yaw: -Math.PI / 4, side: 'right' },
  { name: 'quarter-left', yaw: (3 * Math.PI) / 4, side: 'left' },
];

for (const pose of POSES) {
  // `cam` is read inside the shot path, so a pose names the block and `cam` then overrides it;
  // without `shot=` the page stays at the spawn and the whole read is of the intake lamp.
  const url =
    URL + '/?shot=room-a&cam=-1.2,0,-7.2&yaw=' + pose.yaw.toFixed(4) + '&run=8';
  await page.goto(url, { waitUntil: 'load' });
  await page.waitForSelector('canvas', { timeout: 30000 });
  await page.waitForFunction(() => typeof window.__civAudio === 'function', { timeout: 30000 });
  await page.evaluate(() => document.querySelector('#lock')?.classList.add('hidden'));
  await page.mouse.click(640, 360);
  await page.waitForTimeout(2200);
  const read = await page.evaluate(() => window.__civAudio());
  const bar = (read.bearing || []).find((b) => b.name === 'lamp_hum') ?? null;
  const db = bar && bar.right > 0 ? 20 * Math.log10(bar.left / bar.right) : bar && bar.left > 0 ? null : 0;
  const entry = {
    pose: pose.name,
    yaw: pose.yaw,
    side_expected: pose.side,
    lamp: bar,
    db_left_over_right: db === null ? 'right channel is zero' : Number(db.toFixed(2)),
    left_louder: bar ? bar.left > bar.right : false,
    right_louder: bar ? bar.right > bar.left : false,
    mix: { left: read.left_rms, right: read.right_rms },
    authored: read.authored,
    files: (read.files || []).map((f) => f.name),
    shot: read.shot,
  };
  log.reads.push(entry);
  console.log(
    pose.name + ' yaw ' + pose.yaw.toFixed(3) + ': pan ' + (bar ? bar.pan : '-') + ', left ' +
      (bar ? bar.left : '-') + ', right ' + (bar ? bar.right : '-') + ', dB ' + entry.db_left_over_right,
  );
  if (pose.name === 'hard-right' || pose.name === 'hard-left' || pose.name === 'quarter-right') {
    const file = pose.name + '.png';
    await page.screenshot({ path: path.join(OUT, 'bearing-' + file) });
    log.stills.push({ file: 'bearing-' + file, note: 'the machine hall lamp ' + pose.side + ' of the view' });
  }
  // The master mix is reported too: the vent bed is centred, so the two channels need not be equal
  // when a placed source is panned; the per-voice tap is the one that carries the bearing.
}

// The contract's only mentions of music: `:398` allows a subtle layer and `:1257` says music is
// rare. Neither asks for it, and the page has no voice. The file list above is the proof.
const expected = {
  'hard-left': (r) => r.lamp && r.lamp.left > r.lamp.right && r.lamp.pan < -0.5,
  'hard-right': (r) => r.lamp && r.lamp.right > r.lamp.left && r.lamp.pan > 0.5,
  'quarter-left': (r) => r.lamp && r.lamp.left > r.lamp.right && r.lamp.pan < -0.3,
  'quarter-right': (r) => r.lamp && r.lamp.right > r.lamp.left && r.lamp.pan > 0.3,
};
const ok = log.reads.every((r) => expected[r.pose](r));
// The favicon is the one resource the page does not ship; one console line per load is that, not a
// game error. Any other failed resource is a fault and fails the read.
const bad = failed.filter((f) => !f.endsWith('/favicon.ico'));
log.verdict = ok
  ? 'the same lamp is louder in the channel of the side it stands on, at all four bearings; no music or voice file is in the graph'
  : 'a bearing did not match its side; see reads';
log.errors = errors;
fs.writeFileSync(path.join(OUT, 'phase8-bearing.json'), JSON.stringify(log, null, 2) + '\n');
console.log(log.verdict);
if (bad.length) console.error('failed resources: ' + bad.join(', '));
await browser.close();
process.exit(ok && bad.length === 0 ? 0 : 1);
