import { GitHubIcon } from './github-icon.js';
import {
  ClockIcon, FileDirectoryIcon, FileIcon, GraphIcon, LinkExternalIcon,
  MailIcon, MarkGithubIcon, PinIcon, StackIcon, TypographyIcon,
} from '@primer/octicons-react';
import { categoryColor } from '../themes/github/category-color.js';
import { ProfileFacts } from '../themes/github/profile-details.js';
import { GitHubBoxHead } from '../themes/github/reading-chrome.js';
import { groupTotals } from '../themes/github/taxonomy-views.js';
import { formatGitHubDate } from '../themes/github/works-list.js';
import { ui, uiAttr } from './ui-language.js';
import { publicUrl } from './publication.js';
import React from 'react';
import { createHash } from 'node:crypto';
import { CodeXml, Mail, QrCode, MapPin, ArrowUpRight, Pin } from 'lucide-react';
import { RenderTitle } from './blocks.js';
import type { BlogWorkIrV3 as Post, SiteIrV3 } from '../types.js';
import type { PageRenderEnv } from './pages.js';

export type BlogGroup = { kind: 'categories' | 'series'; path: string[]; route: string; posts: Post[] };
type Group = BlogGroup;
const compare = (a: string, b: string) => a < b ? -1 : a > b ? 1 : 0;
const key = (path: string[]) => JSON.stringify(path);
const url = (post: Post) => 'blog/' + post.slug + '/index.html';

export function blogIndex(site: SiteIrV3) {
  const categories = new Map<string, Group>();
  const series = new Map<string, Group>();
  const posts = site.works.filter((w): w is Post => w.kind === 'blog');
  posts.sort((a,b) => Number(b.options.pinned) - Number(a.options.pinned)
    || compare(b.meta.date ?? '', a.meta.date ?? '') || compare(a.id,b.id));
  function add(kind: Group['kind'], path: string[], post: Post) {
    const map = kind === 'series' ? series : categories;
    const id = key(path);
    let group = map.get(id);
    if (!group) {
      const hash = createHash('sha256').update(id).digest('hex').slice(0,24);
      group = { kind, path, route: kind + '/' + hash + '/index.html', posts: [] };
      map.set(id, group);
    }
    group.posts.push(post);
  }
  for (const post of posts) {
    const opt = post.options;
    opt.categories.forEach((_,i) => add('categories', opt.categories.slice(0,i+1), post));
    if (opt.series) add('series', [opt.series], post);
  }
  for (const group of series.values()) {
    group.posts.sort((a,b) => (a.options.series_order ?? Infinity) - (b.options.series_order ?? Infinity)
      || compare(a.meta.date ?? '~', b.meta.date ?? '~') || compare(a.id,b.id));
  }
  const timeline = posts.filter(p => !p.meta.draft).sort((a,b) =>
    compare(b.meta.date ?? '', a.meta.date ?? '') || compare(a.id,b.id));
  const dated = timeline.filter(p => p.meta.date);
  const totals = timeline.reduce((sum,p) => ({
    words: sum.words + p.word_count, minutes: sum.minutes + p.reading_minutes,
  }), {words: 0, minutes: 0});
  return { categories, series, posts, timeline, dated, totals };
}

