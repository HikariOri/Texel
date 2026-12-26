import React from 'react';
import {
  ArrowUpIcon, BookIcon, CalendarIcon, ClockIcon, FileCodeIcon, FileIcon,
  HistoryIcon, LawIcon, ListUnorderedIcon, PersonIcon, PinIcon, RepoIcon, RssIcon,
  ShareAndroidIcon, SidebarExpandIcon, StackIcon, TypographyIcon,
} from '@primer/octicons-react';
import type { Icon } from '@primer/octicons-react';
import { GitHubIcon } from '../../ssg/github-icon.js';
import type { PageRenderEnv } from '../../ssg/pages.js';
import type { BlogWorkIrV3, BookWorkIrV3 } from '../../types.js';
import { categoryColor } from './category-color.js';
import { githubAccount } from './profile-details.js';
import { formatGitHubDate, tagSlugMap } from './works-list.js';

export function GitHubBoxHead({
  env,
  icon = BookIcon,
  label,
  meta,
  hasOutline,
}: {
  env: PageRenderEnv;
  icon?: Icon;
  label: string;
  meta?: string;
  hasOutline?: boolean;
}) {
  if (!env.config.theme.github) return null;
  return (
    <div className="tx-gh-only tx-gh-box-head">
      <span className="tx-gh-box-title">
        <GitHubIcon icon={icon} />
        <span>{label}</span>
      </span>
      {(meta || hasOutline) && (
        <div className="tx-gh-box-tools">
          {meta && <span className="tx-gh-box-meta">{meta}</span>}
          {hasOutline && (
            <button
              type="button"
              className="tx-gh-outline-toggle"
              aria-label="Outline"
              title="Outline"
              aria-expanded="false"
              aria-controls="tx-book-outline"
            >
              <GitHubIcon icon={ListUnorderedIcon} />
            </button>
          )}
        </div>
      )}
    </div>
  );
}

export function GitHubPostHeader({
  env,
  current,
  post,
  graphHref,
}: {
  env: PageRenderEnv;
  current: string;
  post: BlogWorkIrV3;
  graphHref?: string;
}) {
  if (!env.config.theme.github) return null;
  const account = githubAccount(env);
  return (
    <div className="tx-gh-only tx-gh-doc-header">
      <div className="tx-gh-doc-crumb">
        <GitHubIcon icon={FileIcon} />
        <a href={env.router.relativeHref(current, 'index.html')}>{account}</a>
        <span className="tx-gh-doc-sep" aria-hidden="true">/</span>
        <strong lang={post.meta.lang || undefined}>{post.slug}</strong>
        <span className="tx-gh-badge">Post</span>
        {post.options.pinned && (
          <span className="tx-gh-badge tx-gh-badge-pinned">
            <GitHubIcon icon={PinIcon} size={12} />
            Pinned
          </span>
        )}
      </div>
      {graphHref && (
        <div className="tx-gh-doc-actions">
          <a className="tx-gh-btn" href={graphHref}>
            <GitHubIcon icon={ShareAndroidIcon} />
            <span>Graph</span>
          </a>
        </div>
      )}
    </div>
  );
}

