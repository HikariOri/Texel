import React from 'react';
import type { I18nContext } from '../i18n.js';
import type {
  Alignment,
  BacklinkItemV3,
  BibliographyEntryV3,
  BlockIrV3,
  InlineIrV3,
  ResolvedTexelConfig,
  StyledSpanV3,
} from '../types.js';
import { codeKey, type HighlightMap } from './highlight.js';
import { mediaLinks } from './media.js';
import type { SiteRouter } from './router.js';

export interface RenderCtx {
  currentHtmlPath: string;
  currentWorkId: string;
  router: SiteRouter;
  config: ResolvedTexelConfig;
  i18n: I18nContext;
  highlights: HighlightMap;
  bibliography?: BibliographyEntryV3[];
  bibTargetHtmlPath?: string;
}

export function StyledSpans({ spans }: { spans: StyledSpanV3[] }) {
  return (
    <>
      {spans.map((s, idx) => {
        let node: React.ReactNode = s.text;
        if (s.superscript) node = <sup>{node}</sup>;
        if (s.subscript) node = <sub>{node}</sub>;
        if (s.small_caps) node = <span className="tx-small-caps">{node}</span>;
        if (s.italic) node = <em>{node}</em>;
        if (s.bold) node = <strong>{node}</strong>;
        if (s.href) {
          node = (
            <a href={s.href} target="_blank" rel="noopener noreferrer">
              {node}
            </a>
          );
        }
        return <React.Fragment key={idx}>{node}</React.Fragment>;
      })}
    </>
  );
}

export function RenderInlines({ inlines, ctx }: { inlines: InlineIrV3[]; ctx: RenderCtx }) {
  const sep = ctx.i18n.locale.startsWith('zh') || ctx.i18n.locale.startsWith('ja') ? '、' : ', ';
  return (
    <>
      {inlines.map((item, idx) => {
        switch (item.kind) {
          case 'text':
            return <React.Fragment key={idx}>{item.value}</React.Fragment>;
          case 'code':
            return <code key={idx}>{item.value}</code>;
          case 'emphasis':
            return (
              <em key={idx}>
                <RenderInlines inlines={item.children} ctx={ctx} />
              </em>
            );
          case 'strong':
            return (
              <strong key={idx}>
                <RenderInlines inlines={item.children} ctx={ctx} />
              </strong>
            );
          case 'strikethrough':
            return (
              <del key={idx}>
                <RenderInlines inlines={item.children} ctx={ctx} />
              </del>
            );
          case 'soft_break':
            return <React.Fragment key={idx}>{'\n'}</React.Fragment>;
          case 'hard_break':
            return <br key={idx} />;
          case 'math':
            return <MathNode key={idx} tex={item.tex} display={false} ctx={ctx} />;
          case 'link':
            return (
              <a
                key={idx}
                href={item.href}
                title={item.title ?? undefined}
                target={item.external ? '_blank' : undefined}
                rel={item.external ? 'noopener noreferrer' : undefined}
              >
                <RenderInlines inlines={item.children} ctx={ctx} />
              </a>
            );
          case 'inline_image':
            return (
              <img
                key={idx}
                className="tx-inline-img"
                src={ctx.router.assetHref(ctx.currentHtmlPath, `assets/${item.asset_id}`)}
                alt={item.alt}
                data-tx-asset={`assets/${item.asset_id}`}
              />
            );
          case 'footnote_ref':
            return (
              <sup key={idx} className="tx-fn-ref">
                <a href={`#fn-${item.id}`}>[{item.id}]</a>
              </sup>
            );
          case 'ref':
            return (
              <React.Fragment key={idx}>
                {item.items.map((refItem, rIdx) => {
                  const label = item.custom_text
                    ? item.custom_text
                    : item.format === 'number'
                      ? (refItem.number ?? refItem.target_id)
                      : ctx.i18n.tRefLabel(refItem.target_kind, refItem.number, refItem.title);
                  const destPath = ctx.router.pagePath(refItem.target_work, refItem.target_page);
                  const href = ctx.router.relativeHref(ctx.currentHtmlPath, destPath, refItem.target_anchor);
                  return (
                    <React.Fragment key={rIdx}>
                      {rIdx > 0 ? sep : null}
                      {refItem.availability === 'preview_only' ? (
                        <span
                          className="tx-ref tx-unavailable"
                          tabIndex={0}
                          data-target={refItem.target_id}
                        >
                          {label}
                        </span>
                      ) : (
                        <a className="tx-ref" href={href} data-target={refItem.target_id}>
                          {label}
                        </a>
                      )}
                    </React.Fragment>
                  );
                })}
              </React.Fragment>
            );
          case 'citation': {
            const firstKey = item.keys[0] ?? '';
            const firstAnchor = item.anchors[0] ?? '';
            const destPath = ctx.bibTargetHtmlPath ?? ctx.currentHtmlPath;
            const href = ctx.router.relativeHref(ctx.currentHtmlPath, destPath, firstAnchor);
            return (
              <a key={idx} className="tx-cite" href={href} data-bib-key={firstKey}>
                <StyledSpans spans={item.rendered} />
              </a>
            );
          }
        }
      })}
    </>
  );
}

