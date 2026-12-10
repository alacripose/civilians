import { copyFileSync, mkdirSync, readFileSync, readdirSync, statSync } from 'node:fs';
import { join } from 'node:path';
import { defineConfig } from 'vite';

// The `.vmat` files and their textures are the level's material source, so they are served as they
// are authored: `/materials/...` in dev, and copied beside `game.js` on build. They are not
// imported through the bundler, because a `.vmat` is a document the page reads at run time and not
// a module (`src/vmat.ts`).
const MIME: Record<string, string> = {
  '.vmat': 'text/plain; charset=utf-8',
  '.png': 'image/png',
};

function materials() {
  return {
    name: 'civilians-materials',
    configureServer(server: { middlewares: { use: (fn: (req: any, res: any, next: () => void) => void) => void } }) {
      server.middlewares.use((req, res, next) => {
        const url = String(req.url ?? '').split('?')[0];
        if (!url.startsWith('/materials/') || url.includes('..')) {
          next();
          return;
        }
        const file = join(process.cwd(), url.slice(1));
        if (!statSync(file, { throwIfNoEntry: false })?.isFile()) {
          next();
          return;
        }
        res.setHeader('Content-Type', MIME[file.slice(file.lastIndexOf('.'))] ?? 'application/octet-stream');
        res.end(readFileSync(file));
      });
    },
    closeBundle() {
      const from = join(process.cwd(), 'materials');
      const to = join(process.cwd(), 'dist', 'materials');
      const walk = (dir: string, rel = '') => {
        for (const entry of readdirSync(dir, { withFileTypes: true })) {
          const src = join(dir, entry.name);
          if (entry.isDirectory()) {
            mkdirSync(join(to, rel, entry.name), { recursive: true });
            walk(src, join(rel, entry.name));
            continue;
          }
          mkdirSync(join(to, rel), { recursive: true });
          copyFileSync(src, join(to, rel, entry.name));
        }
      };
      walk(from);
    },
  };
}

// **One base, and it is relative.** The page is published under /civilians/, so a
// relative base resolves every emitted URL against whatever path the page is served at:
// /civilians/game.js on the live site, and /game.js when the built folder is served at its
// root. An absolute /civilians/ prefix made the built folder unservable anywhere else, and
// the only ways around that were a copy or a rewriting server, which the family refuses.
// The wasm URL in src/main.ts is built from BASE_URL and follows the same rule.
export default defineConfig({
  base: './',
  plugins: [materials()],
  server: { host: '127.0.0.1', port: 5173, strictPort: true },
  preview: { host: '127.0.0.1', port: 4173, strictPort: true },
  build: {
    target: 'es2022',
    outDir: 'dist',
    emptyOutDir: true,
    assetsDir: '.',
    lib: {
      entry: 'src/main.ts',
      formats: ['es'],
      fileName: () => 'game.js',
    },
  },
});
