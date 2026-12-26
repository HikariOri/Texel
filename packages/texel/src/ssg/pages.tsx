import { GitHubIcon } from './github-icon.js';
import { GitHubDrawer } from '../themes/github/drawer.js';
import { githubAccount } from '../themes/github/profile-details.js';
import {
  bookChapterStats, GitHubBookRowMeta, GitHubListPagination, GitHubListToolbar,
  GitHubPostRowMeta, GitHubPostRowTopics, GitHubProfileAside, GitHubWorkBadges, tagSlugMap,
} from '../themes/github/works-list.js';
import {
  GitHubBookHeader, GitHubBoxHead, GitHubPostAside, GitHubPostHeader,
} from '../themes/github/reading-chrome.js';
import {
  GitHubArchiveItemMeta, GitHubArchiveYearHead, GitHubGroupHeader,
  GitHubSubcategories, GitHubTaxonomyToolbar,
} from '../themes/github/taxonomy-views.js';
import { FolioHome } from '../themes/folio/home.js';
import { FolioListToolbar } from '../themes/folio/lists.js';
import { FolioChapterMasthead, FolioPostAside } from '../themes/folio/reading.js';
import { githubUi, ui, uiAttr } from './ui-language.js';
import { type blogIndex, GroupList, PostInfo, SeriesNav } from './blog.js';
import React from 'react';
import {
  ArchiveIcon, BookIcon, ChevronDownIcon, ChevronRightIcon, RepoIcon, FileIcon, FileCodeIcon,
  FileDirectoryFillIcon, FileDirectoryIcon, FileDirectoryOpenFillIcon, FilterIcon, TagIcon, StackIcon,
  PersonIcon, CodeIcon, MarkGithubIcon, ThreeBarsIcon, SearchIcon, CommandPaletteIcon,
  MoonIcon, SunIcon, ShareAndroidIcon, SidebarCollapseIcon, SidebarExpandIcon, XIcon,
} from '@primer/octicons-react';
import { Menu, Moon, Network, PanelLeft, Search, Sun, Type } from 'lucide-react';
import { Journal, PostBrowser, PresetPicker } from './presets.js';
import { ExampleCatalog, ExampleControls, ExampleBlocks } from './examples.js';
import type { StylePlan } from '../theme-api.js';
import type { ThemeSlot } from '../theme.js';
import { publicUrl } from './publication.js';
import { PostFooter, ReadingSidebar } from './blog.js';
import { renderToStaticMarkup } from 'react-dom/server';
import type { I18nContext } from '../i18n.js';
import type {
  AboutIrV3,
  BlockIrV3,
  BacklinkItemV3,
  BlogWorkIrV3,
  BookWorkIrV3,
  ChapterIrV3,
  PartIrV3,
  ResolvedTexelConfig,
  SiteIrV3,
  TocItemV3,
} from '../types.js';
import { BacklinksSection, BibliographyList, Footnotes, RenderBlocks, RenderTitle, type RenderCtx } from './blocks.js';
import { collectFootnotes, type readerIndex } from './reading.js';
import type { HighlightMap } from './highlight.js';
import { framePolicy } from './media.js';
import type { SiteRouter } from './router.js';

export interface PageRenderEnv {
  styles?: Map<string,StylePlan>;
  reader: ReturnType<typeof readerIndex>;
  blog: ReturnType<typeof blogIndex>;
  qrAssets: Map<string,string>;
  siteIr: SiteIrV3;
  router: SiteRouter;
  config: ResolvedTexelConfig;
  i18n: I18nContext;
  math: { hasMath: boolean };
  highlights: HighlightMap;
  logoAssetRel?: string;
  faviconAsset?: { relPath: string; mimeType: string };
  bannerAssetRel?: string;
  avatarAssetRel?: string;
}

function pagePolicy(tab: boolean) {
  return `default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; font-src 'self' data:; media-src 'self'; connect-src '${tab ? 'self' : 'none'}'; object-src 'none'; base-uri 'self'`;
}

function buildTokenOverrideCss(tokens: Record<string, string>, dark = false, scope = ''): string {
  const safePairs: string[] = [];
  for (const [k, v] of Object.entries(tokens)) {
    const cleanKey = k.startsWith('--') ? k : `--tx-${k}`;
    if (/^--[a-zA-Z0-9_-]+$/.test(cleanKey) && !/[;<>{}]/.test(v)) {
      safePairs.push(`${cleanKey}: ${v};`);
    }
  }
  const selector = ':root[data-font][data-texel-theme]' + scope + (dark ? '[data-theme=dark]' : '');
  return safePairs.length ? `${selector} { ${safePairs.join(' ')} }` : '';
}

const navIcons: Record<string, typeof BookIcon> = {
  home: BookIcon, syntax: CodeIcon, books: RepoIcon, blog: FileIcon, archives: ArchiveIcon,
  categories: FileDirectoryIcon, tags: TagIcon, series: StackIcon, about: PersonIcon,
};

function builtInNavItems(env: PageRenderEnv) {
  const hasBooks = env.siteIr.works.some((w) => w.kind === 'book');
  const hasBlogs = env.siteIr.works.some((w) => w.kind === 'blog');
  const items: { label: string; toHtml: string; activeKey: string }[] = [
    { label: env.i18n.tUi('home'), toHtml: 'index.html', activeKey: 'home' },
  ];
  const examples = env.siteIr.works.find(w => w.kind === 'book' && !w.meta.draft && w.slug === env.config.exampleBook);
  if (examples) items.push({label: env.i18n.tUi('syntax'), toHtml: env.router.pagePath(examples.id, 'index'), activeKey: 'syntax'});
  if (hasBooks) items.push({ label: env.i18n.tUi('books'), toHtml: 'books/index.html', activeKey: 'books' });
  if (hasBlogs) {
    items.push({ label: env.i18n.tUi('blog'), toHtml: 'blog/index.html', activeKey: 'blog' });
    items.push({ label: env.i18n.tUi('archives'), toHtml: 'blog/archives/index.html', activeKey: 'archives' });
  }
  for (const kind of ['categories','series'] as const) {
    if (env.blog[kind].size) items.push({label:env.i18n.tUi(kind),toHtml:kind+'/index.html',activeKey:kind});
  }
  if (env.siteIr.tags.length > 0) {
    items.push({ label: env.i18n.tUi('tags'), toHtml: 'tags/index.html', activeKey: 'tags' });
  }
  if (env.siteIr.about) {
    items.push({ label: env.i18n.tUi('about'), toHtml: 'about/index.html', activeKey: 'about' });
  }
  return items;
}

function i18nForTitle(env: PageRenderEnv, key: string, site: string) {
  const alt = env.i18n.alternateUi;
  return alt ? alt.tUi(key)+' · '+site : undefined;
}

function githubTabTitle(env: PageRenderEnv, section: string) {
  const title = githubAccount(env);
  const {profile} = env.config.site;
  if (section==='home') {
    const name = profile?.name.trim();
    return name && name!==title ? title+' ('+name+')' : title;
  }
  const label = githubUi.tUi(section);
  return section==='about' || section==='syntax' ? label+' · '+title : 'Your '+label;
}