type Props = {env: PageRenderEnv; current: string};
export function GroupList({env,current,kind,group}: Props & {kind: Group['kind']; group?: Group}) {
  const href = (path: string) => env.router.relativeHref(current,path);
  const github = env.config.theme.github;
  if (group) {
    const totals = groupTotals(group.posts);
    const groupMeta = [
      github?.posts.showWordCount ? `${totals.words.toLocaleString('en-US')} words` : null,
      github?.posts.showReadingTime ? `${totals.minutes} min total` : null,
    ].filter(Boolean).join(' · ') || undefined;
    return (
      <div className={github ? 'tx-gh-box' : undefined}>
        <GitHubBoxHead
          env={env}
          icon={kind === 'series' ? StackIcon : FileDirectoryIcon}
          label={kind === 'series' ? 'Reading order' : `Posts in ${group.path.join(' / ')}`}
          meta={groupMeta}
        />
        <ol className={`tx-directory${github ? ` tx-gh-dir-detail tx-gh-dir-${kind}` : ''}`}>
          {group.posts.map((post, idx) => {
            const primary = post.options.categories[0];
            return (
              <li key={post.id}>
                {github && kind === 'series' && (
                  <span className="tx-gh-only tx-gh-step">{String(idx + 1).padStart(2, '0')}</span>
                )}
                {github && kind === 'categories' && <GitHubIcon icon={FileIcon} />}
                <div className="tx-gh-dir-main">
                  <div className="tx-gh-dir-title">
                    <a href={href(url(post))} lang={post.meta.lang || undefined}>
                      <RenderTitle title={post.meta.title} inlines={post.meta.title_inlines} />
                    </a>
                    {github && post.options.pinned && (
                      <span className="tx-gh-only tx-gh-badge tx-gh-badge-pinned">
                        <GitHubIcon icon={PinIcon} size={12} />
                        Pinned
                      </span>
                    )}
                  </div>
                  {github && post.meta.summary && <p className="tx-gh-only tx-gh-dir-summary">{post.meta.summary}</p>}
                  {github && (
                    <div className="tx-gh-only tx-gh-dir-meta">
                      {post.options.categories.length > 0 && (
                        <span className="tx-gh-category">
                          <i aria-hidden="true" style={{ backgroundColor: categoryColor(primary, github.categoryColors) }} />
                          <span>{post.options.categories.join(' / ')}</span>
                        </span>
                      )}
                      {kind === 'categories' && post.options.series && (
                        <span className="tx-gh-meta-item">
                          <GitHubIcon icon={StackIcon} />
                          <span>{post.options.series}</span>
                        </span>
                      )}
                      {github.posts.showReadingTime && (
                        <span className="tx-gh-meta-item">
                          <GitHubIcon icon={ClockIcon} />
                          <span>{post.reading_minutes} min read</span>
                        </span>
                      )}
                      {github.posts.showWordCount && (
                        <span className="tx-gh-meta-item">
                          <GitHubIcon icon={TypographyIcon} />
                          <span>{post.word_count.toLocaleString('en-US')} words</span>
                        </span>
                      )}
                    </div>
                  )}
                </div>
                <time dateTime={post.meta.date ?? undefined}>{post.meta.date}</time>
              </li>
            );
          })}
        </ol>
      </div>
    );
  }
  const groups = [...env.blog[kind].values()].sort((a,b) => {
    for (let i=0;i<Math.min(a.path.length,b.path.length);i++) {
      const diff = compare(a.path[i],b.path[i]);
      if (diff) return diff;
    }
    return a.path.length - b.path.length;
  });
  const totalPosts = new Set(groups.flatMap((g) => g.posts.map((p) => p.id))).size;
  return (
    <div className={github ? 'tx-gh-box' : undefined}>
      <GitHubBoxHead
        env={env}
        icon={kind === 'series' ? StackIcon : FileDirectoryIcon}
        label={kind === 'series' ? 'Series' : 'Categories'}
        meta={`${groups.length} ${kind === 'series' ? 'series' : groups.length === 1 ? 'category' : 'categories'} · ${totalPosts} ${totalPosts === 1 ? 'post' : 'posts'}`}
      />
      <ul className={`tx-directory${github ? ` tx-gh-dir-index tx-gh-dir-${kind}` : ''}`}>
        {groups.map((g) => {
          const depth = Math.min(6, g.path.length - 1);
          const totals = groupTotals(g.posts);
          const latestPost = g.posts[0];
          const latestDate = formatGitHubDate(totals.latestDate);
          const searchText = [...g.path, ...g.posts.map((p) => p.meta.title)].join(' ').toLowerCase();
          if (kind === 'series') {
            const primary = g.posts[0]?.options.categories[0];
            return (
              <li key={g.route} data-gh-search={github ? searchText : undefined}>
                <div className="tx-gh-dir-main">
                  <div className="tx-gh-dir-title">
                    {github && <GitHubIcon icon={StackIcon} />}
                    <a href={href(g.route)}>{g.path.at(-1)}</a>
                    {github && (
                      <span className="tx-gh-only tx-gh-badge">
                        {g.posts.length} {g.posts.length === 1 ? 'post' : 'posts'}
                      </span>
                    )}
                  </div>
                  {github && (
                    <div className="tx-gh-only tx-gh-series-preview">
                      {g.posts.slice(0, 3).map((post, idx) => (
                        <span key={post.id}>
                          <b>{idx + 1}.</b> {post.meta.title}
                        </span>
                      ))}
                      {g.posts.length > 3 && <span className="tx-gh-series-more">+{g.posts.length - 3} more</span>}
                    </div>
                  )}
                  {github && (
                    <div className="tx-gh-only tx-gh-dir-meta">
                      {primary && (
                        <span className="tx-gh-category">
                          <i aria-hidden="true" style={{ backgroundColor: categoryColor(primary, github.categoryColors) }} />
                          <span>{primary}</span>
                        </span>
                      )}
                      {github.posts.showReadingTime && (
                        <span className="tx-gh-meta-item">
                          <GitHubIcon icon={ClockIcon} />
                          <span>{totals.minutes} min total</span>
                        </span>
                      )}
                      {github.posts.showWordCount && (
                        <span className="tx-gh-meta-item">
                          <GitHubIcon icon={TypographyIcon} />
                          <span>{totals.words.toLocaleString('en-US')} words</span>
                        </span>
                      )}
                      {latestDate && <time dateTime={totals.latestDate || undefined}>Updated {latestDate}</time>}
                    </div>
                  )}
                </div>
                <span className="tx-gh-dir-count">{g.posts.length}</span>
              </li>
            );
          }
          return (
            <li
              key={g.route}
              style={{ paddingInlineStart: depth * 1.4 + 'rem' }}
              data-gh-depth={github ? String(depth) : undefined}
              data-gh-search={github ? searchText : undefined}
            >
              <div className="tx-gh-dir-name">
                {github && (
                  <span
                    className="tx-gh-only tx-gh-cat-dot"
                    style={{ backgroundColor: categoryColor(g.path[0], github.categoryColors) }}
                    aria-hidden="true"
                  />
                )}
                {github && <GitHubIcon icon={FileDirectoryIcon} />}
                <a href={href(g.route)}>
                  {g.path.length > 1 && <span data-gh-hidden={github ? '' : undefined}>↳ </span>}
                  {g.path.at(-1)}
                </a>
              </div>
              {github && latestPost && <span className="tx-gh-only tx-gh-dir-preview">{latestPost.meta.title}</span>}
              {github && latestDate && (
                <time className="tx-gh-only tx-gh-dir-date" dateTime={totals.latestDate || undefined}>
                  {latestDate}
                </time>
              )}
              <span className="tx-gh-dir-count">{g.posts.length}</span>
            </li>
          );
        })}
      </ul>
    </div>
  );
}