function MathNode({
  tex,
  display,
  ctx,
}: {
  tex: string;
  display: boolean;
  ctx: RenderCtx;
}) {
  return (
    <span className="tx-formula">
      <span
        className={display ? 'tx-math tx-math-display' : 'tx-math tx-math-inline'}
        data-tex={tex}
        data-display={display ? 'true' : 'false'}
      >
        {display ? '$$' + tex + '$$' : '$' + tex + '$'}
      </span>
      <button
        type="button"
        hidden
        className="tx-copy-tex"
        data-copied={ctx.i18n.tUi('copied')}
        aria-label={ctx.i18n.tUi('copyCode') + ' LaTeX'}
      >
        {ctx.i18n.tUi('copyCode')} LaTeX
      </button>
    </span>
  );
}

function alignToTextAlign(a: Alignment | undefined): React.CSSProperties['textAlign'] {
  if (a === 'left' || a === 'center' || a === 'right') return a;
  return undefined;
}

function plainTextInlines(inlines: InlineIrV3[]): string {
  const parts: string[] = [];
  for (const node of inlines) {
    switch (node.kind) {
      case 'text':
        parts.push(node.value);
        break;
      case 'code':
        parts.push(node.value);
        break;
      case 'math':
        parts.push(node.tex);
        break;
      case 'emphasis':
      case 'strong':
      case 'strikethrough':
      case 'link':
        parts.push(plainTextInlines(node.children));
        break;
      case 'soft_break':
      case 'hard_break':
        parts.push(' ');
        break;
      default:
        break;
    }
  }
  return parts.join('').replace(/\s+/g, ' ').trim();
}

export function RenderBlocks({ blocks, ctx }: { blocks: BlockIrV3[]; ctx: RenderCtx }) {
  return (
    <>
      {blocks.map((block, idx) => (
        <RenderBlock key={idx} block={block} ctx={ctx} />
      ))}
    </>
  );
}

