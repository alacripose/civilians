import { chromium } from 'playwright';
import { mkdirSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, '..');
const outDir = join(root, 'docs', 'evidence');
const base = process.env.CIV_URL ?? 'http://127.0.0.1:5173';

// The predicates are functions, not strings: the deployed page carries a content security policy
// that refuses eval, and a string predicate is evaluated.
// The performance run: the page's own frame times, measured on whatever URL CIV_URL names, so a
// number for the live page comes from the live page. `:1465`.
// The sound run: the page's audio graph, measured after a real click starts it. A headless browser
// has no output device, so nothing here claims the sound was heard; it reports what was built and
// the wall loss each source was given. `:374`, `:402`, `:419`, `:1245`.
if (process.env.CIV_AUDIO) {
  // Headless: this run reads the audio graph and never needs a window. A headed window that
  // clicks the canvas takes the pointer lock and clips Ala's cursor; measured 2026-12-11.
  const browser = await chromium.launch({
    channel: 'msedge',
    headless: true,
    args: ['--use-angle=d3d11', '--enable-gpu', '--ignore-gpu-blocklist', '--autoplay-policy=no-user-gesture-required'],
  });
  const page = await browser.newPage({ viewport: { width: 1280, height: 720 } });
  // The path is the caller's: a bare `perf` run measures at the spawn, and a shot path measures
  // where the civilian actually stands (`?shot=foundry-walk`), which is the only way to read a
  // district's own bed.
  const url =
    (process.env.CIV_URL || 'http://127.0.0.1:4173') + (process.env.CIV_AUDIO_PATH || '/?perf=90');
  await page.goto(url, { waitUntil: 'load' });
  const errors = [];
  page.on('pageerror', (e) => errors.push(String(e)));
  page.on('console', (m) => {
    if (m.type() === 'error') errors.push(m.text());
  });
  // The click has to be a real one, because a browser only starts audio from a gesture. The lock
  // overlay covers the canvas, so it is hidden first and the click then lands on the canvas.
  await page.waitForSelector('canvas', { timeout: 30000 });
  await page.waitForTimeout(1500);
  await page.evaluate(() => document.querySelector('#lock')?.classList.add('hidden'));
  await page.mouse.click(640, 360);
  await page.waitForTimeout(2500);
  const audio = await page.evaluate(() =>
    typeof window.__civAudio === 'function' ? window.__civAudio() : null,
  );
  const perf = await page.evaluate(() => window.__civPerf ?? null);
  console.log(JSON.stringify({ url, audio, perf, errors }, null, 2));
  await browser.close();
  process.exit(audio ? 0 : 1);
}

if (process.env.CIV_PERF) {
  const seconds = Number(process.env.CIV_PERF) || 14;
  // The same browser the stills use: the installed Edge, so the frame time is the frame time of a
  // real browser build and not of a bundled shell. CIV_ANGLE picks the renderer: d3d11 is the
  // machine's GPU, swiftshader is the software renderer used when there is no GPU at all.
  const angle = process.env.CIV_ANGLE || 'd3d11';
  const [vw, vh] = (process.env.CIV_VIEW || '1280x720')
    .split('x')
    .map((v) => Number(v) || 0);
  // Headless: a frame-time run does not need a visible window, and a visible one can take the
  // pointer lock when a click lands on the canvas. Measured 2026-12-11.
  const browser = await chromium.launch({
    channel: 'msedge',
    headless: true,
    args: [
      `--use-angle=${angle}`,
      '--enable-gpu',
      '--ignore-gpu-blocklist',
      '--enable-unsafe-swiftshader',
      '--hide-scrollbars',
    ],
  });
  const page = await browser.newPage({ viewport: { width: vw, height: vh }, deviceScaleFactor: 1 });
  const frames = process.env.CIV_PERF_FRAMES || '240';
  const url = (process.env.CIV_URL || 'http://127.0.0.1:4173') + '/?perf=' + frames;
  const errors = [];
  page.on('pageerror', (e) => errors.push(String(e)));
  page.on('console', (m) => {
    if (m.type() === 'error') errors.push(m.text());
  });
  await page.goto(url, { waitUntil: 'load' });
  let perf = null;
  for (let i = 0; i < seconds * 8 && !perf; i++) {
    await page.waitForTimeout(250);
    perf = await page.evaluate(() => window.__civPerf ?? null);
  }
  const hud = await page.evaluate(() => document.querySelector('#hud')?.textContent ?? '');
  console.log(JSON.stringify({ url, perf, hud, errors }, null, 2));
  await browser.close();
  process.exit(perf ? 0 : 1);
}

const SHOT_READY = () => window.__civShotReady === true;
const HUD_READY = () => document.querySelector('#hud-pos')?.textContent.trim() !== '\u2014';

