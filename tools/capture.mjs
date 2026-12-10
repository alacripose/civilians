import { chromium } from 'playwright';
import { mkdirSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, '..');
const outDir = join(root, 'docs', 'evidence');
const base = process.env.CIV_URL ?? 'http://127.0.0.1:5173';

const SHOTS = [
  { name: 'room-a', file: '01-room-a-intake.png', query: '?shot=room-a', ready: 'window.__civShotReady === true' },
  { name: 'corridor', file: '02-corridor.png', query: '?shot=corridor', ready: 'window.__civShotReady === true' },
  { name: 'vertical-link', file: '03-vertical-link.png', query: '?shot=vertical-link', ready: 'window.__civShotReady === true' },
  { name: 'duct', file: '04-duct-crouch.png', query: '?shot=duct', ready: 'window.__civShotReady === true' },
  // The readouts are the developer instrument, so these two ask for them: a player's page
  // carries none, and a probe that waited on one would hang on the page Ala sees.
  { name: 'load', file: '05-live-load.png', query: '?debug', ready: 'document.querySelector("#hud-pos")?.textContent.trim() !== "\u2014"' },
  { name: 'key', file: '06-live-key-w.png', query: '?debug&press=KeyW&hold=40', ready: 'document.querySelector("#hud-pos")?.textContent.trim() !== "\u2014"' },
  // The lamp run: lit, then switched off with a real E key, then a fresh load that must find it
  // off, because a reload reads the save the switch wrote. `civilians_game_contract.md:1335`.
  { name: 'lamp-lit', file: '09-lamp-lit.png', query: '?shot=lamp', ready: 'window.__civShotReady === true' },
  { name: 'lamp-switched', file: '10-lamp-switched-off.png', query: '?shot=lamp&press=KeyE', ready: 'window.__civShotReady === true' },
  { name: 'lamp-reload', file: '11-lamp-off-after-reload.png', query: '?shot=lamp', ready: 'window.__civShotReady === true' },
  // What a player sees: the game, and nothing a player was not given.
  { name: 'page', file: '07-player-page.png', query: '', wait: 1500 },
  { name: 'game', file: '08-player-in-game.png', query: '?press=KeyW&hold=40', wait: 2200 },
  // A still of the player mid-walk on the deployed page: the live base, one held key.
  { name: 'live-walk', file: '14-live-walk.png', query: '?press=KeyW&hold=40', wait: 2200 },
  // Phase 2, one still per step: the districts, the layer, the service duct and the ruin.
  { name: 'pump-house', file: '15-pump-house.png', query: '?shot=pump-house', ready: 'window.__civShotReady === true' },
  { name: 'foundry', file: '16-foundry.png', query: '?shot=foundry', ready: 'window.__civShotReady === true' },
  { name: 'mezzanine', file: '17-foundry-mezzanine.png', query: '?shot=foundry-mezzanine', ready: 'window.__civShotReady === true' },
  { name: 'service-duct', file: '18-service-duct.png', query: '?shot=service-duct', ready: 'window.__civShotReady === true' },
  { name: 'ruin', file: '19-ruin.png', query: '?shot=ruin', ready: 'window.__civShotReady === true' },
  // Phase 3: a machine at work, after twenty seconds of its own routine (`:1359`).
  { name: 'machines', file: '20-machines.png', query: '?shot=machine-hall&hold=1200', ready: 'window.__civShotReady === true' },
  { name: 'machine-ritual', file: '21-machines-ritual.png', query: '?shot=machine-ritual', ready: 'window.__civShotReady === true' },
];

const only = process.env.CIV_ONLY ? process.env.CIV_ONLY.split(',') : null;
const shots = only ? SHOTS.filter((shot) => only.includes(shot.name)) : SHOTS;

mkdirSync(outDir, { recursive: true });

const browser = await chromium.launch({
  channel: 'msedge',
  headless: true,
  args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--hide-scrollbars'],
});

try {
  const page = await browser.newPage({ viewport: { width: 1280, height: 720 }, deviceScaleFactor: 1 });
  const problems = [];
  const failed = [];
  page.on('response', (res) => {
    if (res.status() >= 400) failed.push(`${res.status()} ${res.url()}`);
  });
  page.on('console', (msg) => {
    if (msg.type() === 'error') problems.push(msg.text());
  });
  page.on('pageerror', (err) => problems.push(String(err)));

  const seen = {};
  for (const shot of shots) {
    const url = `${base}/${shot.query}`;
    await page.goto(url, { waitUntil: 'load' });
    if (shot.wait) {
      await page.waitForFunction('!!document.querySelector("canvas#view")', null, { timeout: 20000 });
      await page.waitForTimeout(shot.wait);
    } else {
      await page.waitForFunction(shot.ready, null, { timeout: 20000 });
    }
    await page.evaluate(() => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(() => r()))));
    const hud = await page.evaluate(() => {
      const probe = window;
      const lamps = probe.__civLamps ? probe.__civLamps() : [];
      return {
        pos: document.querySelector('#hud-pos')?.textContent.trim() ?? '',
        state: document.querySelector('#hud-state')?.textContent.trim() ?? '',
        lamps: lamps.slice(0, 1).join('') + '/' + lamps.length,
        save: probe.__civSave ? probe.__civSave() : 0,
      };
    });
    seen[shot.name] = hud;
    await page.screenshot({ path: join(outDir, shot.file) });
    console.log(
      `${shot.name} -> docs/evidence/${shot.file} hud-pos=${hud.pos} hud-state=${hud.state} lamp-first=${hud.lamps} save-bytes=${hud.save}`,
    );
  }

  if (seen.load && seen.key && seen.load.pos === seen.key.pos) {
    console.error('the key press did not move the player');
    process.exitCode = 1;
  }

  if (failed.length) {
    for (const f of failed) console.log(`failed request ${f}`);
  }

  if (problems.length) {
    console.error('page reported errors:');
    for (const p of problems) console.error(`  ${p}`);
    process.exitCode = 1;
  }
} finally {
  await browser.close();
}
