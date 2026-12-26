import React from 'react';
import { ArrowUpRight, Network } from 'lucide-react';
import { RenderTitle } from '../../ssg/blocks.js';
import type { PageRenderEnv } from '../../ssg/pages.js';
import type { BlogWorkIrV3, BookWorkIrV3, ChapterIrV3 } from '../../types.js';
import { ui } from '../../ssg/ui-language.js';

export function FolioChapterMasthead({
  env,
  current,
  book,
  chapter,
  partTitle,
  isAppendix,
  graphHref,
}: {
  env: PageRenderEnv;
  current: string;
  book: BookWorkIrV3;
  chapter: ChapterIrV3;
  partTitle?: string;
  isAppendix: boolean;
  graphHref?: string;
}) {
  if (!env.config.theme.folio) return null;
  const bookHref = env.router.relativeHref(current, `books/${book.slug}/index.html`);
  const booksHref = env.router.relativeHref(current, 'books/index.html');
  return (
    <div className="tx-fl-only tx-fl-reading-head">
      <nav className="tx-fl-crumb" aria-label="Breadcrumb">
        <a href={booksHref}>{ui(env.i18n, 'books')}</a>
        <span>/</span>
        <a href={bookHref}><RenderTitle title={book.meta.title} inlines={book.meta.title_inlines} /></a>
        {partTitle && (
          <>
            <span>/</span>
            <span>{partTitle}</span>
          </>
        )}
      </nav>
      <div className="tx-fl-reading-meta">
        <span>
          {isAppendix ? 'APPENDIX' : chapter.source_kind === 'notebook' ? 'NOTEBOOK' : 'CHAPTER'}
          {chapter.number ? ` ${chapter.number}` : ''}
        </span>
        <span className="tx-fl-sep">·</span>
        <span>
          {chapter.word_count.toLocaleString('en-US')} {ui(env.i18n, 'wordsUnit')}
        </span>
        <span className="tx-fl-sep">·</span>
        <span>
          {ui(env.i18n, (l) => l.tUi('minRead').replace('{n}', String(chapter.reading_minutes)))}
        </span>
        {graphHref && (
          <a className="tx-fl-graph-chip" href={graphHref}>
            <Network size={13} aria-hidden="true" />
            <span>{ui(env.i18n, 'graph')}</span>
          </a>
        )}
      </div>
    </div>
  );
}

export function FolioPostAside({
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
  if (!env.config.theme.folio) return null;
  const showOutline = post.options.show_toc && post.toc.length > 0;
  const seriesGroup = post.options.series ? env.blog.series.get(post.options.series) : undefined;
  return (
    <aside className="tx-fl-only tx-fl-post-aside" aria-label={env.i18n.tUi('outline')}>
      {showOutline && (
        <nav className="tx-fl-outline" data-tx-part="toc" data-fl-scrollspy="">
          <div className="tx-fl-aside-label">{ui(env.i18n, 'outline')}</div>
          <ul>
            {post.toc.map((t) => (
              <li key={t.anchor} data-level={t.level}>
                <a href={`#${t.anchor}`}>
                  {t.number ? <span className="tx-fl-out-num">{t.number}</span> : null}
                  <span><RenderTitle title={t.title} inlines={t.title_inlines} /></span>
                </a>
              </li>
            ))}
          </ul>
        </nav>
      )}
      <div className="tx-fl-aside-meta">
        <dl>
          {post.meta.author && (
            <div>
              <dt>AUTHOR</dt>
              <dd>{post.meta.author}</dd>
            </div>
          )}
          {post.meta.date && (
            <div>
              <dt>DATE</dt>
              <dd>{post.meta.date}</dd>
            </div>
          )}
          <div>
            <dt>LENGTH</dt>
            <dd>
              {post.word_count.toLocaleString('en-US')} {ui(env.i18n, 'wordsUnit')} ·{' '}
              {ui(env.i18n, (l) => l.tUi('minRead').replace('{n}', String(post.reading_minutes)))}
            </dd>
          </div>
          {seriesGroup && (
            <div>
              <dt>{ui(env.i18n, 'series')}</dt>
              <dd>
                <a href={env.router.relativeHref(current, seriesGroup.route)}>
                  {post.options.series} <ArrowUpRight size={12} />
                </a>
              </dd>
            </div>
          )}
        </dl>
        {graphHref && (
          <a className="tx-fl-aside-graph" href={graphHref}>
            <Network size={13} aria-hidden="true" />
            <span>{ui(env.i18n, 'graph')}</span>
          </a>
        )}
      </div>
    </aside>
  );
}