const SHOTS = [
  { name: 'room-a', file: '01-room-a-intake.png', query: '?shot=room-a', ready: SHOT_READY },
  { name: 'corridor', file: '02-corridor.png', query: '?shot=corridor', ready: SHOT_READY },
  // The old corridor pose under its own name, so an earlier pair keeps its frame.
  { name: 'corridor-door', file: '02a-corridor-door.png', query: '?shot=corridor-door', ready: SHOT_READY },
  { name: 'corridor-lamp', file: '02b-corridor-lamp.png', query: '?shot=corridor-lamp', ready: SHOT_READY },
  { name: 'vertical-link', file: '03-vertical-link.png', query: '?shot=vertical-link', ready: SHOT_READY },
  { name: 'duct', file: '04-duct-crouch.png', query: '?shot=duct', ready: SHOT_READY },
  // The readouts are the developer instrument, so these two ask for them: a player's page
  // carries none, and a probe that waited on one would hang on the page Ala sees.
  { name: 'load', file: '05-live-load.png', query: '?debug', ready: HUD_READY },
  { name: 'key', file: '06-live-key-w.png', query: '?debug&press=KeyW&hold=40', ready: HUD_READY },
  // The lamp run: lit, then switched off with a real E key, then a fresh load that must find it
  // off, because a reload reads the save the switch wrote. `civilians_game_contract.md:1335`.
  { name: 'lamp-lit', file: '09-lamp-lit.png', query: '?shot=lamp', ready: SHOT_READY },
  { name: 'lamp-switched', file: '10-lamp-switched-off.png', query: '?shot=lamp&press=KeyE', ready: SHOT_READY },
  { name: 'lamp-reload', file: '11-lamp-off-after-reload.png', query: '?shot=lamp', ready: SHOT_READY },
  // What a player sees: the game, and nothing a player was not given.
  { name: 'page', file: '07-player-page.png', query: '', wait: 1500 },
  { name: 'game', file: '08-player-in-game.png', query: '?press=KeyW&hold=40', wait: 2200 },
  // A still of the player mid-walk on the deployed page: the live base, one held key.
  { name: 'live-walk', file: '14-live-walk.png', query: '?press=KeyW&hold=40', wait: 2200 },
  // Phase 2, one still per step: the districts, the layer, the service duct and the ruin.
  { name: 'pump-house', file: '15-pump-house.png', query: '?shot=pump-house', ready: SHOT_READY },
  { name: 'foundry', file: '16-foundry.png', query: '?shot=foundry', ready: SHOT_READY },
  { name: 'mezzanine', file: '17-foundry-mezzanine.png', query: '?shot=foundry-mezzanine', ready: SHOT_READY },
  { name: 'service-duct', file: '18-service-duct.png', query: '?shot=service-duct', ready: SHOT_READY },
  { name: 'ruin', file: '19-ruin.png', query: '?shot=ruin', ready: SHOT_READY },
  // Phase 3: a machine at work, after twenty seconds of its own routine (`:1359`).
  { name: 'machines', file: '20-machines.png', query: '?shot=machine-hall&hold=1200', ready: SHOT_READY },
  { name: 'machine-ritual', file: '21-machines-ritual.png', query: '?shot=machine-ritual', ready: SHOT_READY },
  // Thirty steps is half a second: inside the exchange the porter and the sweeper are in.
  { name: 'machine-talk', file: '22-machines-talk.png', query: '?shot=machine-talk&hold=30', ready: SHOT_READY },
  // Phase 4 step 1: a personal space, told with objects and no words.
  { name: 'personal-space', file: '23-personal-space.png', query: '?shot=personal-space', ready: SHOT_READY },
  // Phase 4 step 2: the shift board, the card rack, the one open locker.
  { name: 'traces', file: '24-institutional-traces.png', query: '?shot=traces', ready: SHOT_READY },
  // Phase 4 step 3: the two records of one shift, side by side in one frame.
  { name: 'records', file: '25-records-disagree.png', query: '?shot=records', ready: SHOT_READY },
  // Phase 4 step 4: the locker shut with a real E at the leaf, then found shut after a reload.
  { name: 'locker-shut', file: '26-locker-shut.png', query: '?shot=locker&press=KeyE', ready: SHOT_READY },
  { name: 'locker-reload', file: '27-locker-after-reload.png', query: '?shot=locker', ready: SHOT_READY },
  // Phase 4 step 5: crouched at the tin under the porter's bunk.
  { name: 'discovery', file: '28-hidden-tin.png', query: '?shot=discovery', ready: SHOT_READY },
  // Phase 4 step 6: the card is taken at the tin, the rack fills, and the porter goes to look.
  // The three shots are one run in this order: the take is a real E, and the save carries it.
  { name: 'card-taken', file: '29-card-taken.png', query: '?shot=discovery&press=KeyE', ready: SHOT_READY },
  { name: 'rack-filled', file: '30-rack-filled.png', query: '?shot=rack', ready: SHOT_READY },
  // The entity mid-hall, under the intake lamp and partly behind the porter's alcove wall: a
  // partial view and a shadow, which is what `:355` asks to show (`place` is the core's own).
  { name: 'entity', file: '32-entity-in-the-hall.png', query: '?shot=entity&place=0.2,6.2', ready: SHOT_READY },
  { name: 'hatch', file: '33-entity-folded-in-the-hatch.png', query: '?shot=hatch&hold=340', ready: SHOT_READY },
  // The facility's own machines, which do not walk: a pump, a press, a hoist, a control cabinet.
  { name: 'plant', file: '42-pump-house-plant.png', query: '?shot=plant', ready: SHOT_READY },
  { name: 'entity-wide', file: '44-entity-wide.png', query: '?shot=entity-wide&place=0.2,6.2', ready: SHOT_READY },
  { name: 'hoist', file: '45-foundry-hoist.png', query: '?shot=hoist', ready: SHOT_READY },
  // The press with its ram and its flywheel in one frame, and the control cabinet on its own
  // panel: the two stills the earlier pass did not have.
  { name: 'press', file: '43b-foundry-press.png', query: '?shot=foundry-plant', ready: SHOT_READY },
  { name: 'cabinet', file: '46-control-cabinet.png', query: '?shot=cabinet', ready: SHOT_READY },
  // The shadow it puts on the wall it is walking at: the body is placed three metres from the intake
  // hall's west wall and sent at it, and the frame is from the east side, which is the pose the
  // shadow probe reported (`tools/probe-shadow.mjs`). `:355` nothing whole in a room.
  {
    name: 'entity-shadow',
    file: '48-entity-shadow-on-the-wall.png',
    query: '?shot=hall-wall&run=4.2',
    ready: SHOT_READY,
  },

  { name: 'hiding', file: '34-hidden-in-the-service-stub.png', query: '?shot=hiding&hold=420', ready: SHOT_READY },
  { name: 'swept', file: '35-helper-in-the-hiding-place.png', query: '?shot=swept&hold=600', ready: SHOT_READY },
  { name: 'fitter-tin', file: '38-fitter-tin.png', query: '?shot=fitter-tin', ready: SHOT_READY },
  { name: 'ruin-tally', file: '39-ruin-tally.png', query: '?shot=ruin-tally', ready: SHOT_READY },
  { name: 'foundry-walk', file: '40-foundry.png', query: '?shot=foundry-walk', ready: SHOT_READY },
  { name: 'hall-pass', file: '41-hall-material-pass.png', query: '?shot=hall-pass', ready: SHOT_READY },
  // The place a bang came from: the body is placed in the hall and walks to the shut door.
  {
    name: 'door-noise',
    file: '37-the-shut-door.png',
    query: '?shot=door-noise&press=KeyE&hold=120',
    ready: SHOT_READY,
  },
  // The vent route: the body is placed at the duct mouth for the still and walks east from there.
  {
    name: 'vent',
    file: '36-entity-in-the-vent.png',
    query: '?shot=vent&place=7.2,-9.2&go=12.5,-9.2&hold=150',
    ready: SHOT_READY,
  },
  { name: 'board-watch', file: '31-porter-at-the-board.png', query: '?shot=board-watch&hold=1800', ready: SHOT_READY },
  // **The cause and its consequence in one frame.** The card out of the tin fills the rack (the
  // state) and the porter's route gains the board stop (the behaviour). Run it after `card-taken`
  // in the same browser so the save carries the find. `:1401`, `:1468`, `:1470`.
  // The entity is placed in the ruined wing for this still: at its spawn it stands 1.8 m in front of
  // this pose, sees the player and turns the frame into a caught frame. The card and the porter are
  // the subject; the entity is not in this relationship.
  { name: 'board-card', file: '49-board-card.png', query: '?shot=board-card&hold=430&place=-8,16', ready: SHOT_READY },
  // The pit from its own lip: the shaft, the ladder and the sump floor below, with the sodium
  // bulkhead and the plant's own parts. `:1455` the pit at the intake hall's level.
  { name: 'pit-shaft', file: '50-pit-shaft.png', query: '?shot=pit-shaft', ready: SHOT_READY },
];

