// The material table, read from the `.vmat` files themselves so it cannot drift from them.
//
// Usage: node tools/materials-table.mjs > docs/evidence/phase8-materials-table.md
//
// The columns are the settings the family reader reads (`alacripose-landing/tools/build_npr_materials.py`):
// its channel map, its `F_USE_NPR_LIGHTING` flag, and the vectors it copies into `params`.

import { readdirSync, readFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const dir = join(root, 'materials');

function parse(text) {
  const props = {};
  for (const line of text.split(/\r?\n/)) {
    const quoted = /^\s*"?([A-Za-z_][A-Za-z0-9_ ]*?)"?\s+"([^"]*)"/.exec(line);
    if (quoted) {
      props[quoted[1]] = quoted[2];
      continue;
    }
    const bare = /^\s*([A-Za-z_][A-Za-z0-9_]*)\s+([-\d.]+)\s*$/.exec(line);
    if (bare) props[bare[1]] = bare[2];
  }
  return props;
}

const short = (value) => (value ?? '—').replace('materials/', '');
const vec = (value) => {
  const m = /^\[([-\d. ]+)\]$/.exec(value ?? '');
  if (!m) return null;
  return m[1].trim().split(/\s+/).map(Number);
};
const tint = (value) => {
  const v = vec(value);
  return v ? v.slice(0, 3).map((n) => n.toFixed(2)).join('/') : '—';
};

const names = readdirSync(dir)
  .filter((n) => n.endsWith('.vmat'))
  .sort();

const columns = [
  ['surface', (n) => n],
  ['F_USE_NPR_LIGHTING', (n, p) => p.F_USE_NPR_LIGHTING ?? '—'],
  ['F_SOLID_COLOR_OUTLINE', (n, p) => p.F_SOLID_COLOR_OUTLINE ?? '—'],
  ['g_vColorTint1 (sRGB)', (n, p) => tint(p.g_vColorTint1)],
  ['TextureColor1', (n, p) => short(p.TextureColor1)],
  ['TextureNormal1', (n, p) => short(p.TextureNormal1)],
  ['TextureRoughness1', (n, p) => short(p.TextureRoughness1)],
  ['TextureMetalness1', (n, p) => tint(p.TextureMetalness1)],
  ['TextureAmbientOcclusion1', (n, p) => short(p.TextureAmbientOcclusion1)],
  ['TextureTintMask1', (n, p) => short(p.TextureTintMask1)],
  ['TextureRimLightMask1', (n, p) => short(p.TextureRimLightMask1)],
  ['TextureNprOutlineMask1', (n, p) => short(p.TextureNprOutlineMask1)],
  ['g_vSolidOutlineTint', (n, p) => tint(p.g_vSolidOutlineTint)],
  ['TextureSelfIllumMask1', (n, p) => short(p.TextureSelfIllumMask1)],
  ['g_flSelfIllumScale1', (n, p) => p.g_flSelfIllumScale1 ?? '—'],
];

const rows = names.map((name) => ({ name, props: parse(readFileSync(join(dir, name), 'utf8')) }));

console.log('# Civilians materials, read from the .vmat files');
console.log('');
console.log(
  'One row per `.vmat`; the columns are the settings the family reader reads (`alacripose-landing/tools/build_npr_materials.py`: its `CHANNEL_MAP`, `F_USE_NPR_LIGHTING`, and the tint vectors it copies into `params`). `TextureMetalness1` and `g_vSolidOutlineTint` are shown as r/g/b. Regenerate with `node tools/materials-table.mjs`.',
);
console.log('');
console.log(`| ${columns.map(([h]) => h).join(' | ')} |`);
console.log(`|${columns.map(() => '---').join('|')}|`);
for (const { name, props } of rows) {
  console.log(`| ${columns.map(([, get]) => get(name, props)).join(' | ')} |`);
}
console.log('');
console.log(`Rows: ${rows.length}.`);
