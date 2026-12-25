import './primer.mjs';
import { build, minifySync } from 'vite';
import react from '@vitejs/plugin-react';
import tailwindcss from '@tailwindcss/vite';
import postcss from 'postcss';
import fs from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

function minifyCss(src) {
  const root = postcss.parse(src.replaceAll('\r\n', '\n'));
  root.walkComments((c) => {
    if (!c.text.startsWith('!') && c.text.trim() !== '@texel-presets') c.remove();
  });
  root.walk((node) => {
    node.raws.before = '';
    if ('between' in node.raws) node.raws.between = node.type === 'decl' ? ':' : '';
    if ('after' in node.raws) node.raws.after = '';
    if ('afterName' in node.raws && node.type === 'atrule') node.raws.afterName = ' ';
    if (node.type === 'rule') {
      node.selector = node.selector.replace(/\s*\n\s*/g, ' ').replace(/\s*,\s*/g, ',');
      node.raws.semicolon = false;
    } else if (node.type === 'decl') {
      node.value = node.value.replace(/\s*\n\s*/g, ' ').replace(/\s{2,}/g, ' ').trim();
    }
  });
  return root.toString();
}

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

// 5. Copy/minify static browser assets (graph-canvas.js, presets.css, favicon.svg) -> dist/assets/
const staticDir = path.resolve(clientRoot, 'static');
for (const file of await fs.readdir(staticDir)) {
  const srcPath = path.resolve(staticDir, file);
  const dstPath = path.resolve(outDir, file);
  if (file.endsWith('.js')) {
    const raw = await fs.readFile(srcPath, 'utf8');
    const result = minifySync(file, raw);
    if (result.errors?.length) throw new Error(`Failed to minify ${file}: ${result.errors[0].message}`);
    await fs.writeFile(dstPath, result.code);
  } else if (file.endsWith('.css')) {
    const raw = await fs.readFile(srcPath, 'utf8');
    await fs.writeFile(dstPath, minifyCss(raw));
  } else {
    await fs.copyFile(srcPath, dstPath);
  }
}

const {themePresets} = await import('../dist/types.js');
const themesDir = path.resolve(outDir,'../themes');
await fs.mkdir(themesDir,{recursive:true});
for (const id of Object.keys(themePresets)) {
  const {default: theme} = await import(`../../theme-${id}/index.js`);
  if (theme.id !== id || !(theme.stylesheet instanceof URL) || typeof theme.css !== 'string' || !theme.css) {
    throw new Error('Invalid bundled theme '+id);
  }
  await fs.writeFile(path.join(themesDir,id+'.css'), minifyCss(theme.css));
  if (id !== 'github' && id !== 'folio') {
    await fs.writeFile(path.join(themesDir,id+'.js'),"export default '"+id+"';\n");
    await fs.writeFile(path.join(themesDir,id+'.d.ts'),"declare const preset: '"+id+"';\nexport default preset;\n");
  }
}

console.log('Built Texel client assets into', outDir);
