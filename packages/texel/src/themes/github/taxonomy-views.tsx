import React from 'react';
import {
  ArrowLeftIcon, ClockIcon, FileDirectoryIcon, GitCommitIcon,
  PinIcon, SearchIcon, StackIcon, XCircleFillIcon,
} from '@primer/octicons-react';
import { GitHubIcon } from '../../ssg/github-icon.js';
import type { BlogGroup } from '../../ssg/blog.js';
import type { PageRenderEnv } from '../../ssg/pages.js';
import type { BlogWorkIrV3 } from '../../types.js';
import { categoryColor } from './category-color.js';
import { githubAccount } from './profile-details.js';
import { formatGitHubDate } from './works-list.js';

export function groupTotals(posts: BlogWorkIrV3[]) {
  let words = 0;
  let minutes = 0;
  let latestDate = '';
  for (const post of posts) {
    words += post.word_count;
    minutes += post.reading_minutes;
    const d = post.meta.updated || post.meta.date || '';
    if (d > latestDate) latestDate = d;
  }
  return { words, minutes, latestDate };
}

export function GitHubTaxonomyToolbar({
  kind,
  filters,
  total,
}: {
  kind: 'archives' | 'categories' | 'series' | 'tags';
  filters: { name: 'year' | 'category'; label: string; options: string[] }[];
  total: number;
}) {
  const placeholder =
    kind === 'archives'
      ? 'Find in archives…'
      : kind === 'categories'
        ? 'Find a category…'
        : kind === 'series'
          ? 'Find a series…'
          : 'Find a tag…';
  const emptyNoun =
    kind === 'archives'
      ? 'archived posts'
      : kind === 'categories'
        ? 'categories'
        : kind === 'series'
          ? 'series'
          : 'tags';
  return (
    <div className="tx-gh-only tx-gh-list-head" data-gh-list-kind={kind} data-gh-list-total={total}>
      <div className="tx-gh-list-toolbar">
        <div className="tx-gh-list-search-wrap">
          <GitHubIcon icon={SearchIcon} />
          <input
            type="search"
            className="tx-gh-list-search"
            placeholder={placeholder}
            aria-label={placeholder}
            autoComplete="off"
          />
        </div>
        {filters.some((f) => f.options.length > 0) && (
          <div className="tx-gh-list-controls">
            {filters.map((f) =>
              f.options.length > 0 ? (
                <select
                  key={f.name}
                  className="tx-gh-list-select"
                  data-gh-filter={f.name}
                  aria-label={`Filter by ${f.label.toLowerCase()}`}
                  defaultValue=""
                >
                  <option value="">{f.label}: All</option>
                  {f.options.map((opt) => (
                    <option key={opt} value={opt}>
                      {opt}
                    </option>
                  ))}
                </select>
              ) : null,
            )}
          </div>
        )}
      </div>
      <div className="tx-gh-list-status" hidden>
        <p role="status" aria-live="polite" className="tx-gh-list-summary" />
        <button type="button" className="tx-gh-list-clear">
          <GitHubIcon icon={XCircleFillIcon} />
          <span>Clear filter</span>
        </button>
      </div>
      <div className="tx-gh-list-empty" hidden>
        <p>No matching {emptyNoun} found.</p>
      </div>
    </div>
  );
}

export function GitHubArchiveYearHead({
  env,
  year,
  posts,
  children,
}: {
  env: PageRenderEnv;
  year: string;
  posts: BlogWorkIrV3[];
  children: React.ReactNode;
}) {
  if (!env.config.theme.github) return <>{children}</>;
  const { minutes } = groupTotals(posts);
  return (
    <div className="tx-gh-archive-head">
      <GitHubIcon icon={GitCommitIcon} />
      {children}
      <span className="tx-gh-only tx-gh-count">{posts.length}</span>
      <span className="tx-gh-only tx-gh-archive-stats">
        {posts.length === 1 ? '1 post' : `${posts.length} posts`} · {minutes} min total
      </span>
      {year ? null : <span className="tx-gh-only tx-gh-badge">Undated</span>}
    </div>
  );
}