function PageShell({
  env,
  currentHtmlPath,
  title,
  alternateTitle,
  githubTitle,
  description,
  shellClass,
  activeNav,
  hasSidebar,
  graphFocus,
  includeGraphScripts,
  blocks = [],
  article,
  children,
}: {
  env: PageRenderEnv;
  currentHtmlPath: string;
  title: string;
  alternateTitle?: string;
  githubTitle?: string;
  description?: string;
  shellClass: string;
  activeNav: string;
  hasSidebar?: boolean;
  graphFocus?: string;
  includeGraphScripts?: boolean;
  blocks?: BlockIrV3[];
  article?: BlogWorkIrV3;
  children: React.ReactNode;
}) {
  const { router, config, i18n, math } = env;
  const canonical = article?.meta.draft ? undefined : publicUrl(env,currentHtmlPath);
  const cover = article?.meta.cover_asset_id;
  const rootPrefix = router.rootPrefix(currentHtmlPath);
  const builtIns = builtInNavItems(env);
  const navItems = Array.isArray(config.site.nav) ? config.site.nav.map((item,i) => ({
    label: item.label, toHtml: item.href, activeKey: `custom-${i}`,
  })) : builtIns;
  const tabPaths = new Set(builtIns.map(item => item.toHtml));
  const { preset, switcher } = config.theme;
  const github = !!config.theme.github;
  // Only the browser tab follows the selected preset. Keep sharing metadata stable.
  const profileTitle = github ? githubTitle ?? githubTabTitle(env,activeNav) : undefined;
  const tabTitle = preset==='github' ? profileTitle ?? title : title;
  const otherTitle = preset==='github' ? alternateTitle ?? title : profileTitle;
  const brand = preset==='github' ? githubAccount(env) : config.site.title;
  const otherBrand = preset==='github' ? config.site.title : githubAccount(env);
  const frames = framePolicy(blocks);
  const tabPage = github && !frames && !config.theme.slots?.layout && !config.theme.slots?.home &&
    !config.theme.slots?.footer && (shellClass === 'tx-shell-home' || shellClass === 'tx-shell-catalog') &&
    tabPaths.has(currentHtmlPath) && navItems.some(item => item.toHtml === currentHtmlPath) &&
    navItems.some(item => item.toHtml !== currentHtmlPath && tabPaths.has(item.toHtml));
  const profileLink = github && config.site.profile?.social?.find(item=>item.icon==='github' && item.url);
  const graphHref = config.graph.enabled
    ? router.relativeHref(currentHtmlPath, 'graph.html') + (graphFocus ? `?focus=${encodeURIComponent(graphFocus)}` : '')
    : undefined;
  let tokenCss = '';
  if (config.theme.folio) {
    const f = config.theme.folio;
    const folioTokens: Record<string, string> = {};
    const folioDarkTokens: Record<string, string> = {};
    if (f.accent !== '#1d4ed8') folioTokens['--dye'] = f.accent;
    if (f.darkAccent !== '#60a5fa') folioDarkTokens['--light'] = f.darkAccent;
    if (f.measure !== '46rem') folioTokens['--measure'] = f.measure;
    if (Object.keys(folioTokens).length) {
      tokenCss += buildTokenOverrideCss(folioTokens, false, '[data-preset="folio"]');
    }
    if (Object.keys(folioDarkTokens).length) {
      tokenCss += buildTokenOverrideCss(folioDarkTokens, true, '[data-preset="folio"]');
    }
  }
  for (const [id,plan] of env.styles ?? []) {
    const scope = '[data-preset="'+id+'"]';
    tokenCss += buildTokenOverrideCss(plan.tokens ?? {},false,scope) +
      buildTokenOverrideCss(plan.darkTokens ?? {},true,scope);
  }
  const slot = (name: ThemeSlot, content: React.ReactNode) => {
    const Component = config.theme.slots?.[name];
    return Component ? <Component slot={name} site={config.site} siteIr={env.siteIr}
      locale={i18n.locale} t={i18n.tUi} pagePath={currentHtmlPath}
      href={(path, anchor) => router.relativeHref(currentHtmlPath, path, anchor)}
    >{content}</Component> : content;
  };
  const page = currentHtmlPath === 'index.html' ? slot('home',children)
    : currentHtmlPath === 'graph.html' ? slot('graph',children)
    : currentHtmlPath.includes('/chapters/') ? slot('chapter',children)
    : article ? slot('post',children) : children;

  const needsKatexCss = math.hasMath && config.math.renderer === 'katex';
  const needsMathJaxLocalJs = math.hasMath && config.math.renderer === 'mathjax';

  const bodyDataset: Record<string, string | undefined> = {
    'data-tab-page': tabPage ? currentHtmlPath : undefined,
    'data-root-prefix': rootPrefix,
    'data-preview-ids': config.previewIds ? 'true' : undefined,
    'data-line-numbers': config.theme.code.lineNumbers ? 'true' : undefined,
    'data-math-renderer': config.math.renderer,
    'data-math-font': config.math.font,
    'data-math-strict': String(config.math.strict),
    'data-math-macros': JSON.stringify(config.math.macros),
    'data-mathjax-src': needsMathJaxLocalJs
      ? router.assetHref(currentHtmlPath, 'assets/mathjax/tex-svg.js')
      : undefined,
  };

  return (
    <html lang={i18n.locale} data-theme={config.theme.colorScheme === 'system' ? undefined : config.theme.colorScheme}
      data-font={config.theme.fontFamily} data-preset={preset}
      data-texel-theme={switcher ? 'switcher' : preset}
      data-presets={switcher ? Object.keys(config.theme.choices).join(' ') : undefined}>
      <head>
        <meta charSet="utf-8" />
        <meta name="viewport" content="width=device-width, initial-scale=1" />
        <meta httpEquiv="Content-Security-Policy" content={pagePolicy(tabPage) + frames} />
        <title data-ui-text={i18n.alternateUi && otherTitle!==tabTitle ? otherTitle : undefined}>{tabTitle}</title>
        {(description || config.site.description) && <meta name="description" content={description || config.site.description}/>}
        {article?.meta.draft && <meta name="robots" content="noindex,nofollow"/>}
        {canonical && <>
          <link rel="canonical" href={canonical}/>
          <meta property="og:url" content={canonical}/>
          <meta property="og:type" content={article ? 'article' : 'website'}/>
          <meta property="og:site_name" content={config.site.title}/>
          <meta property="og:title" content={article?.meta.title ?? title}/>
          {(description || config.site.description) && <meta property="og:description" content={description || config.site.description}/>}
          {cover && <meta property="og:image" content={publicUrl(env,'assets/'+cover)}/>}
          {env.blog.dated.length > 0 && <>
            <link rel="alternate" type="application/rss+xml" title="RSS" href={publicUrl(env,'rss.xml')}/>
            <link rel="alternate" type="application/atom+xml" title="Atom" href={publicUrl(env,'atom.xml')}/>
          </>}
        </>}
        <link
          rel="icon"
          type={env.faviconAsset?.mimeType ?? 'image/svg+xml'}
          href={router.assetHref(currentHtmlPath, env.faviconAsset?.relPath ?? 'assets/favicon.svg')}
        />
        <script src={router.assetHref(currentHtmlPath, 'assets/theme.js')} />
        <link rel="stylesheet" href={router.assetHref(currentHtmlPath, 'assets/theme.css')} />
        <link rel="stylesheet" href={router.assetHref(currentHtmlPath, 'assets/presets.css')} />
        {needsKatexCss ? (
          <link rel="stylesheet" href={router.assetHref(currentHtmlPath, 'assets/katex/katex.min.css')} />
        ) : null}
        {tokenCss ? <style dangerouslySetInnerHTML={{ __html: tokenCss }} /> : null}
      </head>
      <body className={shellClass} {...bodyDataset}>
        <header className="tx-topbar" data-tx-part="header">
          <div className="tx-reading-progress" aria-hidden="true" />
          <nav className="tx-nav tx-topbar-inner" data-tx-part="navigation" {...uiAttr(env.i18n,'aria-label','primaryNav')}>
            <div className="tx-topbar-left">
              {hasSidebar ? (
                <button
                  type="button"
                  className="tx-sidebar-toggle"
                  {...uiAttr(env.i18n,'aria-label','toggleSidebar')}
                  aria-expanded="true"
                >
                  {github && <GitHubIcon icon={SidebarExpandIcon}/>}
                  <PanelLeft size={18}/>
                </button>
              ) : null}
              <button
                type="button"
                className="tx-nav-menu-toggle"
                {...uiAttr(env.i18n,'aria-label','toggleNavMenu')}
                aria-expanded="false"
              >
                {github && <GitHubIcon icon={ThreeBarsIcon}/>}
                <Menu size={19}/>
              </button>
              {profileLink && <a className="tx-gh-only tx-gh-mark" href={profileLink.url} aria-label={profileLink.name}>
                <GitHubIcon icon={MarkGithubIcon} size={32}/>
              </a>}
              <a className="tx-brand" href={router.relativeHref(currentHtmlPath, 'index.html')}>
                {env.logoAssetRel && !(github && !switcher && profileLink) ? (
                  <img
                    className="tx-logo"
                    src={router.assetHref(currentHtmlPath, env.logoAssetRel)}
                    alt=""
                  />
                ) : null}
                <span className="tx-brand-title" data-ui-text={i18n.alternateUi && brand!==otherBrand ? otherBrand : undefined}>{brand}</span>
              </a>
              <div className="tx-nav-links">
                {navItems.map((item) => {
                  const Icon = github && navIcons[item.activeKey];
                  const count = item.activeKey === 'blog' ? env.blog.timeline.length :
                    item.activeKey === 'books' ? env.siteIr.works.filter(w=>w.kind==='book' && !w.meta.draft).length : undefined;
                  const isExternal = item.toHtml.startsWith('http://') || item.toHtml.startsWith('https://');
                  const href = isExternal ? item.toHtml : router.relativeHref(currentHtmlPath, item.toHtml);
                  const active = activeNav === item.activeKey || (tabPage && item.toHtml === currentHtmlPath);
                  const label = item.activeKey.startsWith('custom-') ? item.label : ui(i18n, item.activeKey);
                  const ghContent = github
                    ? (item.activeKey.startsWith('custom-') ? item.label : githubUi.tUi(item.activeKey))
                    : undefined;
                  return (
                    <a
                      key={item.activeKey}
                      data-nav={item.activeKey}
                      data-tab-path={tabPage && tabPaths.has(item.toHtml) ? item.toHtml : undefined}
                      aria-current={active ? 'page' : undefined}
                      href={href}
                      className={active ? 'is-active' : undefined}
                      target={isExternal ? '_blank' : undefined}
                      rel={isExternal ? 'noopener noreferrer' : undefined}
                    >
                      {Icon && <GitHubIcon icon={Icon}/>}
                      {ghContent ? <span className="tx-gh-tab-label" data-content={ghContent}>{label}</span> : label}
                      {github && count !== undefined && <span className="tx-gh-only tx-gh-count">{count}</span>}
                    </a>
                  );
                })}
              </div>
            </div>

            <div className="tx-nav-tools">
              <button type="button" className="tx-search-trigger" {...uiAttr(env.i18n,'aria-label','search')}>
                {github && <GitHubIcon icon={SearchIcon}/>}
                <Search size={16}/>
                {github && <span className="tx-gh-only tx-gh-hint">Type <kbd>/</kbd> to search</span>}
                <span className="tx-btn-label">{ui(env.i18n,'search')}</span>
                <kbd className="tx-kbd">/</kbd>
              </button>
              {github && (
                <button type="button" className="tx-gh-only tx-gh-command" aria-label="Command palette">
                  <GitHubIcon icon={CommandPaletteIcon}/>
                  <span className="tx-gh-command-tip" aria-hidden="true">Command palette <kbd>^ K</kbd></span>
                </button>
              )}
              {graphHref && (
                <a className="tx-graph-link" href={graphHref} {...uiAttr(env.i18n,'title','graph')} {...uiAttr(env.i18n,'aria-label','graph')}>
                  <span className="tx-btn-label">{ui(env.i18n,'graph')}</span>
                  {github && <GitHubIcon icon={ShareAndroidIcon}/>}<Network size={18}/>
                </a>
              )}
              {(switcher || preset !== 'github') && (
                <button type="button" className="tx-font-toggle" {...uiAttr(env.i18n,'aria-label','serifFont')}>
                  <Type size={18}/><span className="tx-btn-label"/>
                </button>
              )}
              <button type="button" className="tx-theme-toggle" {...uiAttr(env.i18n,'aria-label','darkMode')}>
                <span className="tx-btn-label"/>
                <span className="tx-icon-moon" aria-hidden="true">{github && <GitHubIcon icon={MoonIcon}/>}<Moon size={18}/></span>
                <span className="tx-icon-sun" aria-hidden="true">{github && <GitHubIcon icon={SunIcon}/>}<Sun size={18}/></span>
              </button>
              {switcher && <PresetPicker env={env}/>}
              {github && env.avatarAssetRel && <img className="tx-gh-only tx-gh-avatar" src={router.assetHref(currentHtmlPath,env.avatarAssetRel)} alt=""/>}
            </div>
          </nav>
        </header>
        <div className="tx-nav-backdrop" hidden />
        {github && (
          <GitHubDrawer
            env={env}
            currentHtmlPath={currentHtmlPath}
            navItems={navItems}
            activeNav={activeNav}
            tabPage={tabPage}
            tabPaths={tabPaths}
            graphHref={graphHref}
          />
        )}

        {article && Object.hasOwn(config.theme.choices,'3-hexo') && <PostBrowser env={env} current={currentHtmlPath}/>}
        {slot('layout',page)}

        {slot('footer',config.site.footer ? (
          <footer className="tx-footer" data-tx-part="footer">
            <p>{config.site.footer}</p>
          </footer>
        ) : null)}

        {needsKatexCss ? (
          <script defer src={router.assetHref(currentHtmlPath, 'assets/katex/katex.min.js')} />
        ) : null}
        {needsKatexCss ? (
          <script defer src={router.assetHref(currentHtmlPath, 'assets/katex/copy-tex.min.js')} />
        ) : null}
        <script defer src={router.assetHref(currentHtmlPath, 'search-data.js')} />
        {includeGraphScripts ? (
          <>
            <script defer src={router.assetHref(currentHtmlPath, 'graph-data.js')} />
            <script defer src={router.assetHref(currentHtmlPath, 'assets/graph-canvas.js')} />
            <script defer src={router.assetHref(currentHtmlPath, 'assets/graph.js')} />
          </>
        ) : null}
        <script defer src={router.assetHref(currentHtmlPath, 'assets/texel.js')} />
      </body>
    </html>
  );
}

