// Take the four evidence screenshots from the running dev server.
//
// Uses the system Edge (channel: "msedge") so no browser is downloaded into a
// temp directory. Start the server first: npm run dev.

import { chromium } from 'playwright';
import { mkdirSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, '..');
const outDir = join(root, 'docs', 'evidence');
const base = process.env.CIV_URL ?? 'http://127.0.0.1:5173';

const SHOTS = [
  ['room-a', '01-room-a-intake.png'],
  ['corridor', '02-corridor.png'],
  ['vertical-link', '03-vertical-link.png'],
  ['duct', '04-duct-crouch.png'],
];

mkdirSync(outDir, { recursive: true });

const browser = await chromium.launch({
  channel: 'msedge',
  headless: true,
  args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--hide-scrollbars'],
});

try {
  const page = await browser.newPage({ viewport: { width: 1280, height: 720 }, deviceScaleFactor: 1 });
  const problems = [];
  page.on('console', (msg) => {
    if (msg.type() === 'error') problems.push(msg.text());
  });
  page.on('pageerror', (err) => problems.push(String(err)));

  for (const [shot, file] of SHOTS) {
    const url = `${base}/?shot=${shot}`;
    await page.goto(url, { waitUntil: 'load' });
    await page.waitForFunction(() => window.__civShotReady === true, null, { timeout: 20000 });
    // Let the first WebGL frame composite before grabbing the pixels.
    await page.evaluate(() => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(() => r()))));
    const path = join(outDir, file);
    await page.screenshot({ path });
    console.log(`${shot} -> docs/evidence/${file}`);
  }

  if (problems.length) {
    console.error('page reported errors:');
    for (const p of problems) console.error(`  ${p}`);
    process.exitCode = 1;
  }
} finally {
  await browser.close();
}
