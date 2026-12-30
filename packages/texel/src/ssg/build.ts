import { pageLanguage } from './ui-language.js';
import { publicationFeeds } from './publication.js';
import { readerIndex } from './reading.js';
import { blogIndex } from './blog.js';
import crypto from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import React from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { ConfigError, extractEngineConfig, loadConfig } from '../config.js';
import { applyThemes, prepareThemes } from './theme-runtime.js';
import { invokeEngine } from '../engine.js';
import { createI18n, resolveLocale } from '../i18n.js';
import type {
  AssetsManifestV3,
  BookWorkIrV3,
  ChapterIrV3,
  CompilerMode,
  DiagnosticsReportV3,
  GraphV3,
  ResolvedTexelConfig,
  SearchIndexV3,
  SiteIrV3,
} from '../types.js';
import { RenderBlocks, StyledSpans, type RenderCtx } from './blocks.js';
import { prepareCodeHighlights } from './highlight.js';
import { emitLocalMathAssets, prepareMath } from './math.js';
import {
  renderAboutPage,
  renderArchivesPage,
  renderBlogArticlePage,
  renderBlogFeedPage,
  renderBlogGroups,
  renderBookChapterPage,
  renderBookHomePage,
  renderBookPartPage,
  renderBookReferencesPage,
  renderBookshelfPage,
  renderGraphPage,
  renderHomePage,
  renderTagsPage,
  type PageRenderEnv,
} from './pages.js';
import { SiteRouter } from './router.js';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const PKG_ASSETS_DIR = path.resolve(__dirname, '../assets');

export interface BuildOptions {
  onStage?: (stage: 'compile' | 'prepare' | 'render' | 'publish') => void;
  outDir?: string;
  execute?: boolean;
  noCache?: boolean;
  includeDrafts?: boolean;
  compilerMode?: CompilerMode;
  jobs?: number;
  locale?: string;
}

export interface BuildResult {
  ok: boolean;
  exitCode: number;
  outDir: string;
  pageCount: number;
  assetCount: number;
  mathRenderer: ResolvedTexelConfig['math']['renderer'];
  diagnostics: DiagnosticsReportV3;
  locale: string;
}

export interface RenderFromIrOptions {
  onStage?: BuildOptions['onStage'];
  outDir?: string;
  noCache?: boolean;
  locale?: string;
  diagnostics?: DiagnosticsReportV3;
}

/**
 * Full Texel v2 two-stage SSG build:
 * Stage 1: Rust `texel-engine compile` -> `.texel/ir/` pure JSON IR v3 + sanitized assets
 * Stage 2: Node + React 19 SSG + Shiki + pnpm local KaTeX/MathJax -> atomic `site.output`
 */
export async function buildSite(
  projectRoot: string,
  opts: BuildOptions = {},
): Promise<BuildResult> {
  const absRoot = path.resolve(projectRoot);
  const loaded = await loadConfig(absRoot);
  const config: ResolvedTexelConfig = {
    ...loaded.config,
    compiler: {
      mode: opts.compilerMode ?? loaded.config.compiler.mode,
    },
    site: {
      ...loaded.config.site,
      output: opts.outDir ?? loaded.config.site.output,
    },
    includeDrafts: loaded.config.includeDrafts || Boolean(opts.includeDrafts),
  };

  const locale = resolveLocale(opts.locale, config.i18n.defaultLocale);
  const outDir = path.resolve(absRoot, config.site.output);
  const irDir = path.join(absRoot, '.texel', 'ir');

  // Stage 1: Invoke pure-data Rust engine
  const engineCfg = extractEngineConfig(config);
  const engineArgs = ['compile', '--project', absRoot, '--out-ir', irDir, '--config-stdin', '--json'];
  if (opts.execute) engineArgs.push('--execute');
  if (opts.noCache) engineArgs.push('--no-cache');
  if (opts.jobs !== undefined) engineArgs.push('--jobs', String(opts.jobs));

  opts.onStage?.('compile');
  const eng = await invokeEngine(engineArgs, engineCfg);
  if (!eng.ok) {
    return {
      ok: false,
      exitCode: eng.exitCode,
      outDir,
      pageCount: 0,
      assetCount: 0,
      mathRenderer: config.math.renderer,
      diagnostics: eng.diagnostics,
      locale,
    };
  }

  return renderSiteFromIr(absRoot, config, irDir, {
    outDir,
    onStage: opts.onStage,
    noCache: opts.noCache,
    locale,
    diagnostics: eng.diagnostics,
  });
}