const only = process.env.CIV_ONLY ? process.env.CIV_ONLY.split(',') : null;
const shots = only ? SHOTS.filter((shot) => only.includes(shot.name)) : SHOTS;
// A before/after pair is the same pose twice, so a run can prefix its files and keep both.
const prefix = process.env.CIV_PREFIX ?? '';
for (const shot of shots) shot.file = prefix + shot.file;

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
      await page.waitForFunction(() => !!document.querySelector('canvas#view'), null, { timeout: 20000 });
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
        interact: probe.__civInteractResult ?? null,
        entity: probe.__civEntity ?? null,
        // Where the entity's wall shadow stands in this frame, or `0` when no wall is in its reach:
        // a still that shows a patch can then say the page put it there.
        shadow: probe.__civEntityShadow ?? null,
      };
    });
    seen[shot.name] = hud;
    await page.screenshot({ path: join(outDir, shot.file) });
    console.log(
      `${shot.name} -> docs/evidence/${shot.file} hud-pos=${hud.pos} hud-state=${hud.state} lamp-first=${hud.lamps} save-bytes=${hud.save} interact=${hud.interact} entity=${
        hud.entity ? hud.entity.map((v) => v.toFixed(2)).join(',') : '-'}${
        hud.shadow ? ` shadow=${hud.shadow.map((v) => v.toFixed(2)).join(',')}` : ''}`,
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
