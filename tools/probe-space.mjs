// Where a plant machine can stand: sample the page's own collision world (`__civSolid`, the core's
// `civ_solid_at`) on a 0.5 m grid and print each district as a map, so a prop is placed on free
// floor beside a wall and not inside one. Nothing here moves the body or the world.
//
// Usage: CIV_URL=https://alacripose.github.io/civilians node tools/probe-space.mjs

import { chromium } from 'playwright';

const base = process.env.CIV_URL ?? 'http://127.0.0.1:4173';
const browser = await chromium.launch({
  channel: 'msedge',
  headless: true,
  args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--hide-scrollbars'],
});
const page = await browser.newPage({ viewport: { width: 800, height: 450 } });
await page.goto(base, { waitUntil: 'load' });
await page.waitForFunction(() => typeof window.__civSolid === 'function', null, { timeout: 30000 });

// The whole facility at 1 m, so a district is read where it is and not where it was guessed to be.
const DISTRICTS = [['the facility', -30, 40, -22, 22]];

for (const [name, x0, x1, z0, z1] of DISTRICTS) {
  const rows = await page.evaluate(
    ([x0, x1, z0, z1]) => {
      const out = [];
      // z down the page, x across it: the same way the level is drawn from above.
      for (let z = z0; z <= z1; z += 1.0) {
        let row = '';
        for (let x = x0; x <= x1; x += 1.0) {
          row += window.__civSolid(x, z) ? '#' : '.';
        }
        out.push(row);
      }
      return out;
    },
    [x0, x1, z0, z1],
  );
  console.log(`== ${name}  x ${x0}..${x1}  z ${z0}..${z1}  (0.5 m cells, # = solid)`);
  console.log('   ' + 'x'.repeat(rows[0].length));
  rows.forEach((row, i) => console.log(String((z0 + i * 0.5).toFixed(1)).padStart(5) + ' ' + row));
}
await browser.close();
