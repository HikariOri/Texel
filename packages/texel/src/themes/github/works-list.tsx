import React from 'react';
import {
  BookIcon, CalendarIcon, CheckIcon, ClockIcon, FileCodeIcon, FileDirectoryIcon,
  PersonIcon, PinIcon, SearchIcon, TriangleDownIcon, TypographyIcon, XCircleFillIcon, XIcon,
} from '@primer/octicons-react';
import { GitHubIcon } from '../../ssg/github-icon.js';
import { ProfileDetails } from '../../ssg/blog.js';
import { ui } from '../../ssg/ui-language.js';
import type { PageRenderEnv } from '../../ssg/pages.js';
import type { BlogWorkIrV3, BookWorkIrV3 } from '../../types.js';
import { months } from './calendar-grid.js';
import { categoryColor } from './category-color.js';
import { githubAccount, ProfileStatus } from './profile-details.js';

export function formatGitHubDate(value?: string | null): string | undefined {
  if (!value) return undefined;
  const match = value.match(/^(\d{4})-(\d{2})-(\d{2})/);
  if (!match) return value;
  const monthIdx = Number(match[2]) - 1;
  const month = months[monthIdx];
  if (!month) return value;
  return `${month.slice(0, 3)} ${Number(match[3])}, ${match[1]}`;
}

export function bookChapterStats(book: BookWorkIrV3) {
  const chapters = [...book.chapters, ...book.parts.flatMap((p) => p.chapters)];
  const allPages = [...chapters, ...book.appendices];
  const notebooks = chapters.filter((c) => c.source_kind === 'notebook').length;
  const wordCount = typeof book.word_count === 'number'
    ? book.word_count
    : allPages.reduce((sum, p) => sum + p.word_count, 0);
  const readingMinutes = typeof book.reading_minutes === 'number'
    ? book.reading_minutes
    : allPages.reduce((sum, p) => sum + p.reading_minutes, 0);
  return {
    chapters: chapters.length,
    appendices: book.appendices.length,
    parts: book.has_parts ? book.parts.length : 0,
    notebooks,
    totalPages: allPages.length,
    wordCount,
    readingMinutes,
  };
}

export function tagSlugMap(env: PageRenderEnv): Map<string, string> {
  return new Map(env.siteIr.tags.map((entry) => [entry.tag, entry.slug]));
}

export function GitHubSelectMenu({
  label,
  title,
  items,
  defaultValue = '',
  filterName,
  isSort = false,
}: {
  label: string;
  title: string;
  items: { value: string; label: string }[];
  defaultValue?: string;
  filterName?: string;
  isSort?: boolean;
}) {
  return (
    <details
      className="tx-gh-select-menu"
      data-gh-filter={filterName}
      data-gh-sort={isSort ? '' : undefined}
      data-gh-value={defaultValue}
      data-gh-default={defaultValue}
    >
      <summary className="tx-gh-select-trigger" aria-haspopup="menu">
        <span>{label}</span>
        <GitHubIcon icon={TriangleDownIcon} />
      </summary>
      <div className="tx-gh-select-panel" role="menu" aria-label={title}>
        <div className="tx-gh-select-modal">
          <header className="tx-gh-select-header">
            <span className="tx-gh-select-title">{title}</span>
            <button type="button" className="tx-gh-select-close" aria-label="Close menu">
              <GitHubIcon icon={XIcon} />
            </button>
          </header>
          <div className="tx-gh-select-list">
            {items.map((item) => (
              <button
                key={item.value}
                type="button"
                role="menuitemradio"
                className="tx-gh-select-item"
                data-gh-option={item.value}
                aria-checked={item.value === defaultValue ? 'true' : 'false'}
              >
                <GitHubIcon icon={CheckIcon} />
                <span>{item.label}</span>
              </button>
            ))}
          </div>
        </div>
      </div>
    </details>
  );
}

