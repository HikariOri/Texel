import crypto from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { createRequire } from 'node:module';
import { pathToFileURL } from 'node:url';
import katex from 'katex';
import type { BlockIrV3, InlineIrV3, ResolvedTexelConfig, SiteIrV3 } from '../types.js';

const require = createRequire(import.meta.url);

export interface MathPrecompileMap {
  /** Key: `D:<tex>` for display, `I:<tex>` for inline -> precompiled HTML/SVG */
  rendered: Map<string, string>;
  /** True when the site contains at least one math expression. */
  hasMath: boolean;
}

export function mathKey(tex: string, display: boolean): string {
  return `${display ? 'D' : 'I'}:${tex}`;
}

/**
 * Collect every unique TeX expression in `siteIr` and precompile locally using
 * `pnpm`-installed `katex` or `mathjax` when `math.mode === 'static'`.
 * Caches validated outputs under `.texel/cache/math-v2/` by content hash.
 */
export async function prepareMath(
  siteIr: SiteIrV3,
  config: ResolvedTexelConfig,
  projectRoot: string,
  noCache: boolean,
): Promise<MathPrecompileMap> {
  const unique = new Map<string, { tex: string; display: boolean }>();
  const collectInlines = (inlines: InlineIrV3[]) => {
    for (const i of inlines) {
      if (i.kind === 'math') {
        const k = mathKey(i.tex, false);
        if (!unique.has(k)) unique.set(k, { tex: i.tex, display: false });
      } else if (i.kind === 'emphasis' || i.kind === 'strong' || i.kind === 'strikethrough' || i.kind === 'link') {
        collectInlines(i.children);
      }
    }
  };
  const collectBlocks = (blocks: BlockIrV3[]) => {
    for (const b of blocks) {
      switch (b.kind) {
        case 'paragraph':
          collectInlines(b.inlines);
          break;
        case 'heading':
          collectInlines(b.inlines);
          break;
        case 'equation': {
          const k = mathKey(b.tex, true);
          if (!unique.has(k)) unique.set(k, { tex: b.tex, display: true });
          break;
        }
        case 'environment':
          if (b.meta.title) collectInlines(b.meta.title);
          collectBlocks(b.body);
          break;
        case 'callout':
          collectInlines(b.title);
          collectBlocks(b.body);
          break;
        case 'tabs':
          for (const it of b.items) {
            collectInlines(it.title);
            collectBlocks(it.blocks);
          }
          break;
        case 'table':
          collectInlines(b.caption);
          for (const c of b.header) collectInlines(c);
          for (const r of b.rows) for (const c of r) collectInlines(c);
          break;
        case 'figure':
          collectInlines(b.caption);
          break;
        case 'figure_group':
          collectInlines(b.caption);
          for (const f of b.figures) collectInlines(f.caption);
          break;
        case 'list':
          for (const it of b.items) collectBlocks(it.blocks);
          break;
        case 'quote':
        case 'footnote':
          collectBlocks(b.body);
          break;
        default:
          break;
      }
    }
  };

  for (const w of siteIr.works) {
    if (w.kind === 'book') {
      collectBlocks(w.intro_blocks);
      for (const p of w.parts) {
        collectBlocks(p.intro_blocks);
        for (const c of p.chapters) {
          collectBlocks(c.intro_blocks);
          for (const s of c.sections) collectBlocks(s.blocks);
        }
      }
      for (const c of w.chapters) {
        collectBlocks(c.intro_blocks);
        for (const s of c.sections) collectBlocks(s.blocks);
      }
      for (const c of w.appendices) {
        collectBlocks(c.intro_blocks);
        for (const s of c.sections) collectBlocks(s.blocks);
      }
    } else {
      collectBlocks(w.blocks);
    }
  }
  if (siteIr.about) collectBlocks(siteIr.about.blocks);

  const hasMath = unique.size > 0;
  const rendered = new Map<string, string>();
  if (!hasMath || config.math.mode !== 'static') {
    return { rendered, hasMath };
  }

  const cacheDir = path.join(projectRoot, '.texel', 'cache', 'math-v2');
  const configSig = JSON.stringify({
    v: 1,
    renderer: config.math.renderer,
    font: config.math.font,
    strict: config.math.strict,
    macros: config.math.macros,
  });

  const missing: { key: string; hash: string; tex: string; display: boolean }[] = [];
  for (const [k, item] of unique.entries()) {
    const hash = crypto
      .createHash('sha256')
      .update(configSig)
      .update('\0')
      .update(k)
      .digest('hex')
      .slice(0, 24);
    const cacheFile = path.join(cacheDir, `${hash}.html`);
    if (!noCache && fs.existsSync(cacheFile)) {
      rendered.set(k, fs.readFileSync(cacheFile, 'utf8'));
    } else {
      missing.push({ key: k, hash, tex: item.tex, display: item.display });
    }
  }

  if (missing.length > 0) {
    fs.mkdirSync(cacheDir, { recursive: true });
    if (config.math.renderer === 'katex') {
      const baseMacros: Record<string, string> = Object.create(null);
      for (const [mk, mv] of Object.entries(config.math.macros)) {
        const bare = mk.replace(/^\\+/, '');
        if (bare) baseMacros[`\\${bare}`] = mv;
      }
      for (const item of missing) {
        const html = katex.renderToString(item.tex, {
          displayMode: item.display,
          trust: false,
          strict: config.math.strict ? 'error' : 'ignore',
          maxExpand: 1000,
          throwOnError: true,
          macros: { ...baseMacros },
        });
        rendered.set(item.key, html);
        fs.writeFileSync(path.join(cacheDir, `${item.hash}.html`), html, 'utf8');
      }
    } else {
      const batch = await renderMathJaxStatic(missing, config.math.macros, config.math.font);
      for (const item of missing) {
        const svg = batch.get(item.key);
        if (!svg) {
          throw new Error(`MathJax static precompilation failed for expression: ${item.tex}`);
        }
        rendered.set(item.key, svg);
        fs.writeFileSync(path.join(cacheDir, `${item.hash}.html`), svg, 'utf8');
      }
    }
  }

  return { rendered, hasMath };
}