export function renderHtmlDocument(element: React.ReactElement): string {
  return `<!DOCTYPE html>\n${renderToStaticMarkup(element)}\n`;
}

// ---------------------------------------------------------------------------
// 1. Journal and index pages (Home, Bookshelf, Blog Feed, Archives, Tags, About)
// ---------------------------------------------------------------------------

export function renderHomePage(env: PageRenderEnv): string {
  const { config } = env;
  const hasFolio = !!config.theme.folio;
  const onlyFolio = hasFolio && !config.theme.switcher;
  return renderHtmlDocument(
    <PageShell
      env={env}
      currentHtmlPath="index.html"
      title={config.site.title}
      shellClass="tx-shell-home"
      activeNav="home"
    >
      {onlyFolio ? (
        <FolioHome env={env} />
      ) : (
        <>
          {hasFolio && <FolioHome env={env} />}
          <Journal env={env}/>
        </>
      )}
    </PageShell>,
  );
}

export function renderBookshelfPage(env: PageRenderEnv): string {
  const books = env.siteIr.works.filter((w): w is BookWorkIrV3 => w.kind === 'book');
  const current = 'books/index.html';
  const github = !!env.config.theme.github;
  const folio = !!env.config.theme.folio;
  const bookTags = [...new Set(books.flatMap((b) => b.meta.tags))].sort((a, b) => a.localeCompare(b));
  const tagSlugs = tagSlugMap(env);
  return renderHtmlDocument(
    <PageShell
      env={env}
      currentHtmlPath={current}
      title={`${env.i18n.tUi('books')} · ${env.config.site.title}`}
      alternateTitle={i18nForTitle(env,'books',env.config.site.title)}
      shellClass="tx-shell-home"
      activeNav="books"
    >
      <main data-tx-part="main" className={github ? 'tx-home tx-gh-works-main' : 'tx-home'}>
        <div className={github ? 'tx-gh-works-page' : undefined}>
          <GitHubProfileAside env={env} current={current} />
          <div className={github ? 'tx-gh-works-col' : undefined}>
            {folio ? (
              <div className="tx-fl-page-head">
                <h1>{ui(env.i18n,'books')}</h1>
                <FolioListToolbar
                  env={env}
                  kind="books"
                  filters={[{ name: 'tag', label: env.i18n.tUi('tags'), options: bookTags }]}
                  total={books.length}
                />
              </div>
            ) : (
              <h1>{ui(env.i18n,'books')}</h1>
            )}
            {github && (
              <GitHubListToolbar
                kind="books"
                filters={[{ name: 'tag', label: 'Topic', options: bookTags }]}
                total={books.length}
              />
            )}
            <div className="tx-work-list" data-fl-list={folio ? 'books' : undefined}>
              {books.map((b, idx) => {
                const stats = bookChapterStats(b);
                const bookHref = env.router.relativeHref(current, `books/${b.slug}/index.html`);
                const searchText = [b.meta.title, b.slug, b.meta.subtitle, b.meta.summary, b.meta.author, ...b.meta.tags]
                  .filter(Boolean)
                  .join(' ')
                  .toLowerCase();
                return (
                  <article
                    key={b.id}
                    className="tx-work-item"
                    data-gh-order={github ? String(idx) : undefined}
                    data-gh-search={github ? searchText : undefined}
                    data-gh-tags={github && b.meta.tags.length ? `|${b.meta.tags.join('|')}|` : undefined}
                    data-gh-date={github ? (b.meta.updated || b.meta.date || '') : undefined}
                    data-gh-title-sort={github ? b.meta.title.toLowerCase() : undefined}
                    data-gh-metric={github ? String(stats.chapters) : undefined}
                    data-fl-order={folio ? String(idx) : undefined}
                    data-fl-search={folio ? searchText : undefined}
                    data-fl-tags={folio && b.meta.tags.length ? `|${b.meta.tags.join('|')}|` : undefined}
                    data-fl-title-sort={folio ? b.meta.title.toLowerCase() : undefined}
                    data-fl-metric={folio ? String(stats.chapters) : undefined}
                  >
                    {b.meta.cover_asset_id &&
                      <img className="tx-book-cover" src={env.router.assetHref(current,'assets/'+b.meta.cover_asset_id)} alt=""/>}
                    <div className="tx-gh-row-main">
                      {folio && (
                        <div className="tx-fl-only tx-fl-item-kicker">
                          <span>VOL. {String(idx + 1).padStart(2, '0')}</span>
                          <span>
                            {ui(env.i18n, (l) => l.tUi('chaptersCount').replace('{n}', String(stats.chapters)))}
                            {stats.notebooks > 0 ? ` · ${stats.notebooks} NB` : ''}
                          </span>
                        </div>
                      )}
                      <div className="tx-gh-row-head">
                        <h2>
                          <a href={bookHref} lang={b.meta.lang || undefined}>
                            <RenderTitle title={b.meta.title} inlines={b.meta.title_inlines} />
                          </a>
                        </h2>
                        <GitHubWorkBadges env={env} kind="book" notebook={stats.notebooks > 0} />
                      </div>
                      {b.meta.subtitle ? <p className="tx-work-subtitle">{b.meta.subtitle}</p> : null}
                      <div className="tx-meta-line">
                        {b.meta.author ? <span>{b.meta.author}</span> : null}
                        {b.meta.date ? <time>{b.meta.date}</time> : null}
                      </div>
                      {b.meta.summary ? <p className="tx-work-summary">{b.meta.summary}</p> : null}
                      {b.meta.tags.length > 0 ? (
                        <ul className="tx-tag-list">
                          {b.meta.tags.map((t) => {
                            const slug = tagSlugs.get(t);
                            return (
                              <li key={t} className="tx-tag">
                                {(github || folio) && slug ? (
                                  <a href={env.router.relativeHref(current, 'tags/index.html', slug)}>{t}</a>
                                ) : (
                                  t
                                )}
                              </li>
                            );
                          })}
                        </ul>
                      ) : null}
                      <GitHubBookRowMeta env={env} book={b} />
                    </div>
                  </article>
                );
              })}
            </div>
            {github && <GitHubListPagination pagination={env.config.theme.github!.pagination} />}
          </div>
        </div>
      </main>
    </PageShell>,
  );
}

export function renderBlogGroups(env: PageRenderEnv, kind: 'categories'|'series',
  group?: React.ComponentProps<typeof GroupList>['group']) {
  const current = group?.route ?? kind+'/index.html';
  const github = !!env.config.theme.github;
  const label = env.i18n.tUi(kind);
  const title = group?.path.join(' / ') ?? label;
  return renderHtmlDocument(<PageShell env={env} currentHtmlPath={current} title={title+' · '+env.config.site.title}
    githubTitle={group ? title+' · '+githubAccount(env) : undefined}
    alternateTitle={group ? undefined : i18nForTitle(env,kind,env.config.site.title)}
    shellClass="tx-shell-home" activeNav={kind}>
    <main data-tx-part="main" className={github ? 'tx-home tx-gh-works-main' : 'tx-home'}>
      <div className={github ? 'tx-gh-works-page' : undefined}>
        <GitHubProfileAside env={env} current={current} />
        <div className={github ? 'tx-gh-works-col' : undefined}>
          {group && <a data-gh-hidden={github ? '' : undefined} href="../index.html">← {ui(env.i18n,kind)}</a>}
          {group && <GitHubGroupHeader env={env} current={current} kind={kind} group={group} />}
          <h1 className={group && github ? 'tx-gh-detail-title' : undefined}>{group ? title : ui(env.i18n,kind)}</h1>
          {!group && github && (
            <GitHubTaxonomyToolbar kind={kind} filters={[]} total={env.blog[kind].size} />
          )}
          {group && kind === 'categories' && <GitHubSubcategories env={env} current={current} group={group} />}
          <GroupList env={env} kind={kind} current={current} group={group}/>
        </div>
      </div>
    </main>
  </PageShell>);
}