export function GitHubProfileAside({ env, current }: { env: PageRenderEnv; current: string }) {
  const { config: { site, theme: { github } }, siteIr, router } = env;
  const profile = site.profile;
  if (!github || !profile) return null;
  const username = githubAccount(env);
  const account = profile.social?.find((item) => item.icon === 'github' && item.url);
  return (
    <aside className="tx-gh-only tx-gh-profile-aside" aria-label="Profile">
      <section className="tx-author">
        {env.avatarAssetRel && (
          <img
            className="tx-profile-avatar"
            data-shape={profile.avatarShape}
            src={router.assetHref(current, env.avatarAssetRel)}
            alt={profile.name}
          />
        )}
        {github.profile.showStatus && env.avatarAssetRel && (
          <ProfileStatus profile={github.profile} href={account?.url} />
        )}
        <h2>{profile.name}</h2>
        {(username !== profile.name.trim() || github.profile.pronouns) && (
          <span className="tx-gh-only tx-gh-account">
            {[username !== profile.name.trim() && username, github.profile.pronouns].filter(Boolean).join(' · ')}
          </span>
        )}
        <p className="tx-bio">{profile.bio}</p>
        {siteIr.about && (
          <a className="tx-gh-only" href={router.relativeHref(current, 'about/index.html')}>
            {ui(env.i18n, 'about')}
          </a>
        )}
        {profile.links?.map((l) => (
          <a key={l.url} href={l.url} target="_blank" rel="noopener noreferrer">
            {l.label}
          </a>
        ))}
        <ProfileDetails env={env} current={current} />
      </section>
    </aside>
  );
}

export function GitHubListToolbar({
  kind,
  filters,
  total,
}: {
  kind: 'books' | 'posts';
  filters: { name: 'category' | 'tag'; label: string; options: string[] }[];
  total: number;
}) {
  const singular = kind === 'books' ? 'book' : 'post';
  const placeholder = kind === 'books' ? 'Find a book…' : 'Find a post…';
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
        <div className="tx-gh-list-controls">
          {filters.map((f) =>
            f.options.length > 0 ? (
              <GitHubSelectMenu
                key={f.name}
                label={f.label}
                title={`Select ${f.label.toLowerCase()}`}
                filterName={f.name}
                items={[
                  { value: '', label: 'All' },
                  ...f.options.map((opt) => ({ value: opt, label: opt })),
                ]}
              />
            ) : null,
          )}
          <GitHubSelectMenu
            label="Sort"
            title="Select order"
            isSort
            defaultValue="default"
            items={[
              { value: 'default', label: 'Default' },
              { value: 'updated', label: 'Last updated' },
              { value: 'name', label: 'Name' },
              { value: 'metric', label: kind === 'books' ? 'Chapters' : 'Reading time' },
            ]}
          />
        </div>
      </div>
      <div className="tx-gh-list-status" hidden>
        <p role="status" aria-live="polite" className="tx-gh-list-summary" />
        <button type="button" className="tx-gh-list-clear">
          <GitHubIcon icon={XCircleFillIcon} />
          <span>Clear filter</span>
        </button>
      </div>
      <div className="tx-gh-list-empty" hidden>
        <p>No matching {singular}s found.</p>
      </div>
    </div>
  );
}

export function GitHubBookRowMeta({ env, book }: { env: PageRenderEnv; book: BookWorkIrV3 }) {
  const github = env.config.theme.github;
  if (!github) return null;
  const stats = bookChapterStats(book);
  const topic = book.meta.tags[0];
  const dotColor = topic
    ? categoryColor(topic, github.categoryColors)
    : stats.notebooks > 0
      ? '#da5b0b'
      : '#3178c6';
  const dotLabel = topic || (stats.notebooks > 0 ? 'Notebook' : 'Book');
  const updated = formatGitHubDate(book.meta.updated);
  const published = formatGitHubDate(book.meta.date);
  return (
    <div className="tx-gh-only tx-gh-row-meta">
      <span className="tx-gh-category">
        <i aria-hidden="true" style={{ backgroundColor: dotColor }} />
        {dotLabel}
      </span>
      <span className="tx-gh-meta-item">
        <GitHubIcon icon={BookIcon} />
        {stats.chapters} {stats.chapters === 1 ? 'chapter' : 'chapters'}
      </span>
      {stats.parts > 0 && (
        <span className="tx-gh-meta-item">
          <GitHubIcon icon={FileDirectoryIcon} />
          {stats.parts} {stats.parts === 1 ? 'part' : 'parts'}
        </span>
      )}
      {stats.notebooks > 0 && (
        <span className="tx-gh-meta-item">
          <GitHubIcon icon={FileCodeIcon} />
          {stats.notebooks} {stats.notebooks === 1 ? 'notebook' : 'notebooks'}
        </span>
      )}
      {github.books.showReadingTime && stats.readingMinutes > 0 && (
        <span className="tx-gh-meta-item">
          <GitHubIcon icon={ClockIcon} />
          {stats.readingMinutes} min read
        </span>
      )}
      {github.books.showWordCount && stats.wordCount > 0 && (
        <span className="tx-gh-meta-item">
          <GitHubIcon icon={TypographyIcon} />
          {stats.wordCount.toLocaleString('en-US')} words
        </span>
      )}
      {book.meta.author && (
        <span className="tx-gh-meta-item">
          <GitHubIcon icon={PersonIcon} />
          {book.meta.author}
        </span>
      )}
      {updated ? (
        <time dateTime={book.meta.updated ?? undefined}>Updated on {updated}</time>
      ) : published ? (
        <time dateTime={book.meta.date ?? undefined}>Published on {published}</time>
      ) : null}
    </div>
  );
}

