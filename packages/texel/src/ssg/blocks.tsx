import { ui, uiAttr } from './ui-language.js';
import React from 'react';
import type { BlockProps } from '../theme.js';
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
import type { collectFootnotes, readerIndex } from './reading.js';
import { disclosures, safeInlines } from './markup.js';

export interface RenderCtx {
  reader?: ReturnType<typeof readerIndex>;
  footnotes?: ReturnType<typeof collectFootnotes>;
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

function previewSource(ctx: RenderCtx, work: string, page: string) {
  const mode = ctx.config.previewSource;
  if (!ctx.reader || mode === 'never') return '';
  const title = ctx.reader.works.get(work);
  const chapter = ctx.reader.titles.get(work+'::'+page);
  if (mode === 'always' || ctx.currentWorkId !== work) return [title,chapter].filter(Boolean).join(' / ');
  return ctx.router.pagePath(work,page) === ctx.currentHtmlPath ? '' : chapter ?? '';
}

export function Footnotes({ctx}: {ctx: RenderCtx}) {
  const notes = ctx.footnotes?.notes;
  if (!notes?.length) return null;
  return <aside className="tx-footnotes">
    <h2>{ui(ctx.i18n,'footnotes')}</h2>
    <ol>{notes.map(note=><li key={note.id} id={'fn-'+note.id} className="tx-footnote">
      <div className="tx-note-content"><RenderBlocks blocks={note.body} ctx={ctx}/></div>
      {note.returns.map((anchor,i)=><a key={anchor} href={'#'+anchor} className="tx-fn-back"
        aria-label={ctx.i18n.tUi('backToNote')+' '+note.number+'.'+(i+1)}>↩{note.returns.length>1 && <sup>{i+1}</sup>}</a>)}
    </li>)}</ol>
  </aside>;
}

export function RenderInlines({ inlines, ctx }: { inlines: InlineIrV3[]; ctx: RenderCtx }) {
  const sep = ctx.i18n.locale.startsWith('zh') || ctx.i18n.locale.startsWith('ja') ? '、' : ', ';
  return (
    <>
      {safeInlines(inlines,(item, idx) => {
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
            return <MathNode key={idx} tex={item.tex} display={false} />;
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
          case 'footnote_ref': {
            const note = ctx.footnotes?.positions.get(item);
            if (!note) return <sup key={idx}>[{item.id}]</sup>;
            return (
              <sup key={idx} className="tx-fn-ref" id={note.anchor}>
                <a href={`#fn-${item.id}`} data-note={'fn-'+item.id} data-label={ctx.i18n.tUi('footnotes')}>{note.number}</a>
              </sup>
            );
          }
          case 'ref':
            return (
              <React.Fragment key={idx}>
                {item.items.map((refItem, rIdx) => {
                  if (refItem.availability === 'unresolved') {
                    const fallbackLabel = item.custom_text || `[? ${refItem.target_id}]`;
                    return (
                      <React.Fragment key={rIdx}>
                        {rIdx > 0 ? sep : null}
                        <span
                          className="tx-ref tx-unavailable tx-ref-unresolved"
                          data-target={refItem.target_id}
                        >
                          {fallbackLabel}
                        </span>
                      </React.Fragment>
                    );
                  }
                  const label = item.custom_text
                    ? item.custom_text
                    : item.format === 'number'
                      ? (refItem.number ?? refItem.target_id)
                      : ctx.i18n.tRefLabel(refItem.target_kind, refItem.number, refItem.title);
                  const destPath = ctx.router.pagePath(refItem.target_work, refItem.target_page);
                  const source = previewSource(ctx,refItem.target_work,refItem.target_page);
                  const href = ctx.router.relativeHref(ctx.currentHtmlPath, destPath, refItem.target_anchor);
                  return (
                    <React.Fragment key={rIdx}>
                      {rIdx > 0 ? sep : null}
                      {refItem.availability === 'preview_only' ? (
                        <span
                          className="tx-ref tx-unavailable"
                          tabIndex={0}
                          data-target={refItem.target_id}
                          data-source={source}
                        >
                          {label}
                        </span>
                      ) : (
                        <a className="tx-ref" href={href} data-target={refItem.target_id} data-source={source}>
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
            if (!firstAnchor) {
              return (
                <span key={idx} className="tx-cite tx-unavailable tx-cite-unresolved" data-bib-key={firstKey}>
                  <StyledSpans spans={item.rendered} />
                </span>
              );
            }
            const destPath = ctx.bibTargetHtmlPath ?? ctx.currentHtmlPath;
            const href = ctx.router.relativeHref(ctx.currentHtmlPath, destPath, firstAnchor);
            const entries = item.keys.map((key,i)=>{
              const loc = item.locators?.[i];
              // Citation locators belong to the work, even with an English-only UI.
              const label = loc ? ctx.i18n.dict.ui[loc.kind === 'page' ? 'locatorPage' : 'locatorChapter'].replace('{n}',()=>loc.value) : '';
              return {key,label};
            });
            return (
              <a key={idx} className="tx-cite" href={href} data-bib-key={firstKey} data-citations={JSON.stringify(entries)}>
                <StyledSpans spans={item.rendered} />
              </a>
            );
          }
        }
      })}
    </>
  );
}

function MathNode({ tex, display }: { tex: string; display: boolean }) {
  return (
    <span
      className={display ? 'tx-math tx-math-display' : 'tx-math tx-math-inline'}
      data-tex={tex}
      data-display={display ? 'true' : 'false'}
    >
      {display ? '$$' + tex + '$$' : '$' + tex + '$'}
    </span>
  );
}

function RenderStaticTitleInlines({ inlines }: { inlines: InlineIrV3[] }) {
  return (
    <>
      {inlines.map((item, idx) => {
        switch (item.kind) {
          case 'markup':
            return <span key={idx} className="tx-markup">{item.value}</span>;
          case 'text':
            return <React.Fragment key={idx}>{item.value}</React.Fragment>;
          case 'code':
            return <code key={idx}>{item.value}</code>;
          case 'math':
            return <MathNode key={idx} tex={item.tex} display={false} />;
          case 'emphasis':
            return <em key={idx}><RenderStaticTitleInlines inlines={item.children} /></em>;
          case 'strong':
            return <strong key={idx}><RenderStaticTitleInlines inlines={item.children} /></strong>;
          case 'strikethrough':
            return <del key={idx}><RenderStaticTitleInlines inlines={item.children} /></del>;
          case 'link':
            return <RenderStaticTitleInlines key={idx} inlines={item.children} />;
          case 'soft_break':
            return <React.Fragment key={idx}> </React.Fragment>;
          case 'hard_break':
            return <br key={idx} />;
          default:
            return <React.Fragment key={idx}>{plainTextInlines([item])}</React.Fragment>;
        }
      })}
    </>
  );
}

export function RenderTitle({
  title,
  inlines,
  ctx,
}: {
  title: string;
  inlines?: InlineIrV3[] | null;
  ctx?: RenderCtx;
}) {
  if (!inlines || inlines.length === 0) return <>{title}</>;
  if (ctx) return <RenderInlines inlines={inlines} ctx={ctx} />;
  return <RenderStaticTitleInlines inlines={inlines} />;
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

function Relations({block,ctx}: {block: BlockIrV3; ctx: RenderCtx}) {
  if (!ctx.reader || !ctx.config.showRelations || !('meta' in block) || !block.meta.relations?.length) return null;
  const reader = ctx.reader;
  const links = block.meta.relations.map(({target,kind})=>{
    const ref = reader.previews.get(target);
    if (!ref) return null;
    const href = ctx.router.relativeHref(ctx.currentHtmlPath,ctx.router.pagePath(ref.work_id,ref.page_id),ref.anchor);
    return <span key={kind+target}>{ui(ctx.i18n,kind)} <a className="tx-ref" href={href} data-target={target}
      data-source={previewSource(ctx,ref.work_id,ref.page_id)}>{ref.title || ctx.i18n.tRefLabel(ref.kind,ref.number)}</a></span>;
  });
  return links.some(Boolean) ? <div className="tx-relations">{links}</div> : null;
}

export function RenderBlocks({ blocks, ctx }: { blocks: BlockIrV3[]; ctx: RenderCtx }) {
  return (
    <>
      {disclosures(blocks,(block, idx) => (
        <React.Fragment key={idx}>
          <RenderBlock block={block} ctx={ctx} />
          <Relations block={block} ctx={ctx}/>
        </React.Fragment>
      ))}
    </>
  );
}

export function RenderBlock({ block, ctx }: { block: BlockIrV3; ctx: RenderCtx }) {
  // The lookup key is the discriminant of this very block.
  const Component = ctx.config.theme.components?.[block.kind] as React.FC<BlockProps> | undefined;
  const child = <DefaultBlock block={block} ctx={ctx}/>;
  if (!Component) return child;
  return <Component block={block} site={ctx.config.site} pagePath={ctx.currentHtmlPath}
    locale={ctx.i18n.locale} t={ctx.i18n.tUi}
    href={(path, anchor) => ctx.router.relativeHref(ctx.currentHtmlPath,path,anchor)}
    renderBlocks={blocks => <RenderBlocks blocks={blocks} ctx={ctx}/>}
    renderInlines={inlines => <RenderInlines inlines={inlines} ctx={ctx}/>}
  >{child}</Component>;
}

function DefaultBlock({ block, ctx }: { block: BlockIrV3; ctx: RenderCtx }) {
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
      const fold = block.meta.attrs?.fold;
      const collapsible = fold === 'open' || fold === 'closed';
      const Container = collapsible ? 'details' : 'section';
      const Header = collapsible ? 'summary' : 'div';
      return (
        <Container open={collapsible ? fold === 'open' : undefined}
          id={block.meta.anchor}
          className={`tx-env tx-env-${block.env}`}
          data-env={block.env}
        >
          <Header className="tx-env-header">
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
          </Header>
          <div className="tx-env-body">
            <RenderBlocks blocks={block.body} ctx={ctx} />
            {isProof ? <span className="tx-qed" aria-hidden="true"/> : null}
          </div>
        </Container>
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

      return (
        <div
          id={block.meta.id ? block.meta.anchor : undefined}
          className="tx-tabs"
          data-tx-tabs="true"
          data-tab-sync={block.sync ?? undefined}
          data-default-tab={String(activeIdx)}
        >
          <div className="tx-tabs-bar" role="tablist" {...uiAttr(ctx.i18n,'aria-label','tabGroup')}>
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
            <MathNode tex={block.tex} display={true} />
          </div>
          {block.meta.number ? <span className="tx-eq-num">({block.meta.number})</span> : null}
        </div>
      );
    case 'table': {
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
            <table className="tx-table">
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
          className={`tx-figure${alignAttr ? ` tx-figure-align-${alignAttr}` : ''}`}
          style={widthAttr ? { width: widthAttr } : undefined}
        >
          {media ? (
            <div className="tx-media">
              <div className="tx-media-stage">
                <strong>{block.alt}</strong>
                <button hidden type="button" data-frame-src={media.src} data-frame-title={block.alt}>
                  {ui(ctx.i18n,'loadMedia')} {media.label}
                </button>
              </div>
              <a href={media.href} target="_blank" rel="noopener noreferrer">
                {media.label} · {ui(ctx.i18n,'openMedia')} ↗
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
        <figure id={block.meta.anchor} className="tx-fig-group tx-figure-group">
          <div className="tx-fig-grid tx-figure-group-grid" style={gridStyle}>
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
            <figcaption className="tx-fig-group-caption tx-figure-group-caption">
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
    case 'list': {
      const items = block.items.map((it, i) => (
        <li key={i} className={it.checked != null ? 'tx-task' : undefined}>
          {it.checked != null && <input type="checkbox" disabled checked={it.checked}/>}
          <RenderBlocks blocks={it.blocks} ctx={ctx} />
        </li>
      ));
      return block.ordered ? <ol start={block.start !== 1 ? block.start : undefined}>{items}</ol> : <ul>{items}</ul>;
    }
    case 'quote':
      return (
        <blockquote>
          <RenderBlocks blocks={block.body} ctx={ctx} />
        </blockquote>
      );
    case 'footnote':
      return null;
    case 'bibliography_slot':
      return ctx.bibliography && ctx.bibliography.length > 0 ? (
        <BibliographyList entries={ctx.bibliography} title={ui(ctx.i18n,'references')} />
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
  title: React.ReactNode;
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
      <h2>{ui(ctx.i18n,'backlinks')}</h2>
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