export function renderBlogFeedPage(env: PageRenderEnv): string {
  const blogs = env.blog.posts;
  const current = 'blog/index.html';
  const github = !!env.config.theme.github;
  const folio = !!env.config.theme.folio;
  const postCategories = [...new Set(blogs.map((p) => p.options.categories[0]).filter((c): c is string => Boolean(c)))]
    .sort((a, b) => a.localeCompare(b));
  const tagSlugs = tagSlugMap(env);
  return renderHtmlDocument(
    <PageShell
      env={env}
      currentHtmlPath={current}
      title={`${env.i18n.tUi('blog')} · ${env.config.site.title}`}
      alternateTitle={i18nForTitle(env,'blog',env.config.site.title)}
      shellClass="tx-shell-home"
      activeNav="blog"
    >
      <main data-tx-part="main" className={github ? 'tx-home tx-gh-works-main' : 'tx-home'}>
        <div className={github ? 'tx-gh-works-page' : undefined}>
          <GitHubProfileAside env={env} current={current} />
          <div className={github ? 'tx-gh-works-col' : undefined}>
            {folio ? (
              <div className="tx-fl-page-head">
                <h1>{ui(env.i18n,'blog')}</h1>
                <FolioListToolbar
                  env={env}
                  kind="posts"
                  filters={[{ name: 'category', label: env.i18n.tUi('categories'), options: postCategories }]}
                  total={blogs.length}
                />
              </div>
            ) : (
              <h1>{ui(env.i18n,'blog')}</h1>
            )}
            {github && (
              <GitHubListToolbar
                kind="posts"
                filters={[{ name: 'category', label: 'Category', options: postCategories }]}
                total={blogs.length}
              />
            )}
            <div className="tx-blog-layout">
              <div className="tx-work-list" data-fl-list={folio ? 'posts' : undefined}>
                {blogs.map((post, idx) => {
                  const postHref = env.router.relativeHref(current, `blog/${post.slug}/index.html`);
                  const searchText = [
                    post.meta.title, post.slug, post.meta.summary, post.meta.author,
                    post.options.series, ...post.options.categories, ...post.meta.tags,
                  ]
                    .filter(Boolean)
                    .join(' ')
                    .toLowerCase();
                  return (
                    <article
                      key={post.id}
                      className="tx-work-item tx-feed-item"
                      data-gh-order={github ? String(idx) : undefined}
                      data-gh-search={github ? searchText : undefined}
                      data-gh-category={github ? (post.options.categories[0] ?? '') : undefined}
                      data-gh-tags={github && post.meta.tags.length ? `|${post.meta.tags.join('|')}|` : undefined}
                      data-gh-date={github ? (post.meta.updated || post.meta.date || '') : undefined}
                      data-gh-title-sort={github ? post.meta.title.toLowerCase() : undefined}
                      data-gh-metric={github ? String(post.reading_minutes) : undefined}
                      data-fl-order={folio ? String(idx) : undefined}
                      data-fl-search={folio ? searchText : undefined}
                      data-fl-category={folio ? (post.options.categories[0] ?? '') : undefined}
                      data-fl-title-sort={folio ? post.meta.title.toLowerCase() : undefined}
                      data-fl-metric={folio ? String(post.reading_minutes) : undefined}
                    >
                      {post.meta.cover_asset_id && <img className="tx-cover" src={env.router.assetHref(current,'assets/'+post.meta.cover_asset_id)} alt=""/>}
                      <div className="tx-gh-row-main">
                        <PostInfo env={env} current={current} post={post}/>
                        <div className="tx-gh-row-head">
                          <h2>
                            <a href={postHref} lang={post.meta.lang || undefined}>
                              <RenderTitle title={post.meta.title} inlines={post.meta.title_inlines} />
                            </a>
                          </h2>
                          <GitHubWorkBadges env={env} kind="post" pinned={post.options.pinned} />
                        </div>
                        <div className="tx-meta-line">
                          {post.meta.author ? <span>{post.meta.author}</span> : null}
                          {post.meta.date ? <time>{post.meta.date}</time> : null}
                          <span>{ui(env.i18n,l=>l.formatReadingMeta(post.word_count, post.reading_minutes))}</span>
                        </div>
                        {post.meta.summary ? <p>{post.meta.summary}</p> : null}
                        <GitHubPostRowTopics env={env} current={current} post={post} tagSlugs={tagSlugs} />
                        <GitHubPostRowMeta env={env} post={post} />
                      </div>
                      <a className="tx-read" href={postHref}>{ui(env.i18n,'readPost')} →</a>
                    </article>
                  );
                })}
              </div>
              <ReadingSidebar env={env} current={current}/>
            </div>
            {github && <GitHubListPagination pagination={env.config.theme.github!.pagination} />}
          </div>
        </div>
      </main>
    </PageShell>,
  );
}

export function renderBlogArticlePage(env: PageRenderEnv, post: BlogWorkIrV3): string {
  const current = `blog/${post.slug}/index.html`;
  const github = !!env.config.theme.github;
  const graphFocus = `${post.id}::blog`;
  const graphHref = env.config.graph.enabled
    ? `${env.router.relativeHref(current, 'graph.html')}?focus=${encodeURIComponent(graphFocus)}`
    : undefined;
  const ctx: RenderCtx = {
    currentHtmlPath: current,
    currentWorkId: post.id,
    reader: env.reader, footnotes: collectFootnotes(post.blocks),
    router: env.router,
    config: env.config,
    i18n: env.i18n,
    highlights: env.highlights,
    bibliography: post.bibliography,
    bibTargetHtmlPath: current,
  };
  const backlinks = collectPageBacklinks(env.siteIr, post.id, 'blog');
  const hasExplicitBib = post.blocks.some((b) => b.kind === 'bibliography_slot');

  const folio = !!env.config.theme.folio;
  const postLayoutClass =
    github && folio ? 'tx-gh-post-layout tx-fl-post-layout'
      : github ? 'tx-gh-post-layout'
      : folio ? 'tx-fl-post-layout'
      : undefined;

  return renderHtmlDocument(
    <PageShell
      env={env}
      currentHtmlPath={current}
      description={post.meta.summary ?? undefined}
      article={post}
      blocks={post.blocks}
      title={`${post.meta.title} · ${env.config.site.title}`}
      githubTitle={`${githubAccount(env)}/${post.slug}: ${post.meta.title}`}
      shellClass="tx-shell-post"
      activeNav="blog"
      graphFocus={graphFocus}
    >
      <main data-tx-part="main" className="tx-post-main">
        <GitHubPostHeader env={env} current={current} post={post} graphHref={graphHref} />
        <div className={postLayoutClass}>
          <article className="tx-post-card">
            <GitHubBoxHead
              env={env}
              icon={BookIcon}
              label={`${post.slug}.md`}
              meta={[
                env.config.theme.github?.posts.showWordCount ? `${post.word_count.toLocaleString('en-US')} words` : null,
                env.config.theme.github?.posts.showReadingTime ? `${post.reading_minutes} min read` : null,
              ].filter(Boolean).join(' · ') || undefined}
            />
            <div className="tx-gh-box-body">
              <header className="tx-post-header" id="sec-texel-post">
                <PostInfo env={env} current={current} post={post}/>
                <h1><RenderTitle title={post.meta.title} inlines={post.meta.title_inlines} ctx={ctx} /></h1>
                {post.meta.cover_asset_id && <img className="tx-cover" src={env.router.assetHref(current,'assets/'+post.meta.cover_asset_id)} alt=""/>}
                <div className="tx-meta-line">
                  {post.meta.author ? <span>{post.meta.author}</span> : null}
                  {post.meta.date ? <time>{post.meta.date}</time> : null}
                  {post.meta.updated ? <time>{post.meta.updated}</time> : null}
                  <span>{ui(env.i18n,l=>l.formatReadingMeta(post.word_count, post.reading_minutes))}</span>
                </div>
                {post.meta.tags.length > 0 ? (
                  <ul className="tx-tag-list">
                    {post.meta.tags.map((t) => (
                      <li key={t} className="tx-tag">{t}</li>
                    ))}
                  </ul>
                ) : null}
              </header>

              {post.options.show_toc && post.toc.length > 0 ? (
                <details className="tx-article-toc" data-tx-part="toc" open>
                  <summary>{ui(env.i18n,'toc')}</summary>
                  <ul>
                    {post.toc.map((t) => (
                      <li key={t.anchor} data-level={t.level}>
                        <a href={`#${t.anchor}`}>
                          {t.number ? `${t.number} ` : ''}
                          <RenderTitle title={t.title} inlines={t.title_inlines} />
                        </a>
                      </li>
                    ))}
                  </ul>
                </details>
              ) : null}

              <div className="tx-prose" data-tx-part="prose">
                <RenderBlocks blocks={post.blocks} ctx={ctx} />
                <Footnotes ctx={ctx}/>
              </div>

              {!hasExplicitBib && post.bibliography.length > 0 ? (
                <BibliographyList entries={post.bibliography} title={ui(env.i18n,'references')} />
              ) : null}
              <SeriesNav env={env} current={current} post={post}/>
              <PostFooter env={env} current={current} post={post}/>
              <BacklinksSection items={backlinks} ctx={ctx} />
            </div>
          </article>
          <GitHubPostAside env={env} current={current} post={post} />
          <FolioPostAside env={env} current={current} post={post} graphHref={graphHref} />
        </div>
      </main>
    </PageShell>,
  );
}

export function renderArchivesPage(env: PageRenderEnv): string {
  const blogs = [...env.siteIr.works.filter((w): w is BlogWorkIrV3 => w.kind === 'blog')].sort((a, b) =>
    (b.meta.date ?? '').localeCompare(a.meta.date ?? ''),
  );
  const byYear = new Map<string, BlogWorkIrV3[]>();
  for (const p of blogs) {
    const year = p.meta.date ? p.meta.date.slice(0, 4) : '';
    if (!byYear.has(year)) byYear.set(year, []);
    byYear.get(year)!.push(p);
  }
  const current = 'blog/archives/index.html';
  const github = !!env.config.theme.github;
  const years = [...byYear.keys()].filter(Boolean);
  const categories = [...new Set(blogs.map((p) => p.options.categories[0]).filter((c): c is string => Boolean(c)))]
    .sort((a, b) => a.localeCompare(b));
  return renderHtmlDocument(
    <PageShell
      env={env}
      currentHtmlPath={current}
      title={`${env.i18n.tUi('archives')} · ${env.config.site.title}`}
      alternateTitle={i18nForTitle(env,'archives',env.config.site.title)}
      shellClass="tx-shell-home"
      activeNav="archives"
    >
      <main data-tx-part="main" className={github ? 'tx-home tx-gh-works-main' : 'tx-home'}>
        <div className={github ? 'tx-gh-works-page' : undefined}>
          <GitHubProfileAside env={env} current={current} />
          <div className={github ? 'tx-gh-works-col' : undefined}>
            <h1>{ui(env.i18n,'archives')}</h1>
            {github && (
              <GitHubTaxonomyToolbar
                kind="archives"
                filters={[
                  { name: 'year', label: 'Year', options: years },
                  { name: 'category', label: 'Category', options: categories },
                ]}
                total={blogs.length}
              />
            )}
            <div className={github ? 'tx-gh-archive-timeline' : undefined}>
              {Array.from(byYear.entries()).map(([year, posts]) => (
                <section key={year} className="tx-archive-group" data-gh-year={github ? (year || 'undated') : undefined}>
                  <GitHubArchiveYearHead env={env} year={year} posts={posts}>
                    <h2>{year || ui(env.i18n,'undated')}</h2>
                  </GitHubArchiveYearHead>
                  <ul className="tx-archive-list">
                    {posts.map((p) => {
                      const searchText = [
                        p.meta.title, p.slug, p.meta.summary, p.options.series,
                        ...p.options.categories, ...p.meta.tags, p.meta.date,
                      ]
                        .filter(Boolean)
                        .join(' ')
                        .toLowerCase();
                      return (
                        <li
                          key={p.id}
                          data-gh-search={github ? searchText : undefined}
                          data-gh-year={github ? (year || 'undated') : undefined}
                          data-gh-category={github ? (p.options.categories[0] ?? '') : undefined}
                        >
                          <time dateTime={p.meta.date ?? undefined}>{p.meta.date ? p.meta.date.slice(5) : '—'}</time>
                          <div className="tx-gh-archive-main">
                            <a href={env.router.relativeHref(current, `blog/${p.slug}/index.html`)} lang={p.meta.lang || undefined}>
                              <RenderTitle title={p.meta.title} inlines={p.meta.title_inlines} />
                            </a>
                            <GitHubArchiveItemMeta env={env} post={p} />
                          </div>
                        </li>
                      );
                    })}
                  </ul>
                </section>
              ))}
            </div>
          </div>
        </div>
      </main>
    </PageShell>,
  );
}