export function GitHubPostAside({
  env,
  current,
  post,
}: {
  env: PageRenderEnv;
  current: string;
  post: BlogWorkIrV3;
}) {
  const github = env.config.theme.github;
  if (!github) return null;
  const tagSlugs = tagSlugMap(env);
  const primary = post.options.categories[0];
  const categoryKey = post.options.categories.length
    ? JSON.stringify(post.options.categories)
    : undefined;
  const categoryGroup = categoryKey ? env.blog.categories.get(categoryKey) : undefined;
  const seriesGroup = post.options.series
    ? env.blog.series.get(JSON.stringify([post.options.series]))
    : undefined;
  const seriesIdx = seriesGroup ? seriesGroup.posts.indexOf(post) : -1;
  const published = formatGitHubDate(post.meta.date);
  const updated = formatGitHubDate(post.meta.updated);
  const license = env.config.site.license;
  const hasFeeds = Boolean(env.config.site.url && env.blog.dated.length > 0);

  return (
    <aside className="tx-gh-only tx-gh-doc-aside" aria-label="About this post">
      <section className="tx-gh-aside-section">
        <h2>About</h2>
        {post.meta.summary && <p className="tx-gh-aside-desc">{post.meta.summary}</p>}
        {post.meta.tags.length > 0 && (
          <ul className="tx-gh-topics">
            {post.meta.tags.map((tag) => {
              const slug = tagSlugs.get(tag);
              return (
                <li key={tag}>
                  {slug ? (
                    <a className="tx-gh-topic-pill" href={env.router.relativeHref(current, 'tags/index.html', slug)}>
                      {tag}
                    </a>
                  ) : (
                    <span className="tx-gh-topic-pill">{tag}</span>
                  )}
                </li>
              );
            })}
          </ul>
        )}
        <ul className="tx-gh-aside-facts">
          <li>
            <span className="tx-gh-category">
              <i aria-hidden="true" style={{ backgroundColor: categoryColor(primary, github.categoryColors) }} />
              {categoryGroup ? (
                <a href={env.router.relativeHref(current, categoryGroup.route)}>
                  {post.options.categories.join(' / ')}
                </a>
              ) : (
                <span>{primary || 'Uncategorized'}</span>
              )}
            </span>
          </li>
          {seriesGroup && (
            <li>
              <GitHubIcon icon={StackIcon} />
              <a href={env.router.relativeHref(current, seriesGroup.route)}>
                {post.options.series}
                {seriesIdx >= 0 ? ` (${seriesIdx + 1}/${seriesGroup.posts.length})` : ''}
              </a>
            </li>
          )}
          {post.meta.author && (
            <li>
              <GitHubIcon icon={PersonIcon} />
              <span>{post.meta.author}</span>
            </li>
          )}
          {published && (
            <li>
              <GitHubIcon icon={CalendarIcon} />
              <time dateTime={post.meta.date ?? undefined}>Published {published}</time>
            </li>
          )}
          {updated && (
            <li>
              <GitHubIcon icon={HistoryIcon} />
              <time dateTime={post.meta.updated ?? undefined}>Updated {updated}</time>
            </li>
          )}
          {github.posts.showWordCount && (
            <li>
              <GitHubIcon icon={TypographyIcon} />
              <span>{post.word_count.toLocaleString('en-US')} words</span>
            </li>
          )}
          {github.posts.showReadingTime && (
            <li>
              <GitHubIcon icon={ClockIcon} />
              <span>{post.reading_minutes} min read</span>
            </li>
          )}
          {license && (
            <li>
              <GitHubIcon icon={LawIcon} />
              <a
                rel="license"
                href={`https://creativecommons.org/licenses/${license.slice(3, -4).toLowerCase()}/4.0/`}
              >
                {license}
              </a>
            </li>
          )}
        </ul>
      </section>
      {hasFeeds && (
        <section className="tx-gh-aside-section">
          <h2>Subscribe</h2>
          <ul className="tx-gh-aside-facts">
            <li>
              <GitHubIcon icon={RssIcon} />
              <span>
                <a href={env.router.relativeHref(current, 'rss.xml')}>RSS</a>
                {' · '}
                <a href={env.router.relativeHref(current, 'atom.xml')}>Atom</a>
              </span>
            </li>
          </ul>
        </section>
      )}
      {post.options.show_toc && post.toc.length > 0 && (
        <section className="tx-gh-aside-section tx-gh-aside-outline" />
      )}
    </aside>
  );
}

export function GitHubBookHeader({
  env,
  current,
  book,
  partLabel,
  partHref,
  pageLabel,
  badge,
  isNotebook,
  graphHref,
}: {
  env: PageRenderEnv;
  current: string;
  book: BookWorkIrV3;
  partLabel?: string;
  partHref?: string;
  pageLabel?: string;
  badge?: string;
  isNotebook?: boolean;
  graphHref?: string;
}) {
  if (!env.config.theme.github) return null;
  const account = githubAccount(env);
  const bookHref = env.router.relativeHref(current, `books/${book.slug}/index.html`);
  return (
    <div className="tx-gh-only tx-gh-doc-header">
      <div className="tx-gh-doc-crumb">
        <button
          type="button"
          className="tx-gh-files-expand"
          aria-label="Expand files"
          title="Expand files"
        >
          <GitHubIcon icon={SidebarExpandIcon} />
        </button>
        <GitHubIcon icon={isNotebook ? FileCodeIcon : RepoIcon} />
        <a href={env.router.relativeHref(current, 'index.html')}>{account}</a>
        <span className="tx-gh-doc-sep" aria-hidden="true">/</span>
        {pageLabel ? (
          <>
            <a href={bookHref}>{book.slug}</a>
            {partLabel && partHref && (
              <>
                <span className="tx-gh-doc-sep" aria-hidden="true">/</span>
                <a href={partHref}>{partLabel}</a>
              </>
            )}
            <span className="tx-gh-doc-sep" aria-hidden="true">/</span>
            <strong>{pageLabel}</strong>
          </>
        ) : (
          <strong>{book.slug}</strong>
        )}
        <span className="tx-gh-badge">{badge ?? 'Book'}</span>
      </div>
      <div className="tx-gh-doc-actions">
        <button
          type="button"
          className="tx-gh-btn tx-gh-back-top"
          aria-label="Back to top"
          title="Back to top"
        >
          <GitHubIcon icon={ArrowUpIcon} />
          <span>Top</span>
        </button>
        {graphHref && (
          <a className="tx-gh-btn" href={graphHref}>
            <GitHubIcon icon={ShareAndroidIcon} />
            <span>Graph</span>
          </a>
        )}
      </div>
    </div>
  );
}
