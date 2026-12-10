import { defineConfig } from 'vite';

// **One base, and it is relative.** The page is published under /civilians/, so a
// relative base resolves every emitted URL against whatever path the page is served at:
// /civilians/game.js on the live site, and /game.js when the built folder is served at its
// root. An absolute /civilians/ prefix made the built folder unservable anywhere else, and
// the only ways around that were a copy or a rewriting server, which the family refuses.
// The wasm URL in src/main.ts is built from BASE_URL and follows the same rule.
export default defineConfig({
  base: './',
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