export function renderTagsPage(env: PageRenderEnv): string {
  const current = 'tags/index.html';
  const github = !!env.config.theme.github;
  return renderHtmlDocument(
    <PageShell
      env={env}
      currentHtmlPath={current}
      title={`${env.i18n.tUi('tags')} · ${env.config.site.title}`}
      alternateTitle={i18nForTitle(env,'tags',env.config.site.title)}
      shellClass="tx-shell-home"
      activeNav="tags"
    >
      <main data-tx-part="main" className={github ? 'tx-home tx-gh-works-main' : 'tx-home'}>
        <div className={github ? 'tx-gh-works-page' : undefined}>
          <GitHubProfileAside env={env} current={current} />
          <div className={github ? 'tx-gh-works-col' : undefined}>
            <h1>{ui(env.i18n,'tags')}</h1>
            {github && (
              <GitHubTaxonomyToolbar kind="tags" filters={[]} total={env.siteIr.tags.length} />
            )}
            <div className="tx-tag-cloud">
              {env.siteIr.tags.map((entry) => (
                <a
                  key={entry.slug}
                  className="tx-tag-pill"
                  href={`#${entry.slug}`}
                  data-gh-tag-slug={github ? entry.slug : undefined}
                >
                  {entry.tag} <span>{entry.targets.length}</span>
                </a>
              ))}
            </div>
            {env.siteIr.tags.map((entry) => {
              const searchText = [
                entry.tag,
                entry.slug,
                ...entry.targets.flatMap((t) => [t.title, t.book_title]),
              ]
                .filter(Boolean)
                .join(' ')
                .toLowerCase();
              return (
                <section
                  key={entry.slug}
                  id={entry.slug}
                  className="tx-tag-section"
                  data-gh-search={github ? searchText : undefined}
                >
                  <div className={github ? 'tx-gh-tag-head' : undefined}>
                    {github && <GitHubIcon icon={TagIcon} />}
                    <h2>{entry.tag}</h2>
                    {github && <span className="tx-gh-only tx-gh-count">{entry.targets.length}</span>}
                  </div>
                  <ul>
                    {entry.targets.map((t, idx) => {
                      const dest = env.router.pagePath(t.work_id, t.page_id);
                      return (
                        <li key={idx}>
                          {github && <GitHubIcon icon={t.book_title ? BookIcon : FileIcon} />}
                          <a href={env.router.relativeHref(current, dest)}>{t.title}</a>
                          {t.book_title ? (
                            <span className="tx-muted">
                              <span className="tx-gh-hide"> · </span>
                              {t.book_title}
                            </span>
                          ) : null}
                        </li>
                      );
                    })}
                  </ul>
                </section>
              );
            })}
          </div>
        </div>
      </main>
    </PageShell>,
  );
}

export function renderAboutPage(env: PageRenderEnv, about: AboutIrV3): string {
  const current = 'about/index.html';
  const github = !!env.config.theme.github;
  const displayTitle = about.title ?? env.i18n.tUi('about');
  const aboutFile = about.source ? about.source.split(/[\\/]/).at(-1) || 'about.md' : 'about.md';
  const ctx: RenderCtx = {
    currentHtmlPath: current,
    currentWorkId: 'about',
    reader: env.reader, footnotes: collectFootnotes(about.blocks),
    router: env.router,
    config: env.config,
    i18n: env.i18n,
    highlights: env.highlights,
    bibliography: about.bibliography,
    bibTargetHtmlPath: current,
  };
  return renderHtmlDocument(
    <PageShell
      env={env}
      currentHtmlPath={current}
      blocks={about.blocks}
      title={`${displayTitle} · ${env.config.site.title}`}
      shellClass="tx-shell-home"
      activeNav="about"
    >
      <main data-tx-part="main" className={github ? 'tx-home tx-gh-works-main' : 'tx-home'}>
        <div className={github ? 'tx-gh-works-page' : undefined}>
          <GitHubProfileAside env={env} current={current} />
          <div className={github ? 'tx-gh-works-col' : undefined}>
            <div className={github ? 'tx-gh-doc-box' : undefined}>
              <GitHubBoxHead
                env={env}
                icon={PersonIcon}
                label={`${githubAccount(env)} / ${aboutFile}`}
                meta={`${about.word_count.toLocaleString('en-US')} words · ${about.reading_minutes} min read`}
              />
              <article className="tx-prose" data-tx-part="prose">
                <h1 id="sec-texel-post">
                  <RenderTitle title={displayTitle} inlines={about.title_inlines} ctx={ctx} />
                </h1>
                <RenderBlocks blocks={about.blocks} ctx={ctx} />
                <Footnotes ctx={ctx}/>
                <BibliographyList entries={about.bibliography} title={ui(env.i18n,'references')} />
              </article>
            </div>
          </div>
        </div>
      </main>
    </PageShell>,
  );
}

// ---------------------------------------------------------------------------
// 2. Book Reader Shell (Collapsible Left Sidebar + 45rem Prose + Right Outline)
// ---------------------------------------------------------------------------

function RenderPartHeading({ env, part, ctx }: { env: PageRenderEnv; part: PartIrV3; ctx?: RenderCtx }) {
  const prefix = env.i18n.formatPartLabel(part.number);
  return (
    <>
      {prefix ? `${prefix} ` : null}
      <RenderTitle title={part.title} inlines={part.title_inlines} ctx={ctx} />
    </>
  );
}

function RenderChapterHeading({
  env,
  chapter,
  isAppendix = false,
  ctx,
}: {
  env: PageRenderEnv;
  chapter: ChapterIrV3;
  isAppendix?: boolean;
  ctx?: RenderCtx;
}) {
  const prefix = env.i18n.formatChapterLabel(chapter.number, isAppendix);
  return (
    <>
      {prefix ? `${prefix} ` : null}
      <RenderTitle title={chapter.title} inlines={chapter.title_inlines} ctx={ctx} />
    </>
  );
}

function formatBookRowMetrics(env: PageRenderEnv, wordCount: number, readingMinutes: number): string {
  const books = env.config.theme.github?.books;
  return [
    books?.showWordCount && wordCount > 0 ? `${wordCount.toLocaleString('en-US')} words` : null,
    books?.showReadingTime && readingMinutes > 0 ? `${readingMinutes} min read` : null,
  ].filter(Boolean).join(' · ');
}