/**
 * Stage 2 only: render pure JSON IR v3 from `irDir` into `outDir` using React 19 SSG,
 * Shiki, and local KaTeX/MathJax. Used directly by `texel dev` when only frontend style /
 * theme / i18n settings changed in `texel.config.ts` (skipping `texel-engine`).
 */
export async function renderSiteFromIr(
  projectRoot: string,
  config: ResolvedTexelConfig,
  irDir: string,
  opts: RenderFromIrOptions = {},
): Promise<BuildResult> {
  const absRoot = path.resolve(projectRoot);
  const locale = resolveLocale(opts.locale, config.i18n.defaultLocale);
  const language = (tag: string) => pageLanguage(createI18n(tag, config.i18n.locales),
    config.theme.preset === 'github', config.theme.switcher && !!config.theme.github);
  const i18n = language(locale);
  const outDir = path.resolve(absRoot, opts.outDir ?? config.site.output);
  const diagnostics: DiagnosticsReportV3 = opts.diagnostics ?? {
    schema_version: 3,
    diagnostics: [],
  };

  opts.onStage?.('prepare');
  // Load pure IR v3 JSON artifacts
  const siteIr: SiteIrV3 = JSON.parse(fs.readFileSync(path.join(irDir, 'site-ir.json'), 'utf8'));
  const graphIr: GraphV3 = JSON.parse(fs.readFileSync(path.join(irDir, 'graph.json'), 'utf8'));
  const searchIr: SearchIndexV3 = JSON.parse(fs.readFileSync(path.join(irDir, 'search.json'), 'utf8'));
  const assetsManifest: AssetsManifestV3 = JSON.parse(
    fs.readFileSync(path.join(irDir, 'assets-manifest.json'), 'utf8'),
  );

  const math = prepareMath(siteIr);
  const highlights = await prepareCodeHighlights(siteIr, config);

  const router = new SiteRouter(siteIr);

  // Prepare atomic staging directory beside `outDir`
  const outParent = path.dirname(outDir);
  fs.mkdirSync(outParent, { recursive: true });
  const stamp = `${process.pid}-${Date.now()}`;
  const stagingDir = path.join(outParent, `.${path.basename(outDir)}.texel-ssg-staging-${stamp}`);
  const backupDir = path.join(outParent, `.${path.basename(outDir)}.texel-ssg-backup-${stamp}`);
  fs.rmSync(stagingDir, { recursive: true, force: true });
  fs.rmSync(backupDir, { recursive: true, force: true });
  fs.mkdirSync(path.join(stagingDir, 'assets'), { recursive: true });

  try {
    const resources = prepareThemes(absRoot,stagingDir,config.theme.extensions);
    const graphEnabled = config.graph.enabled;
    const hasCustomFavicon = Boolean(config.site.favicon);
    // Copy static UI assets (theme.css, theme.js, texel.js; favicon.svg unless overridden; graph.js & graph-canvas.js only when graph is enabled)
    for (const file of fs.readdirSync(PKG_ASSETS_DIR)) {
      if (!graphEnabled && (file === 'graph.js' || file === 'graph-canvas.js')) continue;
      if (hasCustomFavicon && file === 'favicon.svg') continue;
      if (file === 'presets.css') {
        const {preset, switcher} = config.theme;
        const shared = fs.readFileSync(path.join(PKG_ASSETS_DIR,file),'utf8');
        const styles = (switcher ? Object.keys(config.theme.choices) : [preset]).map(id =>
          resources.get(id)?.css ?? fs.readFileSync(path.join(PKG_ASSETS_DIR,'../themes',id+'.css'),'utf8'));
        fs.writeFileSync(path.join(stagingDir,'assets',file),
          shared.replace('/* @texel-presets */', () => styles.join('\n')));
        continue;
      }
      fs.copyFileSync(path.join(PKG_ASSETS_DIR, file), path.join(stagingDir, 'assets', file));
    }

    // Copy content-hashed media & sanitized SVG assets from `.texel/ir/assets/`
    for (const entry of Object.values(assetsManifest.assets)) {
      const src = path.join(irDir, entry.path);
      const dst = path.join(stagingDir, entry.path);
      fs.mkdirSync(path.dirname(dst), { recursive: true });
      fs.copyFileSync(src, dst);
    }

    // Copy optional branding assets (logo, favicon, banner, profile avatar) into content-hashed `assets/`
    const logoAssetRel = copySiteMediaAsset(absRoot, config.site.logo, stagingDir);
    const faviconAsset = copySiteFaviconAsset(absRoot, config.site.favicon, stagingDir);
    const bannerAssetRel = copySiteMediaAsset(absRoot, config.site.banner, stagingDir);
    const avatarAssetRel = copySiteMediaAsset(absRoot, config.site.profile?.avatar, stagingDir);

    // Emit local KaTeX / MathJax assets (ZERO external CDN!)
    emitLocalMathAssets(stagingDir, config, math.hasMath);

    const qrAssets = new Map<string,string>();
    for (const item of config.site.profile?.social ?? []) {
      if (!item.qrcode) continue;
      qrAssets.set(item.qrcode, copySiteMediaAsset(absRoot, item.qrcode, stagingDir, true)!);
    }
    const env: PageRenderEnv = {
      reader: readerIndex(siteIr, config.exampleBook),
      blog: blogIndex(siteIr),
      qrAssets,
      siteIr,
      router,
      config,
      i18n,
      math,
      highlights,
      logoAssetRel,
      faviconAsset,
      bannerAssetRel,
      avatarAssetRel,
    };

    // Per-work i18n environments: work `lang` frontmatter overrides global `i18n.defaultLocale`.
    // Books are strictly single-language (enforced by Rust engine); all pages of a book share `bookEnv`.
    const workEnvById = new Map<string, PageRenderEnv>();
    for (const work of siteIr.works) {
      if (work.meta.lang && work.meta.lang.trim()) {
        const workLocale = resolveLocale(work.meta.lang.trim(), config.i18n.defaultLocale);
        const workI18n = language(workLocale);
        workEnvById.set(work.id, { ...env, i18n: workI18n });
      } else {
        workEnvById.set(work.id, env);
      }
    }

    // Emit `search-data.js` (including pre-rendered rich previews for SearchPalette & HoverPreview!)
    emitSearchAndPreviewData(stagingDir, env, workEnvById, searchIr);

    // Emit `graph-data.js` & `graph.json` with resolved root-relative `href`s only when Knowledge Graph is enabled
    if (graphEnabled) {
      emitGraphData(stagingDir, router, graphIr);
    }

    // Render all SSG HTML routes via React 19 `renderToStaticMarkup`
    opts.onStage?.('render');
    const pages: [string, string][] = [];
    function render(file:string, source:PageRenderEnv, output:(page:PageRenderEnv)=>string) {
      pages.push([file,output(applyThemes(source,file,resources))]);
    }
    render('index.html', env, renderHomePage);
    if (graphEnabled) {
      render('graph.html', env, renderGraphPage);
    }

    const books = siteIr.works.filter((w): w is BookWorkIrV3 => w.kind === 'book');
    const blogs = siteIr.works.filter((w) => w.kind === 'blog');

    if (books.length > 0) {
      render('books/index.html', env, renderBookshelfPage);
      for (const book of books) {
        const bookEnv = workEnvById.get(book.id) ?? env;
        render(`books/${book.slug}/index.html`, bookEnv, page => renderBookHomePage(page, book));
        if (book.bibliography.length > 0) {
          render(`books/${book.slug}/references.html`, bookEnv, page => renderBookReferencesPage(page, book));
        }
        const orderedChapters: { chapter: ChapterIrV3; isAppendix: boolean }[] = [];
        if (book.has_parts) {
          for (const part of book.parts) {
            render(`books/${book.slug}/parts/${part.id}.html`, bookEnv, page => renderBookPartPage(page, book, part));
            for (const ch of part.chapters) {
              orderedChapters.push({ chapter: ch, isAppendix: false });
            }
          }
        } else {
          for (const ch of book.chapters) {
            orderedChapters.push({ chapter: ch, isAppendix: false });
          }
        }
        for (const app of book.appendices) {
          orderedChapters.push({ chapter: app, isAppendix: true });
        }

        for (let i = 0; i < orderedChapters.length; i++) {
          const { chapter: ch, isAppendix } = orderedChapters[i];
          const prev = i > 0 ? orderedChapters[i - 1].chapter : null;
          const next = i + 1 < orderedChapters.length ? orderedChapters[i + 1].chapter : null;
          render(`books/${book.slug}/chapters/${ch.id}.html`, bookEnv, page => renderBookChapterPage(page, book, ch, prev, next, isAppendix));
        }
      }
    }

    if (blogs.length > 0) {
      for (const kind of ['categories','series'] as const) {
        if (!env.blog[kind].size) continue;
        render(kind+'/index.html', env, page => renderBlogGroups(page,kind));
        for (const group of env.blog[kind].values()) render(group.route, env, page => renderBlogGroups(page,kind,group));
      }
      render('blog/index.html', env, renderBlogFeedPage);
      render('blog/archives/index.html', env, renderArchivesPage);
      for (const post of blogs) {
        const postEnv = workEnvById.get(post.id) ?? env;
        render(`blog/${post.slug}/index.html`, postEnv, page => renderBlogArticlePage(page, post));
      }
    }

    if (siteIr.tags.length > 0) {
      render('tags/index.html', env, renderTagsPage);
    }

    if (siteIr.about) {
      render('about/index.html', env, page => renderAboutPage(page, siteIr.about!));
    }

    for (const [file, xml] of publicationFeeds(env)) {
      fs.writeFileSync(path.join(stagingDir, file), xml, 'utf8');
    }
    for (const [relPath, html] of pages) {
      const full = path.join(stagingDir, relPath);
      fs.mkdirSync(path.dirname(full), { recursive: true });
      fs.writeFileSync(full, html, 'utf8');
    }

    // Discard any unreferenced files in `assets/` (unused branding, custom theme assets, or stale artifacts)
    pruneUnusedAssets(stagingDir);

    // Atomic swap staging -> outDir (preserving previous output on error, with transient Windows EBUSY retry)
    // Let pending terminal interrupts reach the panel before the atomic swap.
    if (opts.onStage) await new Promise<void>(resolve => setImmediate(resolve));
    opts.onStage?.('publish');
    const hadPrev = fs.existsSync(outDir);
    if (hadPrev) {
      await renameWithRetry(outDir, backupDir);
    }
    try {
      await renameWithRetry(stagingDir, outDir);
    } catch (err) {
      if (hadPrev) {
        await renameWithRetry(backupDir, outDir).catch(() => {});
      }
      throw err;
    }
    if (hadPrev) {
      fs.rmSync(backupDir, { recursive: true, force: true });
    }

    return {
      ok: true,
      exitCode: 0,
      outDir,
      pageCount: pages.length,
      assetCount: Object.keys(assetsManifest.assets).length,
      mathRenderer: config.math.renderer,
      diagnostics,
      locale,
    };
  } catch (err) {
    fs.rmSync(stagingDir, { recursive: true, force: true });
    throw err;
  }
}

