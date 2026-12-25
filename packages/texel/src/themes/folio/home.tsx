import React from 'react';
import { ArrowRight, ArrowUpRight, NotebookPen } from 'lucide-react';
import type { PageRenderEnv } from '../../ssg/pages.js';
import type { BookWorkIrV3 } from '../../types.js';
import { ui } from '../../ssg/ui-language.js';

function padIndex(n: number): string {
  return String(n).padStart(2, '0');
}

function allBookChapters(book: BookWorkIrV3) {
  return [...book.chapters, ...book.parts.flatMap((p) => p.chapters)];
}

export function FolioHome({ env }: { env: PageRenderEnv }) {
  const { config, blog, siteIr, router } = env;
  const folio = config.theme.folio;
  if (!folio) return null;

  const { site } = config;
  const books = siteIr.works.filter((w): w is BookWorkIrV3 => w.kind === 'book' && !w.meta.draft);
  const posts = blog.timeline;
  const visiblePosts = posts.slice(0, folio.home.postCount);
  const examples = books.find((b) => b.slug === config.exampleBook);
  const primaryHref = examples
    ? router.pagePath(examples.id, 'index')
    : posts.length
      ? router.pagePath(posts[0].id, 'blog')
      : books.length
        ? router.pagePath(books[0].id, 'index')
        : undefined;

  const categories = [
    ...new Set(visiblePosts.map((p) => p.options.categories[0]).filter((c): c is string => Boolean(c))),
  ];
  const profile = site.profile;
  const showBooks = folio.home.showBooks && books.length > 0;
  const showAuthor = folio.home.showAuthor && Boolean(profile);
  const onlyFolio = !config.theme.switcher;
  const rootClass = onlyFolio ? 'tx-fl-home' : 'tx-fl-only tx-fl-home';
  const leadPost = visiblePosts.length > 0 && visiblePosts[0].meta.cover_asset_id ? visiblePosts[0] : null;
  const tablePosts = leadPost ? visiblePosts.slice(1) : visiblePosts;
  let sectionNo = 0;

  return (
    <main data-tx-part="main" className={rootClass}>
      {/* Band 0: Asymmetric Swiss Editorial Masthead */}
      <section className={env.bannerAssetRel ? 'tx-fl-masthead has-plate' : 'tx-fl-masthead'}>
        <div className="tx-fl-masthead-copy">
          <div className="tx-fl-kicker">
            <span className="tx-fl-dot" aria-hidden="true" />
            <span>{site.title}</span>
            {books.length > 0 && (
              <>
                <span className="tx-fl-sep">/</span>
                <span>{padIndex(books.length)} {ui(env.i18n, 'books')}</span>
              </>
            )}
            {posts.length > 0 && (
              <>
                <span className="tx-fl-sep">/</span>
                <span>{padIndex(posts.length)} {ui(env.i18n, 'blog')}</span>
              </>
            )}
          </div>
          <h1>{site.subtitle || site.title}</h1>
          {site.description && <p className="tx-fl-lead-desc">{site.description}</p>}
          <div className="tx-fl-actions">
            {primaryHref && (
              <a className="tx-fl-btn-primary" href={primaryHref}>
                <span>{ui(env.i18n, examples ? 'syntax' : 'startReading')}</span>
                <ArrowRight size={15} />
              </a>
            )}
            {books.length > 0 && (
              <a className="tx-fl-btn-ghost" href="books/index.html">
                <span>{ui(env.i18n, 'books')}</span>
                <ArrowUpRight size={14} />
              </a>
            )}
            {config.graph.enabled && (
              <a className="tx-fl-btn-ghost" href="graph.html">
                <span>{ui(env.i18n, 'graph')}</span>
                <ArrowUpRight size={14} />
              </a>
            )}
          </div>
        </div>

        {env.bannerAssetRel ? (
          <figure className="tx-fl-masthead-plate">
            <img src={env.bannerAssetRel} alt="" />
          </figure>
        ) : showAuthor && profile ? (
          <aside className="tx-fl-masthead-spec">
            <div className="tx-fl-spec-head">
              {env.avatarAssetRel && (
                <img
                  className="tx-fl-spec-avatar"
                  data-shape={profile.avatarShape}
                  src={env.avatarAssetRel}
                  alt={profile.name}
                />
              )}
              <div>
                <strong>{profile.name}</strong>
                {profile.location && <span className="tx-fl-spec-loc">{profile.location}</span>}
              </div>
            </div>
            {profile.bio && <p>{profile.bio}</p>}
            <dl className="tx-fl-spec-metrics">
              <div>
                <dt>{ui(env.i18n, 'books')}</dt>
                <dd>{padIndex(books.length)}</dd>
              </div>
              <div>
                <dt>{ui(env.i18n, 'blog')}</dt>
                <dd>{padIndex(posts.length)}</dd>
              </div>
              <div>
                <dt>{ui(env.i18n, 'tags')}</dt>
                <dd>{padIndex(siteIr.tags.length)}</dd>
              </div>
            </dl>
          </aside>
        ) : null}
      </section>

      {/* Band 1: Monographs & Books Architectural Gallery */}
      {showBooks && (() => {
        sectionNo += 1;
        return (
          <section className={onlyFolio ? 'tx-fl-band tx-shelf' : 'tx-fl-band tx-fl-shelf'}>
            <header className="tx-fl-band-head">
              <div className="tx-fl-band-title">
                <span className="tx-fl-index">{padIndex(sectionNo)}</span>
                <h2>{ui(env.i18n, 'books')}</h2>
              </div>
              <a className="tx-fl-band-more" href="books/index.html">
                <span>{ui(env.i18n, 'seeAll')}</span>
                <ArrowRight size={14} />
              </a>
            </header>
            <div className="tx-fl-book-grid" data-count={books.length === 1 ? '1' : books.length === 2 ? '2' : '3'}>
              {books.map((book, idx) => {
                const list = allBookChapters(book);
                const notebookCount = list.filter((c) => c.source_kind === 'notebook').length;
                const previewChapters = list.slice(0, 3);
                const bookHref = router.pagePath(book.id, 'index');
                return (
                  <article key={book.id} className="tx-fl-book-cell">
                    <div className="tx-fl-book-top">
                      <span className="tx-fl-vol-no">VOL. {padIndex(idx + 1)}</span>
                      <span className="tx-fl-vol-meta">
                        {ui(env.i18n, (l) => l.tUi('chaptersCount').replace('{n}', String(list.length)))}
                        {notebookCount > 0 ? ` · ${notebookCount} NB` : ''}
                      </span>
                    </div>
                    <a className="tx-fl-book-link" href={bookHref}>
                      {book.meta.cover_asset_id && (
                        <img
                          className="tx-fl-book-cover"
                          src={`assets/${book.meta.cover_asset_id}`}
                          alt=""
                        />
                      )}
                      <div className="tx-fl-book-copy">
                        <h3 lang={book.meta.lang || undefined}>{book.meta.title}</h3>
                        {book.meta.subtitle && <p className="tx-fl-book-sub">{book.meta.subtitle}</p>}
                        {book.meta.summary && <p className="tx-fl-book-sum">{book.meta.summary}</p>}
                      </div>
                    </a>
                    {previewChapters.length > 0 && (
                      <ol className="tx-fl-book-toc">
                        {previewChapters.map((ch, cIdx) => (
                          <li key={ch.id}>
                            <a href={router.pagePath(book.id, ch.id)}>
                              <span className="tx-fl-toc-num">{padIndex(cIdx + 1)}</span>
                              <span className="tx-fl-toc-label">{ch.title}</span>
                              {ch.source_kind === 'notebook' && <NotebookPen size={13} />}
                            </a>
                          </li>
                        ))}
                      </ol>
                    )}
                  </article>
                );
              })}
            </div>
          </section>
        );
      })()}

      {/* Band 2: Essays & Research Index (Lead Plate + Swiss Tabular Catalogue) */}
      {visiblePosts.length > 0 && (() => {
        sectionNo += 1;
        return (
          <section className="tx-fl-band tx-fl-essays" data-fl-home-essays="">
            <header className="tx-fl-band-head">
              <div className="tx-fl-band-title">
                <span className="tx-fl-index">{padIndex(sectionNo)}</span>
                <h2>{ui(env.i18n, 'latest')}</h2>
              </div>
              <div className="tx-fl-band-right">
                {categories.length > 1 && (
                  <div className="tx-fl-home-chips" role="group" aria-label={env.i18n.tUi('categories')}>
                    <button type="button" data-fl-cat="" aria-pressed="true">
                      {ui(env.i18n, 'graphAll')}
                    </button>
                    {categories.map((cat) => (
                      <button key={cat} type="button" data-fl-cat={cat} aria-pressed="false">
                        {cat}
                      </button>
                    ))}
                  </div>
                )}
                <a className="tx-fl-band-more" href="blog/index.html">
                  <span>{ui(env.i18n, 'seeAll')}</span>
                  <ArrowRight size={14} />
                </a>
              </div>
            </header>

            {leadPost && (
              <article
                className="tx-fl-essay-lead"
                data-tx-part="card"
                data-fl-category={leadPost.options.categories[0] ?? ''}
              >
                <a href={router.pagePath(leadPost.id, 'blog')}>
                  <div className="tx-fl-essay-lead-img">
                    <img src={`assets/${leadPost.meta.cover_asset_id}`} alt="" />
                  </div>
                  <div className="tx-fl-essay-lead-body">
                    <div className="tx-fl-essay-meta">
                      {leadPost.options.categories[0] && (
                        <span className="tx-fl-cat-tag">{leadPost.options.categories[0]}</span>
                      )}
                      {leadPost.meta.date && <time>{leadPost.meta.date}</time>}
                      <span>
                        {ui(env.i18n, (l) => l.tUi('minRead').replace('{n}', String(leadPost.reading_minutes)))}
                      </span>
                    </div>
                    <h3 lang={leadPost.meta.lang || undefined}>{leadPost.meta.title}</h3>
                    {leadPost.meta.summary && <p>{leadPost.meta.summary}</p>}
                    <span className="tx-fl-read-cue">
                      {ui(env.i18n, 'startReading')} <ArrowRight size={14} />
                    </span>
                  </div>
                </a>
              </article>
            )}

            {tablePosts.length > 0 && (
              <div className="tx-fl-essay-table">
                {tablePosts.map((post) => (
                  <article
                    key={post.id}
                    className="tx-fl-essay-row"
                    data-tx-part="card"
                    data-fl-category={post.options.categories[0] ?? ''}
                  >
                    <a href={router.pagePath(post.id, 'blog')}>
                      <time className="tx-fl-row-date">{post.meta.date ?? '—'}</time>
                      <div className="tx-fl-row-main">
                        <h3 lang={post.meta.lang || undefined}>{post.meta.title}</h3>
                        {post.meta.summary && <p>{post.meta.summary}</p>}
                      </div>
                      <div className="tx-fl-row-tax">
                        {post.options.categories[0] ? (
                          <span className="tx-fl-cat-tag">{post.options.categories[0]}</span>
                        ) : post.meta.tags[0] ? (
                          <span className="tx-fl-cat-tag">{post.meta.tags[0]}</span>
                        ) : null}
                      </div>
                      <span className="tx-fl-row-time">
                        {ui(env.i18n, (l) => l.tUi('minRead').replace('{n}', String(post.reading_minutes)))}
                        <ArrowUpRight size={14} />
                      </span>
                    </a>
                  </article>
                ))}
              </div>
            )}
          </section>
        );
      })()}

      {/* Band 3: Editorial Colophon & Site Index */}
      {(showAuthor || blog.categories.size > 0 || blog.series.size > 0 || siteIr.tags.length > 0) && (
        <section className="tx-fl-band tx-fl-colophon">
          {showAuthor && profile && (
            <div className="tx-fl-colophon-author">
              <div className="tx-fl-colophon-head">
                {env.avatarAssetRel && (
                  <img
                    className="tx-fl-colophon-avatar"
                    data-shape={profile.avatarShape}
                    src={env.avatarAssetRel}
                    alt={profile.name}
                  />
                )}
                <div>
                  <h2>{profile.name}</h2>
                  {profile.location && <span className="tx-fl-colophon-loc">{profile.location}</span>}
                </div>
              </div>
              {profile.bio && <p className="tx-fl-colophon-bio">{profile.bio}</p>}
              {profile.links && profile.links.length > 0 && (
                <div className="tx-fl-colophon-links">
                  {profile.links.map((l) => (
                    <a key={l.url} href={l.url} target="_blank" rel="noopener noreferrer">
                      {l.label} <ArrowUpRight size={13} />
                    </a>
                  ))}
                </div>
              )}
              <dl className="tx-fl-colophon-metrics">
                <div>
                  <dt>{ui(env.i18n, 'blog')}</dt>
                  <dd>{padIndex(posts.length)}</dd>
                </div>
                <div>
                  <dt>{ui(env.i18n, 'books')}</dt>
                  <dd>{padIndex(books.length)}</dd>
                </div>
                <div>
                  <dt>{ui(env.i18n, 'categories')}</dt>
                  <dd>{padIndex(blog.categories.size)}</dd>
                </div>
                <div>
                  <dt>{ui(env.i18n, 'tags')}</dt>
                  <dd>{padIndex(siteIr.tags.length)}</dd>
                </div>
              </dl>
            </div>
          )}

          <div className="tx-fl-colophon-index">
            <span className="tx-fl-colophon-label">{ui(env.i18n, 'archives')}</span>
            <ul>
              {books.length > 0 && (
                <li>
                  <a href="books/index.html">
                    <span>{ui(env.i18n, 'books')}</span>
                    <span className="tx-fl-count">{padIndex(books.length)}</span>
                  </a>
                </li>
              )}
              {posts.length > 0 && (
                <li>
                  <a href="blog/archives/index.html">
                    <span>{ui(env.i18n, 'archives')}</span>
                    <span className="tx-fl-count">{padIndex(posts.length)}</span>
                  </a>
                </li>
              )}
              {blog.categories.size > 0 && (
                <li>
                  <a href="categories/index.html">
                    <span>{ui(env.i18n, 'categories')}</span>
                    <span className="tx-fl-count">{padIndex(blog.categories.size)}</span>
                  </a>
                </li>
              )}
              {blog.series.size > 0 && (
                <li>
                  <a href="series/index.html">
                    <span>{ui(env.i18n, 'series')}</span>
                    <span className="tx-fl-count">{padIndex(blog.series.size)}</span>
                  </a>
                </li>
              )}
              {siteIr.tags.length > 0 && (
                <li>
                  <a href="tags/index.html">
                    <span>{ui(env.i18n, 'tags')}</span>
                    <span className="tx-fl-count">{padIndex(siteIr.tags.length)}</span>
                  </a>
                </li>
              )}
              {siteIr.about && (
                <li>
                  <a href="about/index.html">
                    <span>{ui(env.i18n, 'about')}</span>
                    <span className="tx-fl-count">→</span>
                  </a>
                </li>
              )}
              {site.url && blog.dated.length > 0 && (
                <li>
                  <a href="rss.xml">
                    <span>RSS / Atom</span>
                    <span className="tx-fl-count">XML</span>
                  </a>
                </li>
              )}
            </ul>
          </div>
        </section>
      )}
    </main>
  );
}
