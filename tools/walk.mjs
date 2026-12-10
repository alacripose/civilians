// The walk measurement, kept as a probe: one second of a held W key, sampled every frame, in
// both the draw the page had (the step eye) and the draw the family controller asks for (the
// interpolated eye). The difference is a number, not an opinion.
//
// Stage: `contracts/civilians_game_contract.md:1316` (Phase 1). Movement is `:1320` and "movement
// respects geometry" is `:1331`. The port itself is `core/src/motion.rs`, read from
// `shploingus-clean/crates/voxel-client/src/motion.rs`.
//
// Run: `node tools/walk.mjs` with the page served (CIV_URL overrides the address).
import { chromium } from 'playwright';
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, '..');
const outDir = join(root, 'docs', 'evidence');
const base = process.env.CIV_URL ?? 'http://127.0.0.1:5181/civilians';

/// Metres per second the family controller settles at, `motion.rs::WALK_SPEED`.
const WALK_SPEED = 4.317;
/// The pose: the intake room, facing the way the body walks.
const AT = [0.0, 10.0, 0.0];
const SECONDS = 1.0;

/**
 * What the samples say: the frame delta, the distance the drawn eye moved, and the speed.
 *
 * `still_frames` is the stutter reading: a frame whose drawn eye did not move at all. The step
 * eye can only move on a 20 Hz step, so at 60 frames a second two of three frames are still.
 */
function summarise(samples) {
  const steps = [];
  for (let i = 1; i < samples.length; i += 1) {
    const a = samples[i - 1];
    const b = samples[i];
    steps.push(Math.hypot(b.x - a.x, b.y - a.y, b.z - a.z));
  }
  const mean = steps.reduce((n, d) => n + d, 0) / Math.max(1, steps.length);
  const variance =
    steps.reduce((n, d) => n + (d - mean) ** 2, 0) / Math.max(1, steps.length);
  const speeds = samples.map((s) => Math.hypot(s.vx, s.vz));
  const dts = samples.map((s) => s.dt).sort((a, b) => a - b);
  const distance = samples.length
    ? Math.hypot(
        samples[samples.length - 1].x - samples[0].x,
        samples[samples.length - 1].z - samples[0].z,
      )
    : 0;
  return {
    frames: samples.length,
    wall_seconds: samples.length
      ? (samples[samples.length - 1].t - samples[0].t) / 1000
      : 0,
    dt_min_ms: samples.length ? dts[0] * 1000 : 0,
    dt_median_ms: samples.length ? dts[Math.floor(dts.length / 2)] * 1000 : 0,
    dt_max_ms: samples.length ? dts[dts.length - 1] * 1000 : 0,
    distance_m: distance,
    mean_frame_step_m: mean,
    max_frame_step_m: steps.length ? Math.max(...steps) : 0,
    jitter_std_m: Math.sqrt(variance),
    still_frames: steps.filter((d) => d === 0).length,
    speed_first: speeds[0] ?? 0,
    speed_max: speeds.length ? Math.max(...speeds) : 0,
    speed_last: speeds[speeds.length - 1] ?? 0,
    walk_speed: WALK_SPEED,
  };
}

mkdirSync(outDir, { recursive: true });

const browser = await chromium.launch({
  channel: 'msedge',
  headless: true,
  args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--hide-scrollbars'],
});

const runs = {};
try {
  // A small viewport, because the software renderer in a headless run is the frame-rate
  // limit: at 1280x720 it draws about 18 frames a second, which is too close to the 20 Hz
  // step to show the difference the drawn eye makes.
  const page = await browser.newPage({ viewport: { width: 640, height: 360 }, deviceScaleFactor: 1 });
  const problems = [];
  page.on('pageerror', (err) => problems.push(String(err)));
  page.on('console', (msg) => {
    if (msg.type() === 'error') problems.push(msg.text());
  });
  await page.goto(`${base}/`, { waitUntil: 'load' });
  await page.waitForFunction('typeof window.__civRecord === "function"', null, { timeout: 20000 });

  const order = [
    { key: 'step_eye', legacy: true, file: '12-motion-before-step-eye.png' },
    { key: 'drawn_eye', legacy: false, file: '13-motion-after-drawn-eye.png' },
  ];
  for (const run of order) {
    const samples = await page.evaluate(
      ([seconds, legacy, at]) => window.__civRecord(seconds, legacy, at),
      [SECONDS, run.legacy, AT],
    );
    runs[run.key] = { summary: summarise(samples), samples };
    await page.screenshot({ path: join(outDir, run.file) });
    const s = runs[run.key].summary;
    console.log(
      `${run.key}: frames=${s.frames} dt=${s.dt_median_ms.toFixed(1)}ms ` +
        `distance=${s.distance_m.toFixed(3)}m still=${s.still_frames} ` +
        `jitter=${s.jitter_std_m.toFixed(4)}m speed=${s.speed_last.toFixed(3)}m/s ` +
        `walk=${WALK_SPEED} -> docs/evidence/${run.file}`,
    );
  }

  const report = {
    base,
    pose: { x: AT[0], z: AT[1], yaw: AT[2] },
    seconds: SECONDS,
    walk_speed: WALK_SPEED,
    transport: new URL(base).protocol,
    runs,
    problems,
  };
  writeFileSync(join(outDir, 'motion-walk.json'), `${JSON.stringify(report, null, 2)}\n`);
  console.log('wrote docs/evidence/motion-walk.json');
  if (problems.length) {
    console.error('page reported errors:');
    for (const p of problems) console.error(`  ${p}`);
    process.exitCode = 1;
  }
} finally {
  await browser.close();
}