async function renameWithRetry(from: string, to: string, maxAttempts = 6): Promise<void> {
  for (let attempt = 1; attempt <= maxAttempts; attempt++) {
    try {
      fs.renameSync(from, to);
      return;
    } catch (err: unknown) {
      const code = (err as NodeJS.ErrnoException)?.code;
      if ((code === 'EBUSY' || code === 'EPERM' || code === 'EACCES') && attempt < maxAttempts) {
        await new Promise((r) => setTimeout(r, 40 * attempt));
        continue;
      }
      throw err;
    }
  }
}

function copySiteMediaAsset(
  absRoot: string,
  relPath: string | undefined,
  stagingDir: string,
  qr = false,
): string | undefined {
  if (!relPath) return undefined;
  if (path.isAbsolute(relPath) || /[:\\\0]/.test(relPath)) throw new Error('Invalid site image path');
  let full = absRoot;
  for (const segment of relPath.split('/')) {
    if (segment === '..') throw new Error('Invalid site image path');
    full = path.join(full, segment);
    if (!fs.existsSync(full)) {
      if (qr) throw new Error('Missing profile QR image');
      return undefined;
    }
    if (fs.lstatSync(full).isSymbolicLink()) throw new Error('Unsafe site image path');
  }
  if (!fs.statSync(full).isFile()) throw new Error('Invalid site image');
  const bytes = fs.readFileSync(full);
  if (qr) {
    const extension = path.extname(full).toLowerCase();
    const valid = extension === '.png' ? bytes.subarray(0,8).toString('hex') === '89504e470d0a1a0a'
      : extension === '.webp' ? bytes.toString('ascii',0,4)==='RIFF' && bytes.toString('ascii',8,12)==='WEBP'
      : bytes.subarray(0,3).toString('hex') === 'ffd8ff';
    if (!valid) throw new Error('Invalid QR image format');
  }
  const hash = crypto.createHash('sha256').update(bytes).digest('hex');
  const ext = path.extname(full).replace(/^\./, '').toLowerCase() || 'bin';
  const outRel = `assets/${hash}.${ext}`;
  fs.writeFileSync(path.join(stagingDir, outRel), bytes);
  return outRel;
}

