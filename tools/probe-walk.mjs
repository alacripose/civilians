// **W and S, played on the page.** Ala reported A and D flipped, then W and S flipped. A unit test
// now holds all four keys to the camera basis; this probe holds the page to it: one leg on W only
// from the intake hall to the corridor, one leg on S only back, with the positions and the heading
// before and after each.
//
// Run: CIV_URL=https://... node tools/probe-walk.mjs
import { chromium } from 'playwright';

const URL = process.env.CIV_URL || 'http://127.0.0.1:4173';
const browser = await chromium.launch({
  channel: 'msedge',
  headless: true,
  args: ['--use-angle=d3d11', '--enable-gpu', '--hide-scrollbars'],
});
const page = await browser.newPage({ viewport: { width: 1280, height: 720 } });
await page.goto(URL + '/', { waitUntil: 'load' });
await page.waitForFunction(() => typeof window.__civPlay === 'function');
await page.evaluate(() => document.querySelector('#lock')?.classList.add('hidden'));
await page.mouse.click(640, 360);
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
await sleep(600);

const state = () => page.evaluate(() => window.__civPlay());
const wrap = (a) => {
  while (a > Math.PI) a -= 2 * Math.PI;
  while (a < -Math.PI) a += 2 * Math.PI;
  return a;
};
// The page's own look rate: `motion::LOOK_RAD_PER_MOTION_UNIT` is not exported, so the turn is
// closed on the number the page reports: keep moving the mouse until the yaw is where it should be.
// The lock is engaged, so a mouse position outside the window is still a movement: one move of
// `delta / 0.0022` pixels is the turn, and it is closed on the yaw the page reports.
const turnTo = async (target) => {
  let x = 640;
  for (let i = 0; i < 6; i++) {
    const now = (await state()).yaw;
    const delta = wrap(target - now);
    if (Math.abs(delta) < 0.05) return now;
    x += -delta / 0.0022;
    await page.mouse.move(x, 360);
    await sleep(80);
  }
  return (await state()).yaw;
};

const fmt = (s) =>
  `(${s.x.toFixed(2)}, ${s.z.toFixed(2)}) yaw ${s.yaw.toFixed(3)} room-facing ${Math.atan2(Math.sin(s.yaw), Math.cos(s.yaw)).toFixed(3)}`;

const hold = async (code, ms) => {
  await page.keyboard.down(code);
  await sleep(ms);
  await page.keyboard.up(code);
  await sleep(250);
};

const out = { url: URL, legs: [] };
// Face the corridor door: the camera's forward is (sin yaw, cos yaw), so -z is yaw pi.
const start = await state();
const facing = await turnTo(Math.PI);
out.turned = fmt({ ...start, yaw: facing });

const leg = async (key, ms, note) => {
  const a = await state();
  await hold(key, ms);
  const b = await state();
  const from = { x: b.x - a.x, z: b.z - a.z };
  // The camera's own forward at the heading the page reports, so the leg is judged against the
  // view and not against a convention of the probe's.
  const fx = Math.sin(a.yaw);
  const fz = Math.cos(a.yaw);
  const length = Math.hypot(from.x, from.z);
  out.legs.push({
    note,
    key,
    seconds: ms / 1000,
    from: fmt(a),
    to: fmt(b),
    dx: Number(from.x.toFixed(2)),
    dz: Number(from.z.toFixed(2)),
    metres: Number(length.toFixed(2)),
    dot_with_camera_forward: length > 0.05 ? Number(((from.x * fx + from.z * fz) / length).toFixed(3)) : 0,
  });
};

// The intake hall to the corridor: W only, to the shut door, then through it once it is opened.
await leg('KeyW', 3000, 'intake hall towards the corridor door');
await page.keyboard.press('KeyE');
await sleep(900);
await leg('KeyW', 2600, 'through the corridor door, W only');
// And back: S only, from the corridor into the intake hall.
await leg('KeyS', 2600, 'corridor back into the intake hall, S only');

out.end = await state();
console.log(JSON.stringify(out, null, 2));
await browser.close();
