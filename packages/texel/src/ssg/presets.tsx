import { GitHubIcon } from './github-icon.js';
import { CalendarIcon, ClockIcon, PaintbrushIcon, TriangleDownIcon, MarkGithubIcon } from '@primer/octicons-react';
import { categoryColor } from './category-color.js';
import { ui, uiAttr } from './ui-language.js';
import { ProfileActivity } from './profile-activity.js';
import React from 'react';
import {
  ArrowRight, ArrowUpRight, BookOpen, Check, ChevronDown, Clock3, FileText, Folder,
  LibraryBig, Network, NotebookPen, Palette, X,
} from 'lucide-react';
import type { PageRenderEnv } from './pages.js';
import { themePresets, type BookWorkIrV3 } from '../types.js';
import { ProfileDetails } from './blog.js';

export function PresetPicker({env}: {env: PageRenderEnv}) {
  const choices = Object.entries(themePresets);
  const hexo = choices.findIndex(([id]) => id === 'next');
  return <>
    <button type="button" className="tx-preset-trigger" aria-haspopup="dialog"
      {...uiAttr(env.i18n,'aria-label','choosePreset')} {...uiAttr(env.i18n,'title','choosePreset')}>
      <GitHubIcon icon={PaintbrushIcon}/><Palette size={17}/><span>{themePresets[env.config.theme.preset]}</span><GitHubIcon icon={TriangleDownIcon}/><ChevronDown size={14}/>
    </button>
    <dialog className="tx-presets" aria-labelledby="tx-presets-title">
      <header><strong id="tx-presets-title">{ui(env.i18n,'choosePreset')}</strong>
        <form method="dialog"><button {...uiAttr(env.i18n,'aria-label','closeQr')}><X size={20}/></button></form>
      </header>
      {[choices.slice(0,hexo), choices.slice(hexo)].map((group,i) =>
        <section key={i}>
          <h2>{ui(env.i18n,i ? 'hexoLayouts' : 'layouts')}</h2>
          <div>{group.map(([id,name]) =>
            <button key={id} type="button" data-choice={id}>
              <i aria-hidden="true" data-preset={id}/>{name}<Check size={15}/>
            </button>)}</div>
        </section>)}
    </dialog>
  </>;
}

type Props = {env: PageRenderEnv; current: string};

// The same filter and article rail accompanies the reader in 3-hexo.
export function PostBrowser({env,current}: Props) {
  const {timeline,categories} = env.blog;
  if (!timeline.length) return null;
  return <aside className="tx-browser" {...uiAttr(env.i18n,'aria-label','blog')}>
    <div className="tx-filters">
      <button data-category="" aria-pressed="true">{ui(env.i18n,'graphAll')}</button>
      {[...categories.values()].filter(g => g.path.length === 1).map(g =>
        <button key={g.route} data-category={g.path[0]} aria-pressed="false">{g.path[0]}</button>)}
    </div>
    <div className="tx-results">
      <input type="search" {...uiAttr(env.i18n,'placeholder','findPost')} {...uiAttr(env.i18n,'aria-label','findPost')}/>
      {timeline.map(p => {
        const route = env.router.pagePath(p.id,'blog');
        return <a key={p.id} data-section={p.options.categories[0] ?? ''}
          data-keywords={p.meta.tags.join(' ')} aria-current={route === current ? 'page' : undefined}
          href={env.router.relativeHref(current,route)}>{p.meta.title}<time>{p.meta.date}</time></a>;
      })}
      <p hidden role="status">{ui(env.i18n,'noMatches')}</p>
    </div>
  </aside>;
}

