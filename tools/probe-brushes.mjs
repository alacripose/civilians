// Read the drawn world: every brush the core hands the page, with its bounds and material. A prop
// is placed from this list, not from a guess about where a district is.
//
// Usage: CIV_URL=https://alacripose.github.io/civilians node tools/probe-brushes.mjs [x0 x1 z0 z1]

import { chromium } from 'playwright';

const base = process.env.CIV_URL ?? 'http://127.0.0.1:4173';
const nums = process.argv.slice(2).map(Number);
const [x0, x1, z0, z1] = nums.length === 4 ? nums : [-100, 100, -100, 100];

const browser = await chromium.launch({
  channel: 'msedge',
  headless: true,
  args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--hide-scrollbars'],
});
const page = await browser.newPage({ viewport: { width: 800, height: 450 } });
await page.goto(base, { waitUntil: 'load' });
await page.waitForFunction(() => Array.isArray(window.__civRecs), null, { timeout: 30000 });
const recs = await page.evaluate(() => window.__civRecs);

const inside = recs.filter((r) => r.max[0] >= x0 && r.min[0] <= x1 && r.max[2] >= z0 && r.min[2] <= z1);
console.log(`${recs.length} brushes, ${inside.length} in x ${x0}..${x1} z ${z0}..${z1}`);
for (const r of inside) {
  const size = [r.max[0] - r.min[0], r.max[1] - r.min[1], r.max[2] - r.min[2]].map((n) => n.toFixed(2));
  const mid = [(r.min[0] + r.max[0]) / 2, (r.min[1] + r.max[1]) / 2, (r.min[2] + r.max[2]) / 2].map(
    (n) => n.toFixed(1),
  );
  console.log(
    `kind ${r.kind} mat ${String(r.mat).padStart(2)} size ${size.join(' x ').padEnd(20)} mid ${mid.join(', ')}`,
  );
}
await browser.close();