function faviconError(message: string): never {
  throw new ConfigError({
    code: 'E0002',
    severity: 'error',
    key: 'invalid_config_value',
    params: { field: 'site.favicon' },
    fallback_message: message,
  });
}

function isSafeSvgFavicon(bytes: Buffer): boolean {
  let text: string;
  try {
    text = new TextDecoder('utf-8', { fatal: true }).decode(bytes);
  } catch {
    return false;
  }
  if (!/<svg(?:\s|>|\/)/i.test(text) || !(/<\/svg\s*>/i.test(text) || /<svg\b[^>]*\/\s*>/i.test(text))) {
    return false;
  }
  if (/<!(?:doctype|entity)\b/i.test(text)) return false;
  if (/<\s*(?:script|foreignobject|iframe|object|embed|applet)\b/i.test(text)) return false;
  if (/\son[a-z]+\s*=/i.test(text)) return false;
  if (/(?:javascript|vbscript)\s*:/i.test(text)) return false;
  if (/@import\b/i.test(text)) return false;
  if (/url\s*\(\s*["']?\s*(?!#)/i.test(text)) return false;
  for (const match of text.matchAll(/(?:^|[\s])(?:xlink:)?href\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s>]+))/gi)) {
    const target = (match[1] ?? match[2] ?? match[3] ?? '').trim();
    if (!target.startsWith('#')) return false;
  }
  return true;
}