export function PostInfo({env,current,post}: Props & {post: Post}) {
  const {categories,series,pinned} = post.options;
  const href = (group: Group) => env.router.relativeHref(current,group.route);
  return <div className="tx-post-info">
    {pinned && <strong><Pin size={13}/> {ui(env.i18n,'pinned')}</strong>}
    {categories.map((name,i) => <React.Fragment key={i}>{i>0 && ' / '}
      <a href={href(env.blog.categories.get(key(categories.slice(0,i+1)))!)}>{name}</a>
    </React.Fragment>)}
    {series && <a className="tx-series-chip" href={href(env.blog.series.get(key([series]))!)}>{series}</a>}
  </div>;
}

export function SeriesNav({env,current,post}: Props & {post: Post}) {
  if (!post.options.series) return null;
  const group = env.blog.series.get(key([post.options.series]))!;
  const i = group.posts.indexOf(post);
  const href = (route: string) => env.router.relativeHref(current,route);
  return <nav className="tx-series-nav" {...uiAttr(env.i18n,'aria-label','series')}>
    <a href={href(group.route)}>{post.options.series} · {i+1} / {group.posts.length}</a>
    <div>{[-1,1].map(d => {
      const other = group.posts[i+d];
      return other && <a key={d} rel={d<0?'prev':'next'} href={href(url(other))}>
        <small>{ui(env.i18n,d<0?'prevPost':'nextPost')}</small>
        <RenderTitle title={other.meta.title} inlines={other.meta.title_inlines} />
      </a>;
    })}</div>
  </nav>;
}