export function Journal({env}: {env: PageRenderEnv}) {
  const {config:{site},blog,siteIr,router} = env;
  const books = siteIr.works.filter((w): w is BookWorkIrV3 => w.kind === 'book' && !w.meta.draft);
  const chapters = (book: BookWorkIrV3) => [...book.chapters, ...book.parts.flatMap(p=>p.chapters)];
  const posts = blog.timeline;
  const examples = books.find(b => b.slug === env.config.theme.exampleBook);
  const start = examples ? router.pagePath(examples.id,'index') : posts.length ? router.pagePath(posts[0].id,'blog') :
    books.length ? router.pagePath(books[0].id,'index') : undefined;
  const profile = site.profile;
  const github = env.config.theme.switcher || env.config.theme.preset === 'github';
  const more = (href: string) => <a href={href}>{ui(env.i18n,'seeAll')} <ArrowRight size={15}/></a>;
  const account = github && env.avatarAssetRel && profile?.social?.find(item=>item.icon==='github' && item.url);
  const column = <>
    {posts.length > 0 && <section className="tx-stories">
      <header><h2><FileText/>{ui(env.i18n,'latest')}</h2>{more('blog/index.html')}</header>
      <div>{posts.slice(0,6).map(p =>
        <article key={p.id}>
          <a href={router.pagePath(p.id,'blog')}>
            <FileText className="tx-repo-icon" size={16}/>
            {p.meta.cover_asset_id && <img src={'assets/'+p.meta.cover_asset_id} alt=""/>}
            <div>
              <h3>
                <span lang={p.meta.lang || undefined} data-gh-title={github ? p.meta.title : undefined}>{p.meta.title}</span>
                {github && <span className="tx-gh-only tx-gh-badge">Post</span>}
              </h3>
              {p.meta.summary && <p>
                {github && p.options.categories.length > 0 && <span className="tx-gh-only tx-gh-path">{p.options.categories.join(' / ')}</span>}
                {p.meta.summary}
              </p>}
              <small>
                {github && <b className="tx-gh-only tx-gh-category">
                  <i aria-hidden="true" style={{backgroundColor:categoryColor(p.options.categories[0],env.config.theme.categoryColors)}}/>
                  {p.options.categories[0] || ui(env.i18n,'uncategorized')}
                </b>}
                <time>{github && p.meta.date && <GitHubIcon icon={CalendarIcon}/>}{p.meta.date}</time>
                {p.meta.tags.slice(0,2).map(tag=><span key={tag}>{tag}</span>)}
                <em>{github && <GitHubIcon icon={ClockIcon}/>}<Clock3 size={13}/>{ui(env.i18n,l=>l.tUi('minRead').replace('{n}',String(p.reading_minutes)))}</em>
              </small>
            </div>
          </a>
        </article>)}</div>
    </section>}
    {github && <ProfileActivity env={env}/>}
    {books.length > 0 && <section className="tx-shelf">
      <header><h2><LibraryBig/>{ui(env.i18n,'shelf')}</h2>{more('books/index.html')}</header>
      {books.map(b => {
        const list = chapters(b);
        return <div key={b.id} className="tx-volume">
          <a href={router.pagePath(b.id,'index')}>
            <Folder className="tx-repo-icon" size={17}/>
            {b.meta.cover_asset_id && <img src={'assets/'+b.meta.cover_asset_id} alt=""/>}
            <div><h3>{b.meta.title}</h3>
              <p>{b.meta.subtitle}</p>
              <small>{ui(env.i18n,l=>l.tUi('chaptersCount').replace('{n}',String(list.length)))}</small>
            </div>
          </a>
          {list.map(c=><a className="tx-chapter-link" key={c.id} data-kind={c.source_kind}
            href={router.pagePath(b.id,c.id)}>
            {c.source_kind === 'notebook' && <NotebookPen size={15}/>}
            {c.source_kind === 'markdown' && <FileText className="tx-repo-icon" size={15}/>}
            {c.title}{c.source_kind === 'notebook' && ' · Notebook'}<ArrowUpRight size={14}/>
          </a>)}
        </div>;
      })}
    </section>}
    <nav className="tx-topics">
      {blog.categories.size > 0 && <a href="categories/index.html">{ui(env.i18n,'categories')}</a>}
      {blog.series.size > 0 && <a href="series/index.html">{ui(env.i18n,'series')}</a>}
      {siteIr.tags.length > 0 && <a href="tags/index.html">{ui(env.i18n,'tags')}</a>}
      {site.url && blog.dated.length > 0 && <><a href="rss.xml">RSS</a><a href="atom.xml">Atom</a></>}
    </nav>
  </>;
  return <main className="tx-journal">
    <div className="tx-lead">
      <div>
        <h1>{site.subtitle || site.title}</h1>
        {site.description && <p>{site.description}</p>}
        <nav>
          {start && <a href={start}><BookOpen size={17}/>{ui(env.i18n,examples ? 'syntax' : 'startReading')}</a>}
          <a href="graph.html"><Network size={17}/>{ui(env.i18n,'graph')}</a>
        </nav>
      </div>
      {env.bannerAssetRel && <img src={env.bannerAssetRel} alt=""/>}
    </div>
    {(env.config.theme.switcher || env.config.theme.preset === '3-hexo') && <PostBrowser env={env} current="index.html"/>}
    {github ? <div className="tx-gh-column">{column}</div> : column}
    {profile && <section className="tx-author">
      {env.avatarAssetRel && <img className="tx-profile-avatar" data-shape={profile.avatarShape} src={env.avatarAssetRel} alt={profile.name}/>}
      {account && <a className="tx-gh-only tx-gh-status" href={account.url} aria-label={account.name} title={account.name}>
        <GitHubIcon icon={MarkGithubIcon}/>
      </a>}
      <h2>{profile.name}</h2><p>{profile.bio}</p>
      {github && siteIr.about && <a className="tx-gh-only" href="about/index.html">{ui(env.i18n,'about')}</a>}
      {profile.links?.map(l => <a key={l.url} href={l.url} target="_blank" rel="noopener noreferrer">{l.label}</a>)}
      <ProfileDetails env={env}/>
    </section>}
  </main>;
}
