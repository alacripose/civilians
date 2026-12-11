// The page's `?nolock` guard. Headless only: this probe never opens a window.
//
// Ala reported the fault: a headed click on the canvas took the pointer lock and Windows clipped
// and warped his real cursor. `src/main.ts` now reads `?nolock` beside the lock request: a real
// click still starts the audio, and the canvas never asks for the lock. This probe clicks the
// canvas in a headless browser and requires `document.pointerLockElement` to stay null.
//
// The old headed comparison is already recorded by the owner: 15 jumps over 100 px against 2
// headless, with the clip box 27,95,1297,805. This probe does not reproduce it.
import { chromium } from 'playwright';

const base = process.env.CIV_URL || 'http://127.0.0.1:4173';
const browser = await chromium.launch({
  channel: 'msedge',
  headless: true,
  args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader'],
});
const page = await browser.newPage({ viewport: { width: 1280, height: 720 } });
const errors = [];
const http404 = [];
page.on('pageerror', (e) => errors.push(String(e)));
page.on('console', (m) => {
  if (m.type() !== 'error') return;
  // A 404 line is named by the response event below; do not duplicate it here.
  if (m.text().startsWith('Failed to load resource')) return;
  errors.push(m.text());
});
page.on('response', (r) => {
  if (r.status() === 404) http404.push({ url: r.url(), status: r.status() });
});

await page.goto(base + '/?nolock', { waitUntil: 'load' });
await page.waitForSelector('canvas#view', { timeout: 30000 });
await page.waitForTimeout(800);
// The lock overlay is the page's own; hide it so the click lands on the canvas, as a player's
// click would after the overlay has gone.
await page.evaluate(() => document.querySelector('#lock')?.classList.add('hidden'));
await page.mouse.click(640, 360);
await page.waitForTimeout(1200);
const read = await page.evaluate(() => {
  const canvas = document.querySelector('canvas#view');
  return {
    search: location.search,
    locked: document.pointerLockElement === canvas,
    lockedTag: document.pointerLockElement?.tagName ?? null,
    playing: document.body.classList.contains('playing'),
  };
});
await browser.close();

const ok = read.locked === false && errors.length === 0;
console.log(
  JSON.stringify(
    {
      mode: 'nolock-headless',
      url: base + '/?nolock',
      ...read,
      expected_locked: false,
      ok,
      http_404: http404,
      errors,
    },
    null,
    2,
  ),
);
process.exit(ok ? 0 : 1);