export function GitHubPostRowTopics({
  env,
  current,
  post,
  tagSlugs,
}: {
  env: PageRenderEnv;
  current: string;
  post: BlogWorkIrV3;
  tagSlugs: ReadonlyMap<string, string>;
}) {
  if (!env.config.theme.github) return null;
  const seriesGroup = post.options.series ? env.blog.series.get(JSON.stringify([post.options.series])) : undefined;
  if (post.meta.tags.length === 0 && !seriesGroup) return null;
  return (
    <ul className="tx-gh-only tx-gh-topics">
      {seriesGroup && (
        <li>
          <a className="tx-gh-topic-pill tx-gh-topic-series" href={env.router.relativeHref(current, seriesGroup.route)}>
            {post.options.series}
          </a>
        </li>
      )}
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
  );
}

export function GitHubPostRowMeta({ env, post }: { env: PageRenderEnv; post: BlogWorkIrV3 }) {
  const github = env.config.theme.github;
  if (!github) return null;
  const primary = post.options.categories[0];
  const updated = formatGitHubDate(post.meta.updated);
  const published = formatGitHubDate(post.meta.date);
  return (
    <div className="tx-gh-only tx-gh-row-meta">
      <span className="tx-gh-category">
        <i aria-hidden="true" style={{ backgroundColor: categoryColor(primary, github.categoryColors) }} />
        {primary || 'Uncategorized'}
      </span>
      {github.posts.showReadingTime && (
        <span className="tx-gh-meta-item">
          <GitHubIcon icon={ClockIcon} />
          {post.reading_minutes} min read
        </span>
      )}
      {github.posts.showWordCount && (
        <span className="tx-gh-meta-item">
          <GitHubIcon icon={TypographyIcon} />
          {post.word_count.toLocaleString('en-US')} words
        </span>
      )}
      {updated ? (
        <time dateTime={post.meta.updated ?? undefined}>Updated on {updated}</time>
      ) : published ? (
        <time dateTime={post.meta.date ?? undefined}>
          <GitHubIcon icon={CalendarIcon} />
          {published}
        </time>
      ) : null}
    </div>
  );
}

export function GitHubWorkBadges({
  env,
  kind,
  pinned,
  notebook,
}: {
  env: PageRenderEnv;
  kind: 'book' | 'post';
  pinned?: boolean;
  notebook?: boolean;
}) {
  if (!env.config.theme.github) return null;
  return (
    <>
      <span className="tx-gh-only tx-gh-badge">{kind === 'book' ? (notebook ? 'Book · Notebook' : 'Book') : 'Post'}</span>
      {pinned && (
        <span className="tx-gh-only tx-gh-badge tx-gh-badge-pinned">
          <GitHubIcon icon={PinIcon} size={12} />
          Pinned
        </span>
      )}
    </>
  );
}

export function GitHubListPagination({
  pagination,
}: {
  pagination: { enabled: boolean; pageSize: number };
}) {
  if (!pagination.enabled) return null;
  return (
    <div
      className="tx-gh-only tx-gh-paginate-container"
      data-gh-page-size={pagination.pageSize}
      hidden
    >
      <nav className="tx-gh-pagination" aria-label="Pagination">
        <button
          type="button"
          className="tx-gh-page-prev"
          aria-label="Previous page"
          aria-disabled="true"
          disabled
        >
          Previous
        </button>
        <button
          type="button"
          className="tx-gh-page-next"
          aria-label="Next page"
        >
          Next
        </button>
      </nav>
    </div>
  );
}
