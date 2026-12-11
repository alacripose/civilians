// The air and the light, read from the page as numbers.
//
// `civilians_game_contract.md:324` a surface's light is its space's, `:334` a switched lamp changes
// the light near it, `:1221` dust in the beams, `:1229` vapour. A still shows these; this probe
// measures them, so a report can say what the page gave and not what the code intended.
//
// Run: CIV_URL=https://... node tools/probe-air.mjs
import { chromium } from 'playwright';

const base = process.env.CIV_URL ?? 'http://127.0.0.1:4173';

// One point per space, at the height a standing body's chest reads a wall from.
const POINTS = {
  'intake-hall': [0, 1.2, 9.0],
  corridor: [0, 1.2, -0.5],
  'machine-hall': [0, 1.2, -9.0],
  'pump-house': [-19.5, 1.2, -9.0],
  'the-pit': [-21.5, -3.0, -9.0],
  foundry: [33.5, 1.2, -9.0],
  ruin: [0, 1.2, 16.0],
};

// Headless: a light reading needs no window, and a headed window can take the pointer lock from a
// click. Measured 2026-12-11.
const browser = await chromium.launch({ channel: 'msedge', headless: true, args: ['--use-angle=d3d11', '--enable-gpu'] });

const read = async (query) => {
  // A fresh context per run, so a lamp switched in one run is not already off in the next.
  const context = await browser.newContext({ viewport: { width: 1280, height: 720 } });
  const page = await context.newPage();
  const errors = [];
  page.on('pageerror', (e) => errors.push(String(e)));
  page.on('console', (m) => {
    if (m.type() === 'error') errors.push(m.text());
  });
  await page.goto(`${base}/${query}`, { waitUntil: 'load' });
  await page.waitForFunction(() => window.__civShotReady === true, null, { timeout: 45000 });
  const out = await page.evaluate((points) => {
    const air = typeof window.__civAir === 'function' ? window.__civAir() : null;
    const light = {};
    for (const [name, at] of Object.entries(points)) light[name] = window.__civLightAt(...at);
    const power = typeof window.__civLampPower === 'function' ? window.__civLampPower() : null;
    return { air, light, lampPower: power };
  }, POINTS);
  await context.close();
  return { query, ...out, errors };
};

const before = await read('?shot=corridor');
const after = await read('?shot=lamp&press=KeyE');
await browser.close();

const totals = (run) =>
  Object.fromEntries(Object.entries(run.light).map(([k, v]) => [k, v.total]));

console.log(
  JSON.stringify(
    {
      url: base,
      air: before.air,
      rooms: totals(before),
      roomsAfterLampSwitch: totals(after),
      // The difference per room: the intake hall's own lamp goes out, and a room with no lamp of
      // its own must not move.
      change: Object.fromEntries(
        Object.entries(totals(before)).map(([k, v]) => [k, Number((totals(after)[k] - v).toFixed(4))]),
      ),
      hallLamp: {
        before: before.light['intake-hall'].parts.filter((p) => p.light.startsWith('lamp-')),
        after: after.light['intake-hall'].parts.filter((p) => p.light.startsWith('lamp-')),
      },
      lampPower: { before: before.lampPower, after: after.lampPower },
      errors: [...before.errors, ...after.errors],
    },
    null,
    2,
  ),
);
