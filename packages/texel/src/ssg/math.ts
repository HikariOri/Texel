import fs from 'node:fs';
import path from 'node:path';
import { createRequire } from 'node:module';
import type { BlockIrV3, InlineIrV3, ResolvedTexelConfig, SiteIrV3 } from '../types.js';

const require = createRequire(import.meta.url);

/** Discover math in nested content before copying local runtime assets. */
export function prepareMath(siteIr: SiteIrV3) {
  let hasMath = false;
  const collectInlines = (inlines: InlineIrV3[]) => {
    for (const i of inlines) {
      if (i.kind === 'math') {
        hasMath = true;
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
          hasMath = true;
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

  const collectTitle = (inlines?: InlineIrV3[] | null) => {
    if (inlines && inlines.length > 0) collectInlines(inlines);
  };
  const collectChapter = (c: {
    title_inlines?: InlineIrV3[] | null;
    intro_blocks: BlockIrV3[];
    sections: { title_inlines?: InlineIrV3[] | null; blocks: BlockIrV3[] }[];
    toc: { title_inlines?: InlineIrV3[] | null }[];
  }) => {
    collectTitle(c.title_inlines);
    collectBlocks(c.intro_blocks);
    for (const s of c.sections) {
      collectTitle(s.title_inlines);
      collectBlocks(s.blocks);
    }
    for (const t of c.toc) collectTitle(t.title_inlines);
  };

  for (const w of siteIr.works) {
    collectTitle(w.meta.title_inlines);
    if (w.kind === 'book') {
      collectBlocks(w.intro_blocks);
      for (const p of w.parts) {
        collectTitle(p.title_inlines);
        collectBlocks(p.intro_blocks);
        for (const c of p.chapters) collectChapter(c);
      }
      for (const c of w.chapters) collectChapter(c);
      for (const c of w.appendices) collectChapter(c);
    } else {
      for (const t of w.toc) collectTitle(t.title_inlines);
      collectBlocks(w.blocks);
    }
  }
  if (siteIr.about) {
    collectTitle(siteIr.about.title_inlines);
    for (const t of siteIr.about.toc) collectTitle(t.title_inlines);
    collectBlocks(siteIr.about.blocks);
  }

  return { hasMath };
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
    fs.copyFileSync(path.join(katexDist, 'katex.min.js'), path.join(outKatex, 'katex.min.js'));
    const fontsDir = path.join(katexDist, 'fonts');
    for (const f of fs.readdirSync(fontsDir)) {
      if (f.endsWith('.woff2')) {
        fs.copyFileSync(path.join(fontsDir, f), path.join(outFonts, f));
      }
    }
  } else {
    const outMj = path.join(stagingDir, 'assets', 'mathjax');
    fs.mkdirSync(outMj, { recursive: true });
    // Prefer the self-contained `@mathjax/mathjax-tex-font/tex-mml-svg-mathjax-tex.js`
    // bundle which embeds all TeX SVG font glyphs locally with zero CDN fetches.
    const bundleSrc = require.resolve('@mathjax/mathjax-tex-font/tex-mml-svg-mathjax-tex.js');
    fs.copyFileSync(bundleSrc, path.join(outMj, 'tex-svg.js'));
  }
}
