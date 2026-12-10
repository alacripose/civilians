// Print the page's own collision world as text for a box, so a route is planned from the geometry
// the body walks in and not from a guess. `CIV_MAP=x0,x1,z0,z1` in metres.
import { chromium } from 'playwright';

const URL = process.env.CIV_URL || 'http://127.0.0.1:4173';
const [x0, x1, z0, z1] = (process.env.CIV_MAP || '-10,-3,2,9').split(',').map(Number);
const browser = await chromium.launch({ channel: 'msedge', headless: true, args: ['--enable-gpu'] });
const page = await browser.newPage({ viewport: { width: 800, height: 600 } });
await page.goto(URL + '/', { waitUntil: 'load' });
await page.waitForFunction(() => typeof window.__civSolid === 'function');
const rows = await page.evaluate(
  ({ x0, x1, z0, z1 }) => {
    const step = 0.25;
    const out = [];
    for (let z = z0; z <= z1; z += step) {
      let line = '';
      for (let x = x0; x <= x1; x += step) line += window.__civSolid(x, z) === 1 ? '#' : '.';
      out.push(`${z.toFixed(2).padStart(6)} ${line}`);
    }
    return out;
  },
  { x0, x1, z0, z1 },
);
console.log(`x ${x0}..${x1} step 0.25 (the row label is z)`);
for (const r of rows) console.log(r);
const state = await page.evaluate(() => window.__civPlay());
console.log(`body at (${state.x.toFixed(2)}, ${state.z.toFixed(2)}) yaw ${state.yaw.toFixed(3)}`);
await browser.close();