function copySiteFaviconAsset(
  absRoot: string,
  relPath: string | undefined,
  stagingDir: string,
): { relPath: string; mimeType: string } | undefined {
  if (!relPath) return undefined;
  if (path.isAbsolute(relPath) || /[:\\\0]/.test(relPath)) faviconError(`Invalid site.favicon path: ${relPath}`);
  let full = absRoot;
  for (const segment of relPath.split('/')) {
    if (!segment || segment === '.' || segment === '..') faviconError(`Invalid site.favicon path: ${relPath}`);
    full = path.join(full, segment);
    if (!fs.existsSync(full)) faviconError(`Missing site.favicon file: ${relPath}`);
    if (fs.lstatSync(full).isSymbolicLink()) faviconError(`Unsafe site.favicon symlink: ${relPath}`);
  }
  if (!fs.statSync(full).isFile()) faviconError(`Invalid site.favicon file: ${relPath}`);

  const ext = path.extname(full).slice(1).toLowerCase();
  const bytes = fs.readFileSync(full);
  let mimeType: string;
  if (ext === 'svg') {
    if (!isSafeSvgFavicon(bytes)) faviconError(`Invalid or unsafe SVG site.favicon: ${relPath}`);
    mimeType = 'image/svg+xml';
  } else if (ext === 'png') {
    if (bytes.subarray(0, 8).toString('hex') !== '89504e470d0a1a0a') {
      faviconError(`Invalid PNG site.favicon: ${relPath}`);
    }
    mimeType = 'image/png';
  } else if (ext === 'ico') {
    const validIco =
      bytes.length >= 6 &&
      bytes[0] === 0 &&
      bytes[1] === 0 &&
      bytes[2] === 1 &&
      bytes[3] === 0 &&
      (bytes[4] !== 0 || bytes[5] !== 0);
    if (!validIco) faviconError(`Invalid ICO site.favicon: ${relPath}`);
    mimeType = 'image/x-icon';
  } else {
    faviconError(`Unsupported site.favicon extension: ${relPath}`);
  }

  const hash = crypto.createHash('sha256').update(bytes).digest('hex');
  const outRel = `assets/${hash}.${ext}`;
  fs.writeFileSync(path.join(stagingDir, outRel), bytes);
  return { relPath: outRel, mimeType };
}

