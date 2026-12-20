import { ui, uiAttr } from './ui-language.js';
import React from 'react';
import { ArrowUpRight, CodeXml, Eye, Search } from 'lucide-react';
import type { BlockIrV3, BookWorkIrV3, ChapterIrV3 } from '../types.js';
import { Footnotes, RenderBlocks, type RenderCtx } from './blocks.js';

function sampleSource(blocks: BlockIrV3[]) {
  const first = blocks[0];
  return first?.kind === 'code' && first.language === 'markdown' ? first.code : undefined;
}

export function ExampleCatalog({ book, ctx }: { book: BookWorkIrV3; ctx: RenderCtx }) {
  const { router, currentHtmlPath } = ctx;
  const groups = book.has_parts ? book.parts : [{ id: '', title: '', chapters: book.chapters }];
  return <main className="tx-catalog">
    <header>
      <h1>{book.meta.title}</h1>
      <RenderBlocks blocks={book.intro_blocks} ctx={ctx}/>
      <nav>
        <label><Search size={19}/><input type="search" {...uiAttr(ctx.i18n,'aria-label','findSyntax')} {...uiAttr(ctx.i18n,'placeholder','findSyntax')}/></label>
        {groups.map(group => group.title && <a key={group.id} href={'#' + group.id}>{group.title} ↓</a>)}
      </nav>
    </header>
    {groups.map(group => <section key={group.id} id={group.id || undefined}>
      {group.title && <h2>{group.title}</h2>}
      {group.chapters.map(ch => {
        const href = router.relativeHref(currentHtmlPath, router.pagePath(book.id, ch.id));
        return <div className="tx-category" key={ch.id}>
          <h3><a href={href}>{ch.title}<ArrowUpRight size={16}/></a>
            <small>{ui(ctx.i18n,l=>l.tUi('samples').replace('{n}',String(ch.sections.length)))}</small>
          </h3>
          <div>{ch.sections.map(sec =>
            <a key={sec.id} href={href + '#' + sec.id} data-example={sampleSource(sec.blocks) ?? ''}>{sec.title}</a>
          )}</div>
        </div>;
      })}
    </section>)}
    <p hidden role="status">{ui(ctx.i18n,'noMatches')}</p>
    <Footnotes ctx={ctx}/>
  </main>;
}

export function ExampleControls({ chapter, ctx }: { chapter: ChapterIrV3; ctx: RenderCtx }) {
  return <div className="tx-example-controls">
    <select {...uiAttr(ctx.i18n,'aria-label','outline')} defaultValue="">
      <option value="" {...uiAttr(ctx.i18n,'text',l=>l.tUi('outline')+' · '+l.tUi('samples').replace('{n}',String(chapter.sections.length)))} />
      {chapter.sections.map(sec => <option key={sec.id} value={sec.id}>{sec.title}</option>)}
    </select>
    <label><input type="checkbox"/>{ui(ctx.i18n,'resultOnly')}</label>
  </div>;
}

export function ExampleBlocks({ blocks, ctx }: { blocks: BlockIrV3[]; ctx: RenderCtx }) {
  if (sampleSource(blocks) === undefined) return <RenderBlocks blocks={blocks} ctx={ctx}/>;
  return <div className="tx-sample">
    <div className="tx-source">
      <div className="tx-sample-label"><CodeXml size={16}/>{ui(ctx.i18n,'source')}</div>
      <RenderBlocks blocks={blocks.slice(0,1)} ctx={ctx}/>
    </div>
    <div className="tx-result">
      <div className="tx-sample-label"><Eye size={16}/>{ui(ctx.i18n,'result')}</div>
      <div><RenderBlocks blocks={blocks.slice(1)} ctx={ctx}/></div>
    </div>
  </div>;
}
