import { build } from 'vite';
import react from '@vitejs/plugin-react';
import tailwindcss from '@tailwindcss/vite';
import path from 'node:path';
import fs from 'node:fs/promises';
import { fileURLToPath } from 'node:url';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const webRoot = path.resolve(__dirname, '..');
const outDir = path.resolve(webRoot, '../crates/render-html/assets/built');

await fs.mkdir(outDir, { recursive: true });
for (const f of ['theme.css', 'theme.js', 'texel.js', 'graph.js', '__css_entry_unused.js']) {
  await fs.rm(path.resolve(outDir, f), { force: true }).catch(() => {});
}

const sharedDefine = {
  'process.env.NODE_ENV': JSON.stringify('production'),
};

// 1. Build Tailwind v4 + theme CSS bundle -> crates/render-html/assets/built/theme.css
await build({
  configFile: false,
  root: webRoot,
  logLevel: 'info',
  plugins: [tailwindcss()],
  build: {
    outDir,
    emptyOutDir: false,
    minify: true,
    rollupOptions: {
      input: path.resolve(webRoot, 'src/styles/main.css'),
      output: {
        assetFileNames: 'theme.css',
        entryFileNames: '__css_entry_unused.js',
      },
    },
  },
});
await fs.rm(path.resolve(outDir, '__css_entry_unused.js'), { force: true });

// 2. Build pre-paint theme/font/sidebar bootstrapper -> theme.js (IIFE)
await build({
  configFile: false,
  root: webRoot,
  logLevel: 'info',
  define: sharedDefine,
  build: {
    outDir,
    emptyOutDir: false,
    minify: true,
    lib: {
      entry: path.resolve(webRoot, 'src/theme-init.ts'),
      name: 'TexelThemeInit',
      formats: ['iife'],
      fileName: () => 'theme.js',
    },
  },
});

// 3. Build React reader islands & DOM runtime -> texel.js (IIFE, works on file:// & strict CSP)
await build({
  configFile: false,
  root: webRoot,
  logLevel: 'info',
  plugins: [react()],
  define: sharedDefine,
  build: {
    outDir,
    emptyOutDir: false,
    minify: true,
    lib: {
      entry: path.resolve(webRoot, 'src/entries/texel.tsx'),
      name: 'TexelReaderApp',
      formats: ['iife'],
      fileName: () => 'texel.js',
    },
  },
});

// 4. Build Knowledge Graph controller -> graph.js (IIFE)
await build({
  configFile: false,
  root: webRoot,
  logLevel: 'info',
  define: sharedDefine,
  build: {
    outDir,
    emptyOutDir: false,
    minify: true,
    lib: {
      entry: path.resolve(webRoot, 'src/entries/graph.ts'),
      name: 'TexelGraphApp',
      formats: ['iife'],
      fileName: () => 'graph.js',
    },
  },
});

console.log('Built Texel web UI assets into', outDir);