let mathJaxInitPromise: Promise<unknown> | null = null;
let mathJaxFontInitialized: string | null = null;

async function renderMathJaxStatic(
  items: { key: string; tex: string; display: boolean }[],
  rawMacros: Record<string, string>,
  font: 'newcm' | 'tex',
): Promise<Map<string, string>> {
  // Always use `mathjax-tex` if `mathjax-newcm` is not installed locally.
  const mjPkgPath = require.resolve('mathjax');
  const mjRequire = createRequire(mjPkgPath);
  let resolvedFont = font === 'newcm' ? 'mathjax-newcm' : 'mathjax-tex';
  if (resolvedFont === 'mathjax-newcm') {
    try {
      mjRequire.resolve('@mathjax/mathjax-newcm-font/package.json');
    } catch {
      resolvedFont = 'mathjax-tex';
    }
  }

  // eslint-disable-next-line @typescript-eslint/no-explicit-any
  const MathJax = require('mathjax') as any;
  const normalizedMacros: Record<string, string> = Object.create(null);
  for (const [k, v] of Object.entries(rawMacros)) {
    const bare = k.replace(/^\\+/, '');
    if (bare) normalizedMacros[bare] = v;
  }
  if (!mathJaxInitPromise || mathJaxFontInitialized !== resolvedFont) {
    mathJaxFontInitialized = resolvedFont;
    mathJaxInitPromise = MathJax.init({
      loader: {
        require: (file: string) =>
          import(pathToFileURL(path.isAbsolute(file) ? file : mjRequire.resolve(file)).href),
        load: ['input/tex-base', '[tex]/ams', '[tex]/newcommand', '[tex]/configmacros', 'output/svg'],
      },
      tex: {
        packages: ['base', 'ams', 'newcommand', 'configmacros'],
        tags: 'none',
        macros: normalizedMacros,
      },
      output: { font: resolvedFont },
      svg: {
        fontCache: 'none',
        linebreaks: { inline: false },
      },
    });
  }
  await mathJaxInitPromise;

  const macroPreamble = Object.entries(normalizedMacros)
    .map(([k, v]) => `\\def\\${k}{${v}}`)
    .join('');

  const adaptor = MathJax.startup.adaptor;
  const out = new Map<string, string>();
  for (const item of items) {
    if (typeof MathJax.texReset === 'function') MathJax.texReset();
    const expr = macroPreamble ? `${macroPreamble}${item.tex}` : item.tex;
    const node = await MathJax.tex2svgPromise(expr, { display: item.display });
    const outer: string = adaptor.outerHTML(node);
    if (outer.includes('data-mml-node="merror"')) {
      throw new Error(`MathJax TeX error in expression: ${item.tex}`);
    }
    const match = outer.match(/<svg[\s\S]*<\/svg>/);
    if (!match) {
      throw new Error(`MathJax produced no <svg> for expression: ${item.tex}`);
    }
    out.set(item.key, match[0]);
  }
  return out;
}

/**
 * Copy required local math runtime/CSS/fonts from `node_modules` into `<staging>/assets/`
 * so the generated site works 100% offline with ZERO CDN requests!
 */
export function emitLocalMathAssets(
  stagingDir: string,
  config: ResolvedTexelConfig,
  hasMath: boolean,
): void {
  if (!hasMath) return;

  if (config.math.renderer === 'katex') {
    const katexDist = path.dirname(require.resolve('katex/dist/katex.min.css'));
    const outKatex = path.join(stagingDir, 'assets', 'katex');
    const outFonts = path.join(outKatex, 'fonts');
    fs.mkdirSync(outFonts, { recursive: true });
    fs.copyFileSync(path.join(katexDist, 'katex.min.css'), path.join(outKatex, 'katex.min.css'));
    const copyTex = path.join(katexDist, 'contrib', 'copy-tex.min.js');
    if (fs.existsSync(copyTex)) {
      fs.copyFileSync(copyTex, path.join(outKatex, 'copy-tex.min.js'));
    }
    if (config.math.mode === 'dynamic') {
      fs.copyFileSync(path.join(katexDist, 'katex.min.js'), path.join(outKatex, 'katex.min.js'));
    }
    const fontsDir = path.join(katexDist, 'fonts');
    for (const f of fs.readdirSync(fontsDir)) {
      if (f.endsWith('.woff2')) {
        fs.copyFileSync(path.join(fontsDir, f), path.join(outFonts, f));
      }
    }
  } else if (config.math.mode === 'dynamic') {
    const outMj = path.join(stagingDir, 'assets', 'mathjax');
    fs.mkdirSync(outMj, { recursive: true });
    // Prefer the self-contained `@mathjax/mathjax-tex-font/tex-mml-svg-mathjax-tex.js`
    // bundle which embeds all TeX SVG font glyphs locally with zero CDN fetches.
    let bundleSrc: string;
    try {
      bundleSrc = require.resolve('@mathjax/mathjax-tex-font/tex-mml-svg-mathjax-tex.js');
    } catch {
      const mjDir = path.dirname(require.resolve('mathjax/package.json'));
      bundleSrc = path.join(mjDir, 'tex-svg.js');
    }
    fs.copyFileSync(bundleSrc, path.join(outMj, 'tex-svg.js'));
  }
}