function emitSearchAndPreviewData(
  stagingDir: string,
  env: PageRenderEnv,
  workEnvById: Map<string, PageRenderEnv>,
  searchIr: SearchIndexV3,
): void {
  const { router, i18n, siteIr } = env;
  const items = searchIr.items.map((it) => {
    const itemI18n = workEnvById.get(it.work_id)?.i18n ?? i18n;
    const pageHtml = router.pagePath(it.work_id, it.page_id);
    const href = it.anchor && it.anchor !== 'top' ? `${pageHtml}#${it.anchor}` : pageHtml;
    return {
      id: it.id,
      kind: it.kind,
      kind_label: itemI18n.tKind(it.kind),
      number: it.number ?? '',
      title: it.title,
      context: it.context ?? '',
      preview: it.text.slice(0, 240),
      text: it.text,
      href,
    };
  });

  // Blog search indexes the article, while references target individual blocks.
  // Keep preview-only targets separate so they do not duplicate search results.
  const indexed = new Set(items.map(item => item.id));
  const previewItems: Record<string, Pick<(typeof items)[number],
    'id' | 'kind' | 'kind_label' | 'title' | 'number' | 'href'>> = {};
  const previews: Record<string, string> = {};
  for (const [id, prev] of env.reader.previews) {
    const prevEnv = workEnvById.get(prev.work_id) ?? env;
    if (!indexed.has(id)) {
      previewItems[id] = {
        id,
        kind: prev.kind,
        kind_label: prevEnv.i18n.tKind(prev.kind),
        number: prev.number ?? '',
        title: prev.title ?? '',
        href: router.pagePath(prev.work_id, prev.page_id) + '#' + prev.anchor,
      };
    }
    const ctx: RenderCtx = {
      currentHtmlPath: 'index.html',
      currentWorkId: prev.work_id,
      router,
      config: prevEnv.config,
      i18n: prevEnv.i18n,
      highlights: prevEnv.highlights,
    };
    previews[id] = renderToStaticMarkup(React.createElement(RenderBlocks, { blocks: prev.blocks, ctx }));
  }

  // Enrich search items and previews with bibliography entries so HoverPreview works on `a.tx-cite`.
  const existingIds = new Set(items.map((it) => it.id));
  const addBibEntries = (
    entries: { key: string; anchor: string; spans: { text: string }[] }[],
    pageHtml: string,
    context: string,
    bibI18n = i18n,
  ) => {
    for (const entry of entries) {
      const bibId = `bib:${entry.key}`;
      const plain = entry.spans.map((s) => s.text).join('');
      if (!existingIds.has(bibId)) {
        existingIds.add(bibId);
        items.push({
          id: bibId,
          kind: 'bibliography',
          kind_label: bibI18n.tUi('references'),
          number: entry.key,
          title: entry.key,
          context,
          preview: plain.slice(0, 240),
          text: plain,
          href: `${pageHtml}#${entry.anchor}`,
        });
      }
      if (!previews[bibId]) {
        previews[bibId] = renderToStaticMarkup(
          React.createElement('p', null, React.createElement(StyledSpans, { spans: entry.spans })),
        );
      }
    }
  };
  for (const work of siteIr.works) {
    const workI18n = workEnvById.get(work.id)?.i18n ?? i18n;
    if (work.kind === 'book') {
      addBibEntries(work.bibliography, `books/${work.slug}/references.html`, work.meta.title, workI18n);
      for (const ch of [...work.chapters,...work.parts.flatMap(p=>p.chapters),...work.appendices]) {
        addBibEntries(ch.bibliography,router.pagePath(work.id,ch.id),ch.title,workI18n);
      }
    } else {
      addBibEntries(work.bibliography, `blog/${work.slug}/index.html`, work.meta.title, workI18n);
    }
  }
  if (siteIr.about) {
    addBibEntries(siteIr.about.bibliography, 'about/index.html', siteIr.about.title ?? i18n.tUi('about'));
  }

  const js =
    `window.TEXEL_SEARCH = ${JSON.stringify({ schema_version: 3, items })};\n` +
    `window.TEXEL_EXTERNAL = ${JSON.stringify(previewItems)};\n` +
    `window.TEXEL_PREVIEWS = ${JSON.stringify(previews)};\n`;
  fs.writeFileSync(path.join(stagingDir, 'search-data.js'), js, 'utf8');
}

