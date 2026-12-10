// Open the page and print what the browser said. A still that times out is a page that did not
// boot, and the reason is in the console, not in the image.
//
// Usage: CIV_URL=http://127.0.0.1:4173 node tools/probe-boot.mjs [seconds]

import { chromium } from 'playwright';

const base = process.env.CIV_URL ?? 'http://127.0.0.1:4173';
const path = process.env.CIV_PATH ?? '';
const shot = process.env.CIV_SHOT ?? '';
const seconds = Number(process.argv[2] ?? 10);
const browser = await chromium.launch({
  channel: 'msedge',
  headless: true,
  args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--hide-scrollbars'],
});
const page = await browser.newPage({ viewport: { width: 1280, height: 720 }, deviceScaleFactor: 1 });
const errors = [];
page.on('console', (msg) => {
  if (msg.type() === 'error' || msg.type() === 'warning') errors.push(`${msg.type()}: ${msg.text()}`);
});
page.on('pageerror', (err) => errors.push(`pageerror: ${String(err)}`));
page.on('response', (res) => {
  if (res.status() >= 400) errors.push(`${res.status()} ${res.url()}`);
});
await page.goto(`${base}/${path}`, { waitUntil: 'load' });
await page.waitForTimeout(seconds * 1000);
if (shot) await page.screenshot({ path: shot });
const evidence = process.env.CIV_EVAL ? await page.evaluate(process.env.CIV_EVAL) : null;
const state = await page.evaluate(() => ({
  canvas: !!document.querySelector('canvas#view'),
  hud: document.querySelector('#hud-pos')?.textContent?.trim() ?? '',
  ready: typeof window.__civSave === 'function',
}));
console.log(JSON.stringify({ url: base + path, state, shot: shot || null, evidence, errors }, null, 2));
await browser.close();
