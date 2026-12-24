import './primer.mjs';
import { build } from 'vite';
import react from '@vitejs/plugin-react';
import tailwindcss from '@tailwindcss/vite';
import fs from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const pkgRoot = path.resolve(__dirname, '..');
const clientRoot = path.resolve(pkgRoot, 'client');
const outDir = path.resolve(pkgRoot, 'dist', 'assets');

await fs.mkdir(outDir, { recursive: true });
for (const f of ['theme.css', 'theme.js', 'texel.js', 'graph.js', '__css_entry_unused.js']) {
  await fs.rm(path.resolve(outDir, f), { force: true }).catch(() => {});
}

const sharedDefine = {
  'process.env.NODE_ENV': JSON.stringify('production'),
};

// 1. Build Tailwind v4 + theme CSS bundle -> dist/assets/theme.css
await build({
  configFile: false,
  root: clientRoot,
  logLevel: 'info',
  plugins: [tailwindcss()],
  build: {
    outDir,
    emptyOutDir: false,
    minify: true,
    rollupOptions: {
      input: path.resolve(clientRoot, 'src/styles/main.css'),
      output: {
        assetFileNames: 'theme.css',
        entryFileNames: '__css_entry_unused.js',
      },
    },
  },
});
await fs.rm(path.resolve(outDir, '__css_entry_unused.js'), { force: true });

// 2. Build pre-paint theme/font/sidebar bootstrapper -> dist/assets/theme.js (IIFE)
await build({
  configFile: false,
  root: clientRoot,
  logLevel: 'info',
  define: sharedDefine,
  build: {
    outDir,
    emptyOutDir: false,
    minify: true,
    lib: {
      entry: path.resolve(clientRoot, 'src/theme-init.ts'),
      name: 'TexelThemeInit',
      formats: ['iife'],
      fileName: () => 'theme.js',
    },
  },
});

// 3. Build React 19 reader islands & DOM runtime -> dist/assets/texel.js (IIFE)
await build({
  configFile: false,
  root: clientRoot,
  logLevel: 'info',
  plugins: [react()],
  define: sharedDefine,
  build: {
    outDir,
    emptyOutDir: false,
    minify: true,
    lib: {
      entry: path.resolve(clientRoot, 'src/entries/texel.tsx'),
      name: 'TexelReaderApp',
      formats: ['iife'],
      fileName: () => 'texel.js',
    },
  },
});

// 4. Build Knowledge Graph controller -> dist/assets/graph.js (IIFE)
await build({
  configFile: false,
  root: clientRoot,
  logLevel: 'info',
  define: sharedDefine,
  build: {
    outDir,
    emptyOutDir: false,
    minify: true,
    lib: {
      entry: path.resolve(clientRoot, 'src/entries/graph.ts'),
      name: 'TexelGraphApp',
      formats: ['iife'],
      fileName: () => 'graph.js',
    },
  },
});

// 5. Copy uncompiled static browser assets (graph-canvas.js, favicon.svg) -> dist/assets/
const staticDir = path.resolve(clientRoot, 'static');
for (const file of await fs.readdir(staticDir)) {
  await fs.copyFile(path.resolve(staticDir, file), path.resolve(outDir, file));
}

const {themePresets} = await import('../dist/types.js');
const themesDir = path.resolve(outDir,'../themes');
await fs.mkdir(themesDir,{recursive:true});
for (const id of Object.keys(themePresets)) {
  const {default: theme} = await import(`../../theme-${id}/index.js`);
  if (theme.id !== id || !(theme.stylesheet instanceof URL) || typeof theme.css !== 'string' || !theme.css) {
    throw new Error('Invalid bundled theme '+id);
  }
  await fs.writeFile(path.join(themesDir,id+'.css'),theme.css);
  if (id !== 'github' && id !== 'folio') {
    await fs.writeFile(path.join(themesDir,id+'.js'),"export default '"+id+"';\n");
    await fs.writeFile(path.join(themesDir,id+'.d.ts'),"declare const preset: '"+id+"';\nexport default preset;\n");
  }
}

console.log('Built Texel client assets into', outDir);