function BookSidebar({
  env,
  book,
  currentHtmlPath,
  activeChapterId,
  activePartId,
  activeRefs,
  isExamples,
}: {
  env: PageRenderEnv;
  book: BookWorkIrV3;
  currentHtmlPath: string;
  activeChapterId?: string;
  activePartId?: string;
  activeRefs?: boolean;
  isExamples?: boolean;
}) {
  const bookIndex = `books/${book.slug}/index.html`;
  const github = !!env.config.theme.github;
  const ghTree = github && !isExamples;
  const refsLabel = ui(env.i18n, 'references');
  return (
    <>
      <aside id="tx-book-sidebar" className="tx-book-sidebar" {...uiAttr(env.i18n,'aria-label','bookNav')}>
        <div className="tx-sidebar-inner">
          <div className="tx-gh-files-top">
            {ghTree && (
              <div className="tx-gh-only tx-gh-files-bar">
                <button
                  type="button"
                  className="tx-gh-files-toggle"
                  aria-label="Collapse files"
                  title="Collapse files"
                >
                  <GitHubIcon icon={SidebarCollapseIcon} />
                </button>
                <span className="tx-gh-files-heading">Files</span>
              </div>
            )}
            <a
              className={currentHtmlPath === bookIndex ? 'tx-sidebar-title is-active' : 'tx-sidebar-title'}
              href={env.router.relativeHref(currentHtmlPath, bookIndex)}
              title={book.meta.title}
            >
              {github && <GitHubIcon icon={RepoIcon}/>}
              <span><RenderTitle title={book.meta.title} inlines={book.meta.title_inlines} /></span>
            </a>
            {ghTree && (
              <div className="tx-gh-only tx-gh-file-filter">
                <GitHubIcon icon={SearchIcon} />
                <input
                  type="search"
                  className="tx-gh-file-search"
                  placeholder="Go to file"
                  aria-label="Go to file"
                  autoComplete="off"
                />
              </div>
            )}
          </div>
          <ul className="tx-sidebar-tree">
          {book.has_parts
            ? book.parts.map((part) => {
                const partLabel = env.i18n.formatPartHeading(part.number, part.title);
                return (
                <li key={part.id} className="tx-sidebar-part">
                  <div className={activePartId === part.id ? 'tx-gh-part-row is-active' : 'tx-gh-part-row'}>
                    {ghTree && (
                      <button
                        type="button"
                        className="tx-gh-only tx-gh-tree-toggle"
                        aria-expanded="true"
                        aria-label={`Toggle ${partLabel}`}
                      >
                        <GitHubIcon icon={ChevronDownIcon} size={12} />
                        <GitHubIcon icon={ChevronRightIcon} size={12} />
                      </button>
                    )}
                    <a
                      className={activePartId === part.id ? 'tx-sidebar-part-link is-active' : 'tx-sidebar-part-link'}
                      href={env.router.relativeHref(currentHtmlPath, `books/${book.slug}/parts/${part.id}.html`)}
                      title={partLabel}
                    >
                      {github && <GitHubIcon icon={FileDirectoryOpenFillIcon}/>}
                      {github && <GitHubIcon icon={FileDirectoryFillIcon}/>}
                      <span><RenderPartHeading env={env} part={part} /></span>
                    </a>
                  </div>
                  <ul>
                    {part.chapters.map((ch) => {
                      const chLabel = env.i18n.formatChapterHeading(ch.number, ch.title, false);
                      return (
                      <li key={ch.id}>
                        <a
                          className={activeChapterId === ch.id ? 'is-active' : undefined}
                          href={env.router.relativeHref(
                            currentHtmlPath,
                            `books/${book.slug}/chapters/${ch.id}.html`,
                          )}
                          title={chLabel}
                        >
                          {github && <GitHubIcon icon={ch.source_kind === 'notebook' ? FileCodeIcon : FileIcon}/>}
                          <span><RenderChapterHeading env={env} chapter={ch} /></span>
                        </a>
                      </li>
                      );
                    })}
                  </ul>
                </li>
                );
              })
            : book.chapters.map((ch) => {
                const chLabel = env.i18n.formatChapterHeading(ch.number, ch.title, false);
                return (
                <li key={ch.id}>
                  <a
                    className={activeChapterId === ch.id ? 'is-active' : undefined}
                    href={env.router.relativeHref(
                      currentHtmlPath,
                      `books/${book.slug}/chapters/${ch.id}.html`,
                    )}
                    title={chLabel}
                  >
                    {github && <GitHubIcon icon={ch.source_kind === 'notebook' ? FileCodeIcon : FileIcon}/>}
                    <span><RenderChapterHeading env={env} chapter={ch} /></span>
                  </a>
                </li>
                );
              })}
          {book.appendices.map((app) => {
            const appLabel = env.i18n.formatChapterHeading(app.number, app.title, true);
            return (
            <li key={app.id}>
              <a
                className={activeChapterId === app.id ? 'is-active' : undefined}
                href={env.router.relativeHref(
                  currentHtmlPath,
                  `books/${book.slug}/chapters/${app.id}.html`,
                )}
                title={appLabel}
              >
                {github && <GitHubIcon icon={app.source_kind === 'notebook' ? FileCodeIcon : FileIcon}/>}
                <span><RenderChapterHeading env={env} chapter={app} isAppendix={true} /></span>
              </a>
            </li>
            );
          })}
          {book.bibliography.length > 0 ? (
            <li>
              <a
                className={activeRefs ? 'is-active' : undefined}
                href={env.router.relativeHref(currentHtmlPath, `books/${book.slug}/references.html`)}
                {...uiAttr(env.i18n, 'title', 'references')}
              >
                {github && <GitHubIcon icon={BookIcon}/>}
                <span>{refsLabel}</span>
              </a>
            </li>
          ) : null}
        </ul>
      </div>
        <div className="tx-sidebar-resizer" role="separator" aria-orientation="vertical" {...uiAttr(env.i18n,'aria-label','resizeSidebar')} tabIndex={0} />
      </aside>
      <div className="tx-sidebar-backdrop" hidden />
    </>
  );
}

export function renderBookHomePage(env: PageRenderEnv, book: BookWorkIrV3): string {
  const current = `books/${book.slug}/index.html`;
  const github = !!env.config.theme.github;
  const switcher = env.config.theme.switcher;
  const stats = bookChapterStats(book);
  const ctx: RenderCtx = {
    currentHtmlPath: current,
    currentWorkId: book.id,
    reader: env.reader, footnotes: collectFootnotes(book.intro_blocks),
    router: env.router,
    config: env.config,
    i18n: env.i18n,
    highlights: env.highlights,
    bibliography: book.bibliography,
    bibTargetHtmlPath: `books/${book.slug}/references.html`,
  };
  if (book.slug === env.config.exampleBook) {
    return renderHtmlDocument(
      <PageShell env={env} currentHtmlPath={current} blocks={book.intro_blocks}
        title={`${book.meta.title} · ${env.config.site.title}`} shellClass="tx-shell-catalog" activeNav="syntax">
        <ExampleCatalog book={book} ctx={ctx}/>
      </PageShell>,
    );
  }
  return renderHtmlDocument(
    <PageShell
      env={env}
      currentHtmlPath={current}
      blocks={book.intro_blocks}
      title={`${book.meta.title} · ${env.config.site.title}`}
      githubTitle={`${githubAccount(env)}/${book.slug}: ${book.meta.title}`}
      shellClass="tx-shell-book"
      activeNav="books"
      hasSidebar={true}
    >
      <div className="tx-book-shell">
        <BookSidebar env={env} book={book} currentHtmlPath={current} />
        <main data-tx-part="main" className="tx-book-main">
          <GitHubBookHeader
            env={env}
            current={current}
            book={book}
            badge={stats.notebooks > 0 ? 'Book · Notebook' : 'Book'}
          />
          {github && (
            <section className="tx-gh-only tx-gh-dir-box" aria-label="Book contents">
              <div className="tx-gh-dir-head">
                <span className="tx-gh-dir-head-name">Name</span>
                <span className="tx-gh-dir-head-desc">Summary</span>
                <span className="tx-gh-dir-head-meta">
                  {`${stats.chapters} ${stats.chapters === 1 ? 'chapter' : 'chapters'}`}
                </span>
              </div>
              <ol className="tx-contents tx-gh-dir-table">
                {book.has_parts
                  ? book.parts.map((part) => {
                      const partWords = part.chapters.reduce((sum, ch) => sum + ch.word_count, 0);
                      const partMins = part.chapters.reduce((sum, ch) => sum + ch.reading_minutes, 0);
                      const partPreview = part.chapters.map((ch) => ch.title).slice(0, 2).join(' · ');
                      const partMeta = [
                        `${part.chapters.length} ${part.chapters.length === 1 ? 'chapter' : 'chapters'}`,
                        formatBookRowMetrics(env, partWords, partMins),
                      ].filter(Boolean).join(' · ');
                      return (
                        <li key={part.id}>
                          <a href={env.router.relativeHref(current, env.router.pagePath(book.id, part.id))}>
                            <span className="tx-gh-dir-col-name">
                              <GitHubIcon icon={FileDirectoryFillIcon} />
                              <span><RenderPartHeading env={env} part={part} /></span>
                            </span>
                            <span className="tx-gh-dir-col-desc">{partPreview}</span>
                            <span className="tx-gh-dir-col-meta">{partMeta}</span>
                          </a>
                        </li>
                      );
                    })
                  : book.chapters.map((ch) => {
                      const chMeta = formatBookRowMetrics(env, ch.word_count, ch.reading_minutes);
                      return (
                        <li key={ch.id}>
                          <a href={env.router.relativeHref(current, env.router.pagePath(book.id, ch.id))}>
                            <span className="tx-gh-dir-col-name">
                              <GitHubIcon icon={ch.source_kind === 'notebook' ? FileCodeIcon : FileIcon} />
                              <span><RenderChapterHeading env={env} chapter={ch} /></span>
                            </span>
                            <span className="tx-gh-dir-col-desc">{ch.summary ?? ''}</span>
                            <span className="tx-gh-dir-col-meta">{chMeta}</span>
                          </a>
                        </li>
                      );
                    })}
                {book.appendices.map((app, i) => {
                  const appMeta = formatBookRowMetrics(env, app.word_count, app.reading_minutes);
                  return (
                    <li key={app.id} id={i === 0 ? 'part-texel-appendices' : undefined}>
                      <a href={env.router.relativeHref(current, env.router.pagePath(book.id, app.id))}>
                        <span className="tx-gh-dir-col-name">
                          <GitHubIcon icon={app.source_kind === 'notebook' ? FileCodeIcon : FileIcon} />
                          <span><RenderChapterHeading env={env} chapter={app} isAppendix={true} /></span>
                        </span>
                        <span className="tx-gh-dir-col-desc">{app.summary ?? ''}</span>
                        <span className="tx-gh-dir-col-meta">{appMeta}</span>
                      </a>
                    </li>
                  );
                })}
                {book.bibliography.length > 0 ? (
                  <li key="references">
                    <a href={env.router.relativeHref(current, `books/${book.slug}/references.html`)}>
                      <span className="tx-gh-dir-col-name">
                        <GitHubIcon icon={BookIcon} />
                        <span>{ui(env.i18n, 'references')}</span>
                      </span>
                      <span className="tx-gh-dir-col-desc" />
                      <span className="tx-gh-dir-col-meta">
                        {`${book.bibliography.length} ${book.bibliography.length === 1 ? 'entry' : 'entries'}`}
                      </span>
                    </a>
                  </li>
                ) : null}
              </ol>
            </section>
          )}
          <div className="tx-gh-doc-box">
            <GitHubBoxHead
              env={env}
              icon={BookIcon}
              label="README.md"
              meta={[
                `${stats.chapters} ${stats.chapters === 1 ? 'chapter' : 'chapters'}`,
                env.config.theme.github?.books.showWordCount && stats.wordCount > 0 ? `${stats.wordCount.toLocaleString('en-US')} words` : null,
                env.config.theme.github?.books.showReadingTime && stats.readingMinutes > 0 ? `${stats.readingMinutes} min read` : null,
              ].filter(Boolean).join(' · ')}
            />
            <article className="tx-prose" data-tx-part="prose">
              <h1><RenderTitle title={book.meta.title} inlines={book.meta.title_inlines} ctx={ctx} /></h1>
              {book.meta.subtitle ? <p className="tx-work-subtitle">{book.meta.subtitle}</p> : null}
              <RenderBlocks blocks={book.intro_blocks} ctx={ctx} />
              <Footnotes ctx={ctx}/>
              {(!github || switcher) && (
                <ol className="tx-contents" data-gh-hidden={github ? '' : undefined}>
                  {(book.has_parts ? book.parts : book.chapters).map((item) => {
                    const icon = book.has_parts
                      ? FileDirectoryIcon
                      : 'source_kind' in item && item.source_kind === 'notebook'
                        ? FileCodeIcon
                        : FileIcon;
                    return (
                      <li key={item.id}>
                        <a href={env.router.relativeHref(current, env.router.pagePath(book.id, item.id))}>
                          {github && <GitHubIcon icon={icon} />}
                          <span><RenderTitle title={item.title} inlines={item.title_inlines} /></span>
                        </a>
                      </li>
                    );
                  })}
                  {book.appendices.map((item, i) => (
                    <li key={item.id} id={!github && i === 0 ? 'part-texel-appendices' : undefined}>
                      <a href={env.router.relativeHref(current, env.router.pagePath(book.id, item.id))}>
                        {github && <GitHubIcon icon={item.source_kind === 'notebook' ? FileCodeIcon : FileIcon} />}
                        <span><RenderTitle title={item.title} inlines={item.title_inlines} /></span>
                      </a>
                    </li>
                  ))}
                </ol>
              )}
            </article>
          </div>
        </main>
      </div>
    </PageShell>,
  );
}