export function GitHubArchiveItemMeta({ env, post }: { env: PageRenderEnv; post: BlogWorkIrV3 }) {
  const github = env.config.theme.github;
  if (!github) return null;
  const primary = post.options.categories[0];
  return (
    <div className="tx-gh-only tx-gh-dir-meta">
      <span className="tx-gh-category">
        <i aria-hidden="true" style={{ backgroundColor: categoryColor(primary, github.categoryColors) }} />
        <span>{post.options.categories.length ? post.options.categories.join(' / ') : 'Uncategorized'}</span>
      </span>
      {post.options.series && (
        <span className="tx-gh-meta-item">
          <GitHubIcon icon={StackIcon} />
          <span>{post.options.series}</span>
        </span>
      )}
      <span className="tx-gh-meta-item">
        <GitHubIcon icon={ClockIcon} />
        <span>{post.reading_minutes} min read</span>
      </span>
      {post.options.pinned && (
        <span className="tx-gh-badge tx-gh-badge-pinned">
          <GitHubIcon icon={PinIcon} size={12} />
          Pinned
        </span>
      )}
    </div>
  );
}

export function GitHubGroupHeader({
  env,
  current,
  kind,
  group,
}: {
  env: PageRenderEnv;
  current: string;
  kind: 'categories' | 'series';
  group: BlogGroup;
}) {
  const github = env.config.theme.github;
  if (!github) return null;
  const account = githubAccount(env);
  const indexHref = env.router.relativeHref(current, `${kind}/index.html`);
  const rootLabel = kind === 'categories' ? 'Categories' : 'Series';
  const totals = groupTotals(group.posts);
  const dotColor = kind === 'categories' ? categoryColor(group.path[0], github.categoryColors) : undefined;
  const latestFormatted = formatGitHubDate(totals.latestDate);

  return (
    <div className="tx-gh-only tx-gh-doc-header tx-gh-group-header">
      <div className="tx-gh-doc-crumb">
        {dotColor && <span className="tx-gh-cat-dot" style={{ backgroundColor: dotColor }} aria-hidden="true" />}
        <GitHubIcon icon={kind === 'categories' ? FileDirectoryIcon : StackIcon} />
        <a href={env.router.relativeHref(current, 'index.html')}>{account}</a>
        <span className="tx-gh-doc-sep" aria-hidden="true">/</span>
        <a href={indexHref}>{rootLabel}</a>
        {group.path.map((segment, idx) => {
          const isLast = idx === group.path.length - 1;
          const parentGroup = !isLast
            ? env.blog.categories.get(JSON.stringify(group.path.slice(0, idx + 1)))
            : undefined;
          return (
            <React.Fragment key={idx}>
              <span className="tx-gh-doc-sep" aria-hidden="true">/</span>
              {isLast || !parentGroup ? (
                <strong>{segment}</strong>
              ) : (
                <a href={env.router.relativeHref(current, parentGroup.route)}>{segment}</a>
              )}
            </React.Fragment>
          );
        })}
        <span className="tx-gh-badge">
          {group.posts.length} {group.posts.length === 1 ? 'post' : 'posts'}
          {latestFormatted ? ` · Updated ${latestFormatted}` : ''}
        </span>
      </div>
      <div className="tx-gh-doc-actions">
        <a className="tx-gh-btn" href={indexHref}>
          <GitHubIcon icon={ArrowLeftIcon} />
          <span>{rootLabel}</span>
        </a>
      </div>
    </div>
  );
}

export function GitHubSubcategories({
  env,
  current,
  group,
}: {
  env: PageRenderEnv;
  current: string;
  group: BlogGroup;
}) {
  const github = env.config.theme.github;
  if (!github) return null;
  const children = [...env.blog.categories.values()]
    .filter(
      (candidate) =>
        candidate.path.length === group.path.length + 1 &&
        group.path.every((seg, idx) => candidate.path[idx] === seg),
    )
    .sort((a, b) => (a.path.at(-1) ?? '').localeCompare(b.path.at(-1) ?? ''));
  if (children.length === 0) return null;

  return (
    <nav className="tx-gh-only tx-gh-subgroups" aria-label="Subcategories">
      <span className="tx-gh-subgroups-label">Subcategories</span>
      <div className="tx-gh-subgroups-list">
        {children.map((child) => (
          <a key={child.route} className="tx-gh-subgroup-pill" href={env.router.relativeHref(current, child.route)}>
            <GitHubIcon icon={FileDirectoryIcon} />
            <span>{child.path.at(-1)}</span>
            <span className="tx-gh-count">{child.posts.length}</span>
          </a>
        ))}
      </div>
    </nav>
  );
}
