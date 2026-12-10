import { defineConfig } from 'vite';

// The page is published under /civilians/, so the build carries that prefix on
// every URL it emits; the wasm URL in src/main.ts is built from BASE_URL and
// follows it. The library build emits one module named game.js, which is the
// script the generated page links, and tools/stage.mjs puts it beside that page.
export default defineConfig(({ command }) => ({
  base: command === 'build' ? '/civilians/' : '/',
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
}));