export function renderBookPartPage(env: PageRenderEnv, book: BookWorkIrV3, part: PartIrV3): string {
  const current = `books/${book.slug}/parts/${part.id}.html`;
  const github = !!env.config.theme.github;
  const switcher = env.config.theme.switcher;
  const graphFocus = `${book.id}::${part.id}`;
  const graphHref = env.config.graph.enabled
    ? `${env.router.relativeHref(current, 'graph.html')}?focus=${encodeURIComponent(graphFocus)}`
    : undefined;
  const ctx: RenderCtx = {
    currentHtmlPath: current,
    currentWorkId: book.id,
    reader: env.reader, footnotes: collectFootnotes(part.intro_blocks),
    router: env.router,
    config: env.config,
    i18n: env.i18n,
    highlights: env.highlights,
    bibliography: book.bibliography,
    bibTargetHtmlPath: `books/${book.slug}/references.html`,
  };
  return renderHtmlDocument(
    <PageShell
      env={env}
      currentHtmlPath={current}
      blocks={part.intro_blocks}
      title={`${part.title} · ${book.meta.title}`}
      githubTitle={`${part.title} · ${githubAccount(env)}/${book.slug}`}
      shellClass="tx-shell-book"
      activeNav={book.slug === env.config.exampleBook ? 'syntax' : 'books'}
      hasSidebar={true}
      graphFocus={graphFocus}
    >
      <div className="tx-book-shell">
        <BookSidebar env={env} book={book} currentHtmlPath={current} activePartId={part.id} />
        <main data-tx-part="main" className="tx-book-main">
          <GitHubBookHeader
            env={env}
            current={current}
            book={book}
            pageLabel={part.id}
            badge="Part"
            graphHref={graphHref}
          />
          {github && (
            <section className="tx-gh-only tx-gh-dir-box" aria-label="Part contents">
              <div className="tx-gh-dir-head">
                <span className="tx-gh-dir-head-name">Name</span>
                <span className="tx-gh-dir-head-desc">Summary</span>
                <span className="tx-gh-dir-head-meta">
                  {`${part.chapters.length} ${part.chapters.length === 1 ? 'chapter' : 'chapters'}`}
                </span>
              </div>
              <ul className="tx-toc tx-gh-dir-table">
                <li className="tx-gh-dir-parent">
                  <a
                    href={env.router.relativeHref(current, `books/${book.slug}/index.html`)}
                    aria-label="Parent directory"
                  >
                    <span className="tx-gh-dir-col-name">
                      <GitHubIcon icon={FileDirectoryFillIcon} />
                      <span>..</span>
                    </span>
                    <span className="tx-gh-dir-col-desc" />
                    <span className="tx-gh-dir-col-meta" />
                  </a>
                </li>
                {part.chapters.map((ch) => {
                  const chMeta = formatBookRowMetrics(env, ch.word_count, ch.reading_minutes);
                  return (
                    <li key={ch.id}>
                      <a href={env.router.relativeHref(current, `books/${book.slug}/chapters/${ch.id}.html`)}>
                        <span className="tx-gh-dir-col-name">
                          <GitHubIcon icon={ch.source_kind === 'notebook' ? FileCodeIcon : FileIcon} />
                          <span><RenderChapterHeading env={env} chapter={ch} /></span>
                        </span>
                        <span className="tx-gh-dir-col-desc">{ch.summary ?? ''}</span>
                        <span className="tx-gh-dir-col-meta">{chMeta}</span>
                      </a>
                    </li>
                  );
                })}
              </ul>
            </section>
          )}
          <div className="tx-gh-doc-box">
            <GitHubBoxHead
              env={env}
              icon={FileDirectoryIcon}
              label={part.id}
              meta={`${part.chapters.length} ${part.chapters.length === 1 ? 'chapter' : 'chapters'}`}
            />
            <article className="tx-prose" data-tx-part="prose">
              <h1 id={part.id}><RenderPartHeading env={env} part={part} ctx={ctx} /></h1>
              <RenderBlocks blocks={part.intro_blocks} ctx={ctx} />
              <Footnotes ctx={ctx}/>
              {(!github || switcher) && (
                <ul className="tx-toc" data-tx-part="toc" data-gh-hidden={github ? '' : undefined}>
                  {part.chapters.map((ch) => (
                    <li key={ch.id}>
                      <a href={env.router.relativeHref(current, `books/${book.slug}/chapters/${ch.id}.html`)}>
                        {github && <GitHubIcon icon={ch.source_kind === 'notebook' ? FileCodeIcon : FileIcon} />}
                        <span><RenderChapterHeading env={env} chapter={ch} /></span>
                      </a>
                    </li>
                  ))}
                </ul>
              )}
            </article>
          </div>
        </main>
      </div>
    </PageShell>,
  );
}

export function renderBookChapterPage(
  env: PageRenderEnv,
  book: BookWorkIrV3,
  chapter: ChapterIrV3,
  prev: ChapterIrV3 | null,
  next: ChapterIrV3 | null,
  isAppendix = false,
): string {
  const current = `books/${book.slug}/chapters/${chapter.id}.html`;
  const github = !!env.config.theme.github;
  const bibTarget =
    chapter.bibliography.length > 0 ? current : `books/${book.slug}/references.html`;
  const graphFocus = `${book.id}::${chapter.id}`;
  const graphHref = env.config.graph.enabled
    ? `${env.router.relativeHref(current, 'graph.html')}?focus=${encodeURIComponent(graphFocus)}`
    : undefined;
  const isNotebook = chapter.source_kind === 'notebook';
  const fileLabel = `${chapter.id}.${isNotebook ? 'ipynb' : 'md'}`;
  const ctx: RenderCtx = {
    currentHtmlPath: current,
    currentWorkId: book.id,
    reader: env.reader,
    footnotes: collectFootnotes([...chapter.intro_blocks, ...chapter.sections.flatMap(s=>s.blocks)]),
    router: env.router,
    config: env.config,
    i18n: env.i18n,
    highlights: env.highlights,
    bibliography: chapter.bibliography.length > 0 ? chapter.bibliography : book.bibliography,
    bibTargetHtmlPath: bibTarget,
  };
  const backlinks = collectPageBacklinks(env.siteIr, book.id, chapter.id);
  const examples = book.slug === env.config.exampleBook;
  const parentPart = book.has_parts
    ? book.parts.find((p) => p.chapters.some((c) => c.id === chapter.id))
    : undefined;

  return renderHtmlDocument(
    <PageShell
      env={env}
      currentHtmlPath={current}
      blocks={[...chapter.intro_blocks, ...chapter.sections.flatMap(s => s.blocks)]}
      title={`${chapter.title} · ${book.meta.title}`}
      githubTitle={`${chapter.title} · ${githubAccount(env)}/${book.slug}`}
      shellClass="tx-shell-book"
      activeNav={examples ? 'syntax' : 'books'}
      hasSidebar={true}
      graphFocus={graphFocus}
    >
      <div className={examples ? 'tx-book-shell tx-examples' : 'tx-book-shell'}>
        <BookSidebar env={env} book={book} currentHtmlPath={current} activeChapterId={chapter.id} isExamples={examples} />
        <main data-tx-part="main" className="tx-book-main">
          {!examples && (
            <GitHubBookHeader
              env={env}
              current={current}
              book={book}
              partLabel={parentPart?.id}
              partHref={parentPart ? env.router.relativeHref(current, `books/${book.slug}/parts/${parentPart.id}.html`) : undefined}
              pageLabel={fileLabel}
              badge={isNotebook ? 'Notebook' : isAppendix ? 'Appendix' : 'Chapter'}
              isNotebook={isNotebook}
              graphHref={graphHref}
            />
          )}
          {!examples && (
            <FolioChapterMasthead
              env={env}
              current={current}
              book={book}
              chapter={chapter}
              partTitle={parentPart?.title}
              isAppendix={isAppendix}
              graphHref={graphHref}
            />
          )}
          <div className="tx-gh-doc-box">
            {!examples && (
              <GitHubBoxHead
                env={env}
                icon={isNotebook ? FileCodeIcon : FileIcon}
                label={fileLabel}
                meta={[
                  env.config.theme.github?.books.showWordCount ? `${chapter.word_count.toLocaleString('en-US')} words` : null,
                  env.config.theme.github?.books.showReadingTime ? `${chapter.reading_minutes} min read` : null,
                ].filter(Boolean).join(' · ') || undefined}
                hasOutline={chapter.toc.length > 0}
              />
            )}
            <article className="tx-prose" data-tx-part="prose">
              <h1 id={chapter.id}>
                <RenderChapterHeading env={env} chapter={chapter} isAppendix={isAppendix} ctx={ctx} />
              </h1>
              {chapter.tags.length > 0 ? (
                <ul className="tx-tag-list">
                  {chapter.tags.map((t) => (
                    <li key={t} className="tx-tag">{t}</li>
                  ))}
                </ul>
              ) : null}

              {chapter.intro_blocks.length > 0 && (
                <div id={`auto-intro-${chapter.id}`}>
                  <RenderBlocks blocks={chapter.intro_blocks} ctx={ctx} />
                </div>
              )}
              {examples && <ExampleControls chapter={chapter} ctx={ctx}/>}

              {chapter.sections.map((sec) => (
                <section key={sec.id} id={sec.id} data-section-id={sec.id}>
                  <h2>
                    {sec.number ? <span className="tx-heading-num">{sec.number} </span> : null}
                    {examples ? (
                      <a className="tx-example-link" href={'#' + sec.id}>
                        <RenderTitle title={sec.title} inlines={sec.title_inlines} />
                      </a>
                    ) : (
                      <RenderTitle title={sec.title} inlines={sec.title_inlines} ctx={ctx} />
                    )}
                  </h2>
                  {examples ? <ExampleBlocks blocks={sec.blocks} ctx={ctx}/> : <RenderBlocks blocks={sec.blocks} ctx={ctx} />}
                </section>
              ))}

              <Footnotes ctx={ctx}/>
              {chapter.bibliography.length > 0 ? (
                <BibliographyList entries={chapter.bibliography} title={ui(env.i18n,'references')} />
              ) : null}
              <BacklinksSection items={backlinks} ctx={ctx} />
            </article>
          </div>

          {prev || next ? (
            <nav className="tx-pager" {...uiAttr(env.i18n,'aria-label','chapterPagination')}>
              {prev ? (
                <a
                  href={env.router.relativeHref(current, `books/${book.slug}/chapters/${prev.id}.html`)}
                  {...uiAttr(env.i18n,'title','prevChapter')}
                >
                  <span className="tx-pager-arrow">←</span>
                  <span><RenderTitle title={prev.title} inlines={prev.title_inlines} /></span>
                </a>
              ) : (
                <span />
              )}
              {next ? (
                <a
                  href={env.router.relativeHref(current, `books/${book.slug}/chapters/${next.id}.html`)}
                  {...uiAttr(env.i18n,'title','nextChapter')}
                >
                  <span><RenderTitle title={next.title} inlines={next.title_inlines} /></span>
                  <span className="tx-pager-arrow">→</span>
                </a>
              ) : (
                <span />
              )}
            </nav>
          ) : null}
        </main>

        {!examples && chapter.toc.length > 0 ? (
          <>
            <aside id="tx-book-outline" className="tx-book-aside" {...uiAttr(env.i18n,'aria-label','outline')}>
              <nav className="tx-outline" data-tx-part="toc">
                {github && (
                  <>
                    <div className="tx-gh-only tx-gh-outline-head">
                      <span className="tx-gh-outline-heading">Outline</span>
                      <button
                        type="button"
                        className="tx-gh-outline-close"
                        aria-label="Close outline"
                        title="Close outline"
                      >
                        <GitHubIcon icon={XIcon} />
                      </button>
                    </div>
                    <div className="tx-gh-only tx-gh-outline-filter">
                      <GitHubIcon icon={FilterIcon} />
                      <input
                        type="search"
                        className="tx-gh-outline-search"
                        placeholder="Filter headings"
                        aria-label="Filter headings"
                        autoComplete="off"
                      />
                    </div>
                  </>
                )}
                <div className="tx-outline-title">{ui(env.i18n,'outline')}</div>
                <ul className="tx-outline-list">
                  {chapter.toc.map((item: TocItemV3) => (
                    <li key={item.anchor} data-level={item.level}>
                      <a href={`#${item.anchor}`}>
                        {item.number ? `${item.number} ` : ''}
                        <RenderTitle title={item.title} inlines={item.title_inlines} />
                      </a>
                    </li>
                  ))}
                </ul>
                {github && <p className="tx-gh-only tx-gh-outline-empty" hidden>No matching headings</p>}
              </nav>
            </aside>
            {github && <div className="tx-gh-only tx-gh-outline-backdrop" hidden />}
          </>
        ) : null}
      </div>
    </PageShell>,
  );
}