export function ProfileDetails({env, current = 'index.html'}: {env: PageRenderEnv; current?: string}) {
  const p = env.config.site.profile!;
  const github = env.config.theme.github;
  const hideStats = github && !github.profile.showStats || undefined;
  const statsEnabled = p.stats && (!hideStats || env.config.theme.switcher);
  const {categories,posts} = env.blog;
  const siteTotal = {...env.blog.totals};
  function add(item: {word_count: number; reading_minutes: number}) {
    siteTotal.words += item.word_count;
    siteTotal.minutes += item.reading_minutes;
  }
  if (env.siteIr.about) add(env.siteIr.about);
  for (const work of env.siteIr.works) {
    if (work.kind !== 'book' || work.meta.draft) continue;
    work.chapters.forEach(add);
    work.parts.forEach(part => part.chapters.forEach(add));
    work.appendices.forEach(add);
  }
  const stats = [
    ['postsCount',posts.length,'blog'], ['books',env.siteIr.works.length-posts.length,'books'],
    ['categories',categories.size,'categories'], ['tags',new Set(posts.flatMap(b=>b.meta.tags)).size,'tags'],
  ] as const;
  return <>
    {github && <ProfileFacts profile={github.profile} location={p.location}/>}
    {p.location && (!github || env.config.theme.switcher) && <p className="tx-location" data-gh-hidden={github ? true : undefined}><MapPin size={14}/> {p.location}</p>}
    <div className="tx-social">{github && !!p.social?.length && <strong className="tx-gh-only tx-gh-links">Links</strong>}{p.social?.map((item,i) => {
      const Icon = item.icon === 'mail' ? Mail : item.icon === 'github' ? CodeXml :
        item.icon === 'qrcode' || item.icon === 'wechat' ? QrCode : ArrowUpRight;
      const GhIcon = item.icon === 'mail' ? MailIcon : item.icon === 'github' ? MarkGithubIcon :
        item.icon === 'qrcode' || item.icon === 'wechat' ? null : LinkExternalIcon;
      const glyph = <>{github && GhIcon && <GitHubIcon icon={GhIcon}/>}<Icon size={16}/></>;
      const qrRel = item.qrcode ? env.qrAssets.get(item.qrcode) : undefined;
      return item.qrcode ? <React.Fragment key={i}>
        <button type="button" title={item.name} data-qr={'qr-'+i} aria-haspopup="dialog">{glyph}{item.name}</button>
        <dialog id={'qr-'+i} aria-label={item.name}>
          <strong>{item.name}</strong>
          <img src={qrRel ? env.router.assetHref(current, qrRel) : undefined} alt={item.name} width="240" height="240"/>
          <form method="dialog"><button>{ui(env.i18n,'closeQr')}</button></form>
        </dialog>
      </React.Fragment> : <a key={i} title={item.name} href={item.url} target="_blank" rel="noopener noreferrer">{glyph}{item.name}</a>;
    })}</div>
    {statsEnabled && <div data-gh-hidden={hideStats} className="tx-stats">{github && <GitHubIcon icon={GraphIcon}/>}{stats.map(([label,count,path]) =>
      <a key={label} href={count ? env.router.relativeHref(current, path+'/index.html') : undefined}><b>{count}</b>{ui(env.i18n,label)}</a>)}</div>}
    {statsEnabled && <div data-gh-hidden={hideStats} className="tx-site-total">
      {github && <>
        <strong className="tx-gh-only tx-gh-links">{ui(env.i18n,'siteTotal')}</strong>
        <span className="tx-gh-only tx-gh-total-item"><GitHubIcon icon={TypographyIcon}/><span>{ui(env.i18n,l=>`${siteTotal.words.toLocaleString('en-US')} ${l.tUi('wordsUnit')}`)}</span></span>
        <span className="tx-gh-only tx-gh-total-item"><GitHubIcon icon={ClockIcon}/><span>{ui(env.i18n,l=>l.tUi('minRead').replace('{n}',String(siteTotal.minutes)))}</span></span>
      </>}
      {(!github || env.config.theme.switcher) && <span data-gh-hidden={github ? true : undefined}>{ui(env.i18n,'siteTotal')} · {ui(env.i18n,l=>l.formatReadingMeta(siteTotal.words,siteTotal.minutes))}</span>}
    </div>}
  </>;
}