function emitGraphData(stagingDir: string, router: SiteRouter, graphIr: GraphV3): void {
  const enriched = {
    schema_version: graphIr.schema_version,
    max_local_nodes: graphIr.max_local_nodes,
    nodes: graphIr.nodes.map((n) => {
      const pageHtml = router.pagePath(n.work_id, n.page_id);
      return {
        ...n,
        href: n.anchor && n.anchor !== 'top' ? `${pageHtml}#${n.anchor}` : pageHtml,
        part: n.group.part ?? null,
        chapter: n.group.chapter ?? null,
      };
    }),
    edges: graphIr.edges,
    backlinks: graphIr.backlinks,
  };
  fs.writeFileSync(path.join(stagingDir, 'graph.json'), JSON.stringify(enriched), 'utf8');
  fs.writeFileSync(
    path.join(stagingDir, 'graph-data.js'),
    `window.TEXEL_GRAPH = ${JSON.stringify(enriched)};\n`,
    'utf8',
  );
}

/**
 * Remove any file under `<stagingDir>/assets/` that is not transitively referenced
 * by any emitted HTML, XML, JS, JSON, or reachable CSS asset.
 */
function pruneUnusedAssets(stagingDir: string): void {
  const assetsDir = path.join(stagingDir, 'assets');
  if (!fs.existsSync(assetsDir)) return;

  const reachable = new Set<string>();
  const queue: string[] = [];

  const mark = (relFromRoot: string) => {
    const clean = path.posix.normalize(relFromRoot.replace(/\\/g, '/').replace(/^\/+/, ''));
    if (!clean.startsWith('assets/') || clean.includes('..') || reachable.has(clean)) return;
    const abs = path.join(stagingDir, clean);
    if (fs.existsSync(abs) && fs.statSync(abs).isFile()) {
      reachable.add(clean);
      queue.push(clean);
    }
  };

  const scanTextForAssets = (text: string) => {
    for (const match of text.matchAll(/assets\/[a-zA-Z0-9_./-]+/g)) {
      const candidate = match[0].replace(/[.,;:]+$/, '');
      mark(candidate);
    }
  };

  // 1. Scan all root/page outputs outside `assets/`
  const scanRoots = (dir: string) => {
    for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
      const full = path.join(dir, entry.name);
      if (entry.isDirectory()) {
        if (full === assetsDir) continue;
        scanRoots(full);
      } else if (entry.isFile() && /\.(?:html|js|json|xml)$/i.test(entry.name)) {
        scanTextForAssets(fs.readFileSync(full, 'utf8'));
      }
    }
  };
  scanRoots(stagingDir);

  // 2. Follow transitive references inside reachable CSS/JS assets (e.g. KaTeX fonts, custom theme url(...))
  while (queue.length > 0) {
    const rel = queue.pop()!;
    if (rel.endsWith('.css')) {
      const css = fs.readFileSync(path.join(stagingDir, rel), 'utf8');
      const cssDir = path.posix.dirname(rel);
      for (const match of css.matchAll(/url\(\s*(?:"([^"]+)"|'([^']+)'|([^)"'\s]+))\s*\)/gi)) {
        const raw = (match[1] ?? match[2] ?? match[3] ?? '').trim();
        if (!raw || /^(?:data:|https?:|\/\/|#)/i.test(raw)) continue;
        const target = raw.split(/[?#]/, 1)[0];
        if (!target) continue;
        mark(target.startsWith('assets/') ? target : path.posix.join(cssDir, target));
      }
    } else if (rel.endsWith('.js')) {
      scanTextForAssets(fs.readFileSync(path.join(stagingDir, rel), 'utf8'));
    }
  }

  // 3. Delete unreachable files and prune empty directories under `assets/`
  const sweep = (dir: string): boolean => {
    let keptAny = false;
    for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
      const full = path.join(dir, entry.name);
      if (entry.isDirectory()) {
        if (sweep(full)) keptAny = true;
        else fs.rmdirSync(full);
      } else if (entry.isFile()) {
        const rel = path.relative(stagingDir, full).replace(/\\/g, '/');
        if (reachable.has(rel)) {
          keptAny = true;
        } else {
          fs.unlinkSync(full);
        }
      }
    }
    return keptAny;
  };
  sweep(assetsDir);
}