export function renderBookReferencesPage(env: PageRenderEnv, book: BookWorkIrV3): string {
  const current = `books/${book.slug}/references.html`;
  return renderHtmlDocument(
    <PageShell
      env={env}
      currentHtmlPath={current}
      title={`${env.i18n.tUi('references')} · ${book.meta.title}`}
      githubTitle={`${githubUi.tUi('references')} · ${githubAccount(env)}/${book.slug}`}
      alternateTitle={i18nForTitle(env,'references',book.meta.title)}
      shellClass="tx-shell-book"
      activeNav={book.slug === env.config.exampleBook ? 'syntax' : 'books'}
      hasSidebar={true}
    >
      <div className="tx-book-shell">
        <BookSidebar env={env} book={book} currentHtmlPath={current} activeRefs={true} />
        <main data-tx-part="main" className="tx-book-main">
          <GitHubBookHeader env={env} current={current} book={book} pageLabel="references" badge="References" />
          <div className="tx-gh-doc-box">
            <GitHubBoxHead env={env} icon={BookIcon} label="references.bib" />
            <article className="tx-prose" data-tx-part="prose">
              <h1>{ui(env.i18n,'references')}</h1>
              <BibliographyList entries={book.bibliography} title={book.meta.title} />
            </article>
          </div>
        </main>
      </div>
    </PageShell>,
  );
}

// ---------------------------------------------------------------------------
// 3. Knowledge Graph Page
// ---------------------------------------------------------------------------

export function renderGraphPage(env: PageRenderEnv): string {
  const { i18n, config } = env;
  const github = !!config.theme.github;
  return renderHtmlDocument(
    <PageShell
      env={env}
      currentHtmlPath="graph.html"
      title={`${i18n.tUi('graph')} · ${config.site.title}`}
      alternateTitle={i18nForTitle(env,'graph',config.site.title)}
      shellClass="tx-shell-graph"
      activeNav="graph"
      includeGraphScripts={true}
    >
      <main data-tx-part="main" className="tx-graph-main">
        <div className={github ? 'tx-gh-graph-head' : undefined}>
          <div className={github ? 'tx-gh-graph-title' : undefined}>
            {github && <GitHubIcon icon={ShareAndroidIcon} />}
            <h1>{ui(env.i18n,'graph')}</h1>
          </div>
          {github && (
            <div className="tx-gh-only tx-gh-doc-actions">
              <a className="tx-gh-btn" href={env.router.relativeHref('graph.html', 'index.html')}>
                <GitHubIcon icon={BookIcon} />
                <span>Overview</span>
              </a>
            </div>
          )}
        </div>
        <div className="tx-graph-toolbar">
          <label>
            {ui(env.i18n,'graphMode')}
            <select id="tx-graph-mode">
              <option value="local" {...uiAttr(i18n,'text','graphLocal')} />
              <option value="global" {...uiAttr(i18n,'text','graphGlobal')} />
            </select>
          </label>
          <label>
            {ui(env.i18n,'graphFocus')}
            <select id="tx-graph-focus" />
          </label>
          <label>
            {ui(env.i18n,'graphDepth')}
            <select id="tx-graph-depth" defaultValue="2">
              <option value="1">1</option>
              <option value="2">2</option>
              <option value="3">3</option>
            </select>
          </label>
          <label>
            {ui(env.i18n,'graphKind')}
            <select id="tx-graph-kind" defaultValue="all">
              <option value="all" {...uiAttr(i18n,'text','graphAll')} />
            </select>
          </label>
          <label>
            {ui(env.i18n,'graphRelation')}
            <select id="tx-graph-relation" defaultValue="all">
              <option value="all" {...uiAttr(i18n,'text','graphAll')} />
            </select>
          </label>
          <label>
            {ui(env.i18n,'graphPart')}
            <select id="tx-graph-part" defaultValue="all">
              <option value="all" {...uiAttr(i18n,'text','graphAll')} />
            </select>
          </label>
          <label>
            {ui(env.i18n,'graphFilter')}
            <input
              id="tx-graph-search"
              type="search"
              {...uiAttr(env.i18n,'placeholder','graphFilterPlaceholder')}
            />
          </label>
          <label>
            <input id="tx-graph-contains" type="checkbox" /> {ui(env.i18n,'graphContains')}
          </label>
          <button type="button" id="tx-graph-zoom-in" {...uiAttr(env.i18n,'aria-label','graphZoomIn')}>+</button>
          <button type="button" id="tx-graph-zoom-out" {...uiAttr(env.i18n,'aria-label','graphZoomOut')}>-</button>
          <button type="button" id="tx-graph-fit">{ui(env.i18n,'graphFit')}</button>
        </div>
        <p id="tx-graph-status" className="tx-graph-status" aria-live="polite" />
        <div className="tx-graph-layout">
          <div id="tx-graph-canvas" className="tx-graph-canvas" />
          <aside className="tx-graph-sidebar">
            <details className="tx-graph-card tx-graph-settings">
              <summary>{ui(env.i18n,'graphLayout')}</summary>
              <div className="tx-graph-controls">
                {([
                  ['center', 'graphCenter', 0.1, 2.5, 0.1, 1],
                  ['repel', 'graphRepel', 0.2, 3, 0.1, 1],
                  ['link', 'graphLink', 0.2, 3, 0.1, 1],
                  ['distance', 'graphDistance', 40, 240, 1, 100],
                ] as const).map(([key,label,min,max,step,value]) =>
                  <label key={key}>
                    <span>{ui(env.i18n,label)}<output id={'tx-graph-'+key+'-val'}>{value}</output></span>
                    <input id={'tx-graph-'+key} type="range" min={min} max={max} step={step} defaultValue={value}/>
                  </label>)}
                <label className="tx-graph-toggle">
                  <input id="tx-graph-arrows" type="checkbox" defaultChecked/>{ui(env.i18n,'graphArrows')}
                </label>
                <button id="tx-graph-reset" className="tx-graph-reset-btn">{ui(env.i18n,'graphReset')}</button>
              </div>
            </details>
            <section id="tx-graph-preview" className="tx-graph-panel" />
            <section className="tx-graph-panel">
              <ul id="tx-graph-list" className="tx-graph-list" />
            </section>
          </aside>
        </div>
      </main>
    </PageShell>,
  );
}

function collectPageBacklinks(siteIr: SiteIrV3, workId: string, pageId: string): BacklinkItemV3[] {
  const collected: BacklinkItemV3[] = [];
  const seen = new Set<string>();
  for (const [targetId, items] of Object.entries(siteIr.backlinks)) {
    const sym = siteIr.symbols[targetId];
    if (!sym || sym.work_id !== workId || sym.page_id !== pageId) continue;
    for (const item of items) {
      const k = `${item.work_id}::${item.page_id}::${item.source_id}`;
      if (!seen.has(k)) {
        seen.add(k);
        collected.push(item);
      }
    }
  }
  return collected;
}
