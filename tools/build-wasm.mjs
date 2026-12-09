// Build the Rust core to wasm and publish it next to the page.
//
// Everything stays inside the project: cargo's temp files are pointed at
// .tmp/ so nothing lands on C:.

import { copyFileSync, mkdirSync, statSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, '..');
const tmp = join(root, '.tmp');
const target = 'wasm32-unknown-unknown';
const artifact = join(root, 'core', 'target', target, 'release', 'civilians_core.wasm');
const outDir = join(root, 'public');
const out = join(outDir, 'civilians_core.wasm');

mkdirSync(tmp, { recursive: true });
mkdirSync(outDir, { recursive: true });

const env = { ...process.env, TMP: tmp, TEMP: tmp, TMPDIR: tmp };
const build = spawnSync(
  'cargo',
  ['build', '--release', '--target', target, '--manifest-path', join(root, 'core', 'Cargo.toml')],
  { cwd: root, env, stdio: 'inherit' },
);

if (build.status !== 0) {
  console.error(`cargo build failed with status ${build.status}`);
  process.exit(build.status ?? 1);
}

copyFileSync(artifact, out);
const bytes = statSync(out).size;
console.log(`core -> public/civilians_core.wasm (${bytes} bytes)`);
if (bytes < 10_000) {
  console.error('wasm looks too small to contain the level');
  process.exit(1);
}
