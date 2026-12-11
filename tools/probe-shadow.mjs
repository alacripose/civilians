// Where the entity's wall shadow is, frame by frame, from the page itself.
//
// The entity walks its own errand: it starts in the intake hall and goes to the hatch in the west
// wall, and once it has seen the civilian it comes at him. A still can only show the shadow if the
// body happens to be within 3.4 m of a wall while the camera is on both, so this run reports the
// frame where the shadow first appears and the geometry that produced it, and a shot pose is
// chosen from those numbers instead of guessed.
//
//   CIV_URL=... node tools/probe-shadow.mjs > docs/evidence/phase8-shadow-probe.json
import { chromium } from 'playwright';

const base = process.env.CIV_URL || 'http://127.0.0.1:4173';
// Headless: the shadow is read from the page's own numbers, so no window is needed; a headed
// window can take the pointer lock from a click. Measured 2026-12-11.
const browser = await chromium.launch({
  channel: 'msedge',
  headless: true,
  args: ['--use-angle=d3d11', '--enable-gpu', '--ignore-gpu-blocklist'],
});
const page = await browser.newPage({ viewport: { width: 1280, height: 720 } });
const errors = [];
page.on('pageerror', (e) => errors.push(String(e)));
page.on('console', (m) => {
  if (m.type() === 'error') errors.push(m.text());
});
await page.goto(base + '/?perf=1', { waitUntil: 'load' });
await page.waitForTimeout(1500);

const rows = [];
for (let i = 0; i < 40; i++) {
  const row = await page.evaluate(() => {
    const w = window;
    const e = w.__civEntity || null;
    const s = w.__civEntityShadow || null;
    return {
      t: Number(performance.now().toFixed(0)),
      entity: e ? e.map((v) => Number(v.toFixed(2))) : null,
      shadow: s ? s.map((v) => Number(v.toFixed(2))) : null,
    };
  });
  rows.push(row);
  if (row.shadow && row.shadow[0] === 1) {
    // Hold the frame long enough for the numbers to settle, then stop: the first frame with the
    // shadow is the one a still should take.
    await page.waitForTimeout(400);
    break;
  }
  await page.waitForTimeout(200);
}

const first = rows.find((r) => r.shadow && r.shadow[0] === 1) || null;
console.log(
  JSON.stringify(
    {
      url: base,
      steps: rows.length,
      first_visible: first,
      trail: rows.slice(-6),
      errors,
    },
    null,
    2,
  ),
);
await browser.close();
