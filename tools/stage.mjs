
import { copyFileSync, mkdirSync, readdirSync, statSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const dist = join(root, 'dist');

mkdirSync(dist, { recursive: true });

const fromWeb = readdirSync(join(root, 'web')).filter(
  (name) => name.endsWith('.css') || name.startsWith('contour') || name === 'index.html',
);
const fromPublic = readdirSync(join(root, 'public')).filter((name) => name.endsWith('.wasm'));

const files = [
  ...fromWeb.map((name) => [join(root, 'web', name), join(dist, name)]),
  ...fromPublic.map((name) => [join(root, 'public', name), join(dist, name)]),
];

for (const [from, to] of files) {
  copyFileSync(from, to);
  console.log(`staged ${from.slice(root.length + 1)} -> dist/${to.slice(dist.length + 1)} (${statSync(to).size} bytes)`);
}