export function RenderBlock({ block, ctx }: { block: BlockIrV3; ctx: RenderCtx }) {
  switch (block.kind) {
    case 'paragraph':
      return (
        <p>
          <RenderInlines inlines={block.inlines} ctx={ctx} />
        </p>
      );
    case 'heading': {
      const Tag = (`h${Math.min(6, Math.max(2, block.level))}` as 'h2' | 'h3' | 'h4' | 'h5' | 'h6');
      return (
        <Tag id={block.meta.anchor}>
          {block.meta.number ? <span className="tx-heading-num">{block.meta.number} </span> : null}
          <RenderInlines inlines={block.inlines} ctx={ctx} />
        </Tag>
      );
    }
    case 'environment': {
      const envLabel = ctx.i18n.tEnv(block.env);
      const isProof = block.env === 'proof' || block.env === 'solution';
      return (
        <section
          id={block.meta.anchor}
          className={`tx-env tx-env-${block.env}`}
          data-env={block.env}
        >
          <div className="tx-env-header">
            <span className="tx-env-kind">
              {envLabel}
              {block.meta.number ? ` ${block.meta.number}` : ''}
            </span>
            {block.meta.title && block.meta.title.length > 0 ? (
              <span className="tx-env-title">
                {' '}
                <RenderInlines inlines={block.meta.title} ctx={ctx} />
              </span>
            ) : null}
          </div>
          <div className="tx-env-body">
            <RenderBlocks blocks={block.body} ctx={ctx} />
            {isProof ? <span className="tx-qed" aria-hidden="true">□</span> : null}
          </div>
        </section>
      );
    }
    case 'callout': {
      const defaultTitle = ctx.i18n.tCallout(block.callout_kind);
      const titleNode =
        block.title.length > 0 ? <RenderInlines inlines={block.title} ctx={ctx} /> : defaultTitle;
      if (block.fold === 'none') {
        return (
          <aside
            id={block.meta.id ? block.meta.anchor : undefined}
            className={`tx-callout tx-callout-${block.callout_kind}`}
            data-callout={block.callout_kind}
          >
            <div className="tx-callout-title">{titleNode}</div>
            <div className="tx-callout-body">
              <RenderBlocks blocks={block.body} ctx={ctx} />
            </div>
          </aside>
        );
      }
      return (
        <details
          id={block.meta.id ? block.meta.anchor : undefined}
          className={`tx-callout tx-callout-${block.callout_kind}`}
          data-callout={block.callout_kind}
          open={block.fold === 'open'}
        >
          <summary className="tx-callout-title">{titleNode}</summary>
          <div className="tx-callout-body">
            <RenderBlocks blocks={block.body} ctx={ctx} />
          </div>
        </details>
      );
    }
    case 'tabs': {
      const baseId = block.meta.anchor;
      const activeIdx =
        block.default_index >= 0 && block.default_index < block.items.length
          ? block.default_index
          : 0;
      const tabGroupLabel = ctx.i18n.tUi('tabGroup');
      return (
        <div
          id={block.meta.id ? block.meta.anchor : undefined}
          className="tx-tabs"
          data-tx-tabs="true"
          data-tab-sync={block.sync ?? undefined}
          data-default-tab={String(activeIdx)}
        >
          <div className="tx-tabs-bar" role="tablist" aria-label={tabGroupLabel}>
            {block.items.map((item, idx) => {
              const isActive = idx === activeIdx;
              const tabKey = item.key ?? plainTextInlines(item.title);
              return (
                <button
                  key={idx}
                  type="button"
                  role="tab"
                  id={`${baseId}-tab-${idx}`}
                  className={isActive ? 'tx-tab-btn is-active' : 'tx-tab-btn'}
                  aria-selected={isActive ? 'true' : 'false'}
                  aria-controls={`${baseId}-panel-${idx}`}
                  tabIndex={isActive ? 0 : -1}
                  data-tab-index={String(idx)}
                  data-tab-key={tabKey}
                >
                  <RenderInlines inlines={item.title} ctx={ctx} />
                </button>
              );
            })}
          </div>
          <div className="tx-tabs-panels">
            {block.items.map((item, idx) => {
              const isActive = idx === activeIdx;
              const tabKey = item.key ?? plainTextInlines(item.title);
              return (
                <div
                  key={idx}
                  role="tabpanel"
                  id={`${baseId}-panel-${idx}`}
                  className={isActive ? 'tx-tab-panel is-active' : 'tx-tab-panel'}
                  aria-labelledby={`${baseId}-tab-${idx}`}
                  aria-hidden={isActive ? 'false' : 'true'}
                  tabIndex={isActive ? 0 : -1}
                  data-tab-index={String(idx)}
                  data-tab-key={tabKey}
                >
                  <div className="tx-tab-print-title" aria-hidden="true">
                    <RenderInlines inlines={item.title} ctx={ctx} />
                  </div>
                  <RenderBlocks blocks={item.blocks} ctx={ctx} />
                </div>
              );
            })}
          </div>
        </div>
      );
    }
    case 'equation':
      return (
        <div id={block.meta.anchor} className="tx-eq">
          <div className="tx-eq-body">
            <MathNode tex={block.tex} display={true} ctx={ctx} />
          </div>
          {block.meta.number ? <span className="tx-eq-num">({block.meta.number})</span> : null}
        </div>
      );
    case 'table': {
      // Pure frontend style resolution: per-table `meta.attrs.style` > `texel.config.ts` `theme.table.style`
      const overrideStyle = typeof block.meta.attrs?.style === 'string' ? block.meta.attrs.style : undefined;
      const style = overrideStyle === 'normal' || overrideStyle === 'three-line'
        ? overrideStyle
        : ctx.config.theme.table.style;
      const tableLabel = ctx.i18n.tKind('table');
      return (
        <figure id={block.meta.anchor} className="tx-table-wrap">
          {block.meta.number || block.caption.length > 0 ? (
            <figcaption className="tx-table-caption">
              {block.meta.number ? (
                <strong className="tx-caption-label">
                  {tableLabel} {block.meta.number}
                  {block.caption.length > 0 ? ' ' : ''}
                </strong>
              ) : null}
              <RenderInlines inlines={block.caption} ctx={ctx} />
            </figcaption>
          ) : null}
          <div className="tx-table-scroll">
            <table className={`tx-table tx-table-${style}`} data-table-style={style}>
              <thead>
                <tr>
                  {block.header.map((cell, cIdx) => (
                    <th key={cIdx} style={{ textAlign: alignToTextAlign(block.alignments[cIdx]) }}>
                      <RenderInlines inlines={cell} ctx={ctx} />
                    </th>
                  ))}
                </tr>
              </thead>
              <tbody>
                {block.rows.map((row, rIdx) => (
                  <tr key={rIdx}>
                    {row.map((cell, cIdx) => (
                      <td key={cIdx} style={{ textAlign: alignToTextAlign(block.alignments[cIdx]) }}>
                        <RenderInlines inlines={cell} ctx={ctx} />
                      </td>
                    ))}
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </figure>
      );
    }
    case 'figure': {
      const provider = block.embed?.kind === 'remote' ? block.embed.provider : undefined;
      const figLabel = ctx.i18n.tKind(
        block.embed?.kind === 'video' || provider === 'youtube' ? 'video'
          : provider === 'sketchfab' ? 'model' : 'figure',
      );
      const media = block.embed?.kind === 'remote' ? mediaLinks(block.embed) : null;
      const assetRel = 'assets/' + (block.asset_id ?? '');
      const assetHref = block.asset_id ? ctx.router.assetHref(ctx.currentHtmlPath, assetRel) : undefined;
      const widthAttr = typeof block.meta.attrs?.width === 'string' ? block.meta.attrs.width : undefined;
      const alignAttr = typeof block.meta.attrs?.align === 'string' ? block.meta.attrs.align : undefined;
      return (
        <figure
          id={block.meta.anchor}
          className={`tx-figure${alignAttr ? ` tx-align-${alignAttr}` : ''}`}
          style={widthAttr ? { width: widthAttr } : undefined}
        >
          {media ? (
            <div className="tx-media">
              <div className="tx-media-stage">
                <strong>{block.alt}</strong>
                <button hidden type="button" data-frame-src={media.src} data-frame-title={block.alt}>
                  {ctx.i18n.tUi('loadMedia')} {media.label}
                </button>
              </div>
              <a href={media.href} target="_blank" rel="noopener noreferrer">
                {media.label} · {ctx.i18n.tUi('openMedia')} ↗
              </a>
            </div>
          ) : block.embed?.kind === 'video' ? (
            <video
              controls
              playsInline
              preload="metadata"
              src={assetHref}
              data-tx-asset={assetRel}
              poster={
                block.embed.poster_asset_id
                  ? ctx.router.assetHref(ctx.currentHtmlPath, `assets/${block.embed.poster_asset_id}`)
                  : undefined
              }
              data-tx-poster={
                block.embed.poster_asset_id ? `assets/${block.embed.poster_asset_id}` : undefined
              }
              aria-label={block.alt}
            />
          ) : (
            <img src={assetHref} alt={block.alt} data-tx-asset={assetRel} />
          )}
          {block.meta.number || block.caption.length > 0 ? (
            <figcaption>
              {block.meta.number ? (
                <strong className="tx-caption-label">
                  {figLabel} {block.meta.number}
                  {block.caption.length > 0 ? ' ' : ''}
                </strong>
              ) : null}
              <RenderInlines inlines={block.caption} ctx={ctx} />
            </figcaption>
          ) : null}
        </figure>
      );
    }
    case 'figure_group': {
      const figLabel = ctx.i18n.tKind('figure');
      const gridStyle: React.CSSProperties = {
        gridTemplateColumns: block.columns,
        gap: block.gap_px !== null && block.gap_px !== undefined ? `${block.gap_px}px` : undefined,
        gridTemplateAreas: block.areas
          ? block.areas.map((row) => `"${row.join(' ')}"`).join(' ')
          : undefined,
      };
      return (
        <figure id={block.meta.anchor} className="tx-fig-group">
          <div className="tx-fig-grid" style={gridStyle}>
            {block.figures.map((sub, sIdx) => {
              const assetRel = `assets/${sub.asset_id}`;
              const area = typeof sub.meta.attrs?.area === 'string' ? sub.meta.attrs.area : undefined;
              return (
                <figure
                  key={sIdx}
                  id={sub.meta.anchor}
                  className="tx-subfig"
                  style={area ? { gridArea: area } : undefined}
                >
                  <img
                    src={ctx.router.assetHref(ctx.currentHtmlPath, assetRel)}
                    alt={sub.alt}
                    data-tx-asset={assetRel}
                  />
                  <figcaption>
                    {sub.meta.number ? (
                      <strong className="tx-caption-label">({sub.meta.number.split('(').pop()?.replace(')', '') ?? sub.meta.number}) </strong>
                    ) : null}
                    <RenderInlines inlines={sub.caption} ctx={ctx} />
                  </figcaption>
                </figure>
              );
            })}
          </div>
          {block.meta.number || block.caption.length > 0 ? (
            <figcaption className="tx-fig-group-caption">
              {block.meta.number ? (
                <strong className="tx-caption-label">
                  {figLabel} {block.meta.number}
                  {block.caption.length > 0 ? ' ' : ''}
                </strong>
              ) : null}
              <RenderInlines inlines={block.caption} ctx={ctx} />
            </figcaption>
          ) : null}
        </figure>
      );
    }
    case 'code': {
      const shikiHtml = ctx.highlights.get(codeKey(block.language, block.code));
      const lang = block.language ?? undefined;
      if (shikiHtml) {
        return (
          <div
            className="tx-shiki-wrap"
            data-lang={lang}
            dangerouslySetInnerHTML={{ __html: shikiHtml }}
          />
        );
      }
      return (
        <pre data-lang={lang}>
          <code className={lang ? `language-${lang}` : undefined}>{block.code}</code>
        </pre>
      );
    }
    case 'output':
      return (
        <div className="tx-nb-output">
          {block.outputs.map((out, oIdx) => {
            if (out.kind === 'text') {
              return (
                <pre key={oIdx} className={`tx-output tx-nb-stream tx-nb-${out.stream}`}>
                  {out.text}
                </pre>
              );
            }
            if (out.kind === 'asset_image') {
              const assetRel = `assets/${out.asset_id}`;
              return (
                <img
                  key={oIdx}
                  className="tx-nb-img"
                  src={ctx.router.assetHref(ctx.currentHtmlPath, assetRel)}
                  alt="Notebook output"
                  data-tx-asset={assetRel}
                />
              );
            }
            return (
              <div
                key={oIdx}
                className="tx-nb-html"
                dangerouslySetInnerHTML={{ __html: out.html }}
              />
            );
          })}
        </div>
      );
    case 'list':
      return block.ordered ? (
        <ol start={block.start !== 1 ? block.start : undefined}>
          {block.items.map((it, i) => (
            <li key={i}>
              <RenderBlocks blocks={it.blocks} ctx={ctx} />
            </li>
          ))}
        </ol>
      ) : (
        <ul>
          {block.items.map((it, i) => (
            <li key={i}>
              <RenderBlocks blocks={it.blocks} ctx={ctx} />
            </li>
          ))}
        </ul>
      );
    case 'quote':
      return (
        <blockquote>
          <RenderBlocks blocks={block.body} ctx={ctx} />
        </blockquote>
      );
    case 'footnote':
      return (
        <aside id={`fn-${block.id}`} className="tx-footnote">
          <span className="tx-footnote-label">[{block.id}]</span>
          <RenderBlocks blocks={block.body} ctx={ctx} />
        </aside>
      );
    case 'bibliography_slot':
      return ctx.bibliography && ctx.bibliography.length > 0 ? (
        <BibliographyList entries={ctx.bibliography} title={ctx.i18n.tUi('references')} />
      ) : null;
    case 'thematic_break':
      return <hr />;
  }
}

export function BibliographyList({
  entries,
  title,
}: {
  entries: BibliographyEntryV3[];
  title: string;
}) {
  if (entries.length === 0) return null;
  return (
    <section className="tx-bibliography" id="references">
      <h2>{title}</h2>
      <ol className="tx-bib-list">
        {entries.map((e) => (
          <li key={e.key} id={e.anchor} className="tx-bib-entry">
            <StyledSpans spans={e.spans} />
          </li>
        ))}
      </ol>
    </section>
  );
}

export function BacklinksSection({
  items,
  ctx,
}: {
  items: BacklinkItemV3[];
  ctx: RenderCtx;
}) {
  if (items.length === 0) return null;
  return (
    <section className="tx-backlinks">
      <h2>{ctx.i18n.tUi('backlinks')}</h2>
      <ul className="tx-backlink-list">
        {items.map((b, idx) => {
          const destPath = ctx.router.pagePath(b.work_id, b.page_id);
          const href = ctx.router.relativeHref(ctx.currentHtmlPath, destPath, b.anchor);
          return (
            <li key={idx} className="tx-backlink-item">
              <a className="tx-backlink-link" href={href}>
                {b.source_title ?? b.source_id}
              </a>
            </li>
          );
        })}
      </ul>
    </section>
  );
}