export function ReadingSidebar({env,current}: Props) {
  const {profile,url} = env.config.site;
  const {totals,dated} = env.blog;

  return <aside className="tx-reading-side">
    {profile && <>
      {env.avatarAssetRel && <img className="tx-profile-avatar" data-shape={profile.avatarShape}
        src={env.router.assetHref(current,env.avatarAssetRel)} alt=""/>}
      <strong>{profile.name}</strong>
      {profile.bio && <p>{profile.bio}</p>}
      {profile.links?.map(link => <a key={link.url} href={link.url}>{link.label}</a>)}
    </>}
    <div><small>{ui(env.i18n,'blogTotal')}</small><br/>{ui(env.i18n,l=>l.formatReadingMeta(totals.words,totals.minutes))}</div>
    {url && dated.length > 0 && <nav {...uiAttr(env.i18n,'aria-label','subscribe')}>
      {ui(env.i18n,'subscribe')} <a href={env.router.relativeHref(current,'rss.xml')}>RSS</a>
      {' · '}<a href={env.router.relativeHref(current,'atom.xml')}>Atom</a>
    </nav>}
  </aside>;
}

export function PostFooter({env,current,post}: Props & {post: Post}) {
  if (post.meta.draft) return null;
  const {timeline} = env.blog;
  const i = timeline.findIndex(p => p.id === post.id);
  const tags = new Set(post.meta.tags);
  const related = timeline.filter(p => p.id !== post.id).map(p => {
    let depth = 0;
    while (depth < p.options.categories.length &&
      p.options.categories[depth] === post.options.categories[depth]) depth++;
    return {p, score: depth + [...new Set(p.meta.tags)].filter(tag => tags.has(tag)).length};
  }).filter(r => r.score > 0).sort((a,b) => b.score - a.score).slice(0,3);
  const {license} = env.config.site;
  const href = (p: Post) => env.router.relativeHref(current,url(p));
  const share = publicUrl(env,current);
  return <footer className="tx-post-end">
    {(license || share) && <div className="tx-publication">
      {license && <a rel="license" href={'https://creativecommons.org/licenses/'+license.slice(3,-4).toLowerCase()+'/4.0/'}>{license}</a>}
      {share && <a href={share} data-copy-link="" {...uiAttr(env.i18n,'data-copied','copied')}>{ui(env.i18n,'copyLink')}</a>}
    </div>}
    {timeline.length > 1 && <nav className="tx-post-neighbors" {...uiAttr(env.i18n,'aria-label','blog')}>
      {[-1,1].map(d => {
        const p = timeline[i+d];
        return p && <a key={d} href={href(p)}><small>{ui(env.i18n,d < 0 ? 'newer' : 'older')}</small><RenderTitle title={p.meta.title} inlines={p.meta.title_inlines} /></a>;
      })}
    </nav>}
    {related.length > 0 && <section className="tx-related">
      <h2>{ui(env.i18n,'relatedPosts')}</h2>
      <ul>{related.map(({p}) => <li key={p.id}><a href={href(p)}><RenderTitle title={p.meta.title} inlines={p.meta.title_inlines} /></a></li>)}</ul>
    </section>}
  </footer>;
}
