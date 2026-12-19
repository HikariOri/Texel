import path from 'node:path';
import type { SiteIrV3 } from '../types.js';

/**
 * Deterministic logical-ID -> relative HTML path router for Texel v2 SSG.
 * Rust IR v3 contains ZERO `.html` paths; this module owns the entire URL layout.
 */
export class SiteRouter {
  private readonly pagePaths = new Map<string, string>();
  private readonly bookSlugs = new Map<string, string>();
  private readonly blogSlugs = new Map<string, string>();

  constructor(siteIr: SiteIrV3) {
    for (const w of siteIr.works) {
      if (w.kind === 'book') {
        this.bookSlugs.set(w.id, w.slug);
        this.setPage(w.id, 'index', `books/${w.slug}/index.html`);
        // The engine groups appendices under a logical part with no separate page.
        if (w.appendices.length) this.setPage(w.id, 'part-texel-appendices', `books/${w.slug}/index.html`);
        this.setPage(w.id, 'references', `books/${w.slug}/references.html`);
        for (const p of w.parts) {
          this.setPage(w.id, p.id, `books/${w.slug}/parts/${p.id}.html`);
          for (const c of p.chapters) {
            this.setPage(w.id, c.id, `books/${w.slug}/chapters/${c.id}.html`);
          }
        }
        for (const c of w.chapters) {
          this.setPage(w.id, c.id, `books/${w.slug}/chapters/${c.id}.html`);
        }
        for (const c of w.appendices) {
          this.setPage(w.id, c.id, `books/${w.slug}/chapters/${c.id}.html`);
        }
      } else {
        this.blogSlugs.set(w.id, w.slug);
        this.setPage(w.id, 'blog', `blog/${w.slug}/index.html`);
      }
    }
    if (siteIr.about) {
      this.setPage('about', 'about', 'about/index.html');
    }
  }

  private setPage(workId: string, pageId: string, relHtml: string): void {
    this.pagePaths.set(`${workId}::${pageId}`, relHtml);
  }

  pagePath(workId: string, pageId: string): string {
    return this.pagePaths.get(`${workId}::${pageId}`) ?? 'index.html';
  }

  bookSlug(workId: string): string {
    return this.bookSlugs.get(workId) ?? workId;
  }

  blogSlug(workId: string): string {
    return this.blogSlugs.get(workId) ?? workId;
  }

  /**
   * Compute exact relative POSIX href from `fromHtmlPath` (e.g. `books/analysis/chapters/ch-limits.html`)
   * to `toHtmlPath` (e.g. `blog/svd/index.html`), with optional `#anchor`.
   */
  relativeHref(fromHtmlPath: string, toHtmlPath: string, anchor?: string | null): string {
    const cleanAnchor = anchor && anchor !== 'top' ? `#${anchor}` : '';
    if (fromHtmlPath === toHtmlPath) {
      return cleanAnchor || '#';
    }
    const fromDir = path.posix.dirname(fromHtmlPath);
    let rel = path.posix.relative(fromDir, toHtmlPath);
    if (!rel) rel = path.posix.basename(toHtmlPath);
    return `${rel}${cleanAnchor}`;
  }

  /**
   * Compute relative prefix from `fromHtmlPath` back to site root (`"."`, `".."`, `"../.."`).
   */
  rootPrefix(fromHtmlPath: string): string {
    const fromDir = path.posix.dirname(fromHtmlPath);
    if (fromDir === '.' || fromDir === '') return '.';
    return path.posix.relative(fromDir, '.') || '.';
  }

  assetHref(fromHtmlPath: string, relFromRoot: string): string {
    const prefix = this.rootPrefix(fromHtmlPath);
    return prefix === '.' ? relFromRoot : `${prefix}/${relFromRoot}`;
  }
}
