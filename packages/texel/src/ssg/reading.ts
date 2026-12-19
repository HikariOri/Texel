import type { BlockIrV3, InlineIrV3, PreviewIrV3, SiteIrV3 } from '../types.js';

type Note = { id: string; body: BlockIrV3[]; number: number; returns: string[] };

export function collectFootnotes(blocks: BlockIrV3[]) {
  const notes = new Map<string, Note>();
  const refs: Extract<InlineIrV3,{kind:'footnote_ref'}>[] = [];
  const positions = new WeakMap<InlineIrV3, { number: number; anchor: string }>();
  function visit(node: unknown): void {
    if (!node || typeof node !== 'object') return;
    if ('kind' in node && node.kind === 'footnote') {
      const {id,body} = node as Extract<BlockIrV3,{kind:'footnote'}>;
      notes.set(id, {id,body,number:0,returns:[]});
    } else if ('kind' in node && node.kind === 'footnote_ref') {
      refs.push(node as typeof refs[number]);
    }
    Object.values(node).forEach(visit);
  }
  visit(blocks);
  let count = 0;
  for (const ref of refs) {
    const note = notes.get(ref.id);
    if (!note) continue;
    if (!note.number) note.number = ++count;
    const anchor = `fnref-${note.number}-${note.returns.length+1}`;
    note.returns.push(anchor);
    positions.set(ref, {number:note.number, anchor});
  }
  for (const note of notes.values()) if (!note.number) note.number = ++count;
  return { positions, notes: [...notes.values()].sort((a,b)=>a.number-b.number) };
}

// Reuse compiled blocks for previews, including sections and children of a figure group.
export function readerIndex(site: SiteIrV3, exampleBook?: string) {
  const previews = new Map(Object.entries(site.previews));
  const titles = new Map<string,string>();
  const works = new Map(site.works.map(w=>[w.id,w.meta.title]));
  for (const work of site.works) {
    if (work.kind !== 'book') {
      addChildren({work_id:work.id,page_id:'blog'},work.blocks);
      continue;
    }
    addChildren({work_id:work.id,page_id:'index'},work.intro_blocks);
    for (const part of work.parts) addChildren({work_id:work.id,page_id:part.id},part.intro_blocks);
    const chapters = [...work.chapters, ...work.parts.flatMap(p=>p.chapters), ...work.appendices];
    for (const chapter of chapters) {
      const page = {work_id: work.id, page_id: chapter.id};
      addChildren(page,chapter.intro_blocks);
      const key = work.id+'::'+chapter.id;
      titles.set(key,chapter.title);
      const excerpt = (blocks: BlockIrV3[]) => {
        const skip = work.slug === exampleBook && blocks[0]?.kind === 'code' && blocks[0].language === 'markdown' ? 1 : 0;
        return blocks.slice(skip,skip+2);
      };
      previews.set(key,{...page,id:key,anchor:chapter.id,kind:'chapter',title:chapter.title,number:chapter.number,
        blocks:excerpt(chapter.intro_blocks.length ? chapter.intro_blocks : chapter.sections[0]?.blocks ?? [])});
      for (const section of chapter.sections) {
        addChildren(page,section.blocks);
        const id = work.id+'::'+section.id;
        previews.set(id,{...page,id,anchor:section.id,kind:'section',title:section.title,
          number:section.number,blocks:excerpt(section.blocks)});
      }
    }
  }
  function addChildren(parent: Pick<PreviewIrV3,'work_id'|'page_id'>, blocks: BlockIrV3[]) {
    for (const block of blocks) {
      if (block.kind === 'figure_group') for (const sub of block.figures) {
        if (!sub.meta.id) continue;
        const id = parent.work_id+'::'+sub.meta.id;
        previews.set(id,{id,work_id:parent.work_id,page_id:parent.page_id,anchor:sub.meta.anchor,
          title:sub.alt,kind:'figure',number:sub.meta.number,blocks:[{...sub,kind:'figure'}]});
      }
      if ('body' in block) addChildren(parent,block.body);
      if (block.kind === 'tabs' || block.kind === 'list') for (const item of block.items) addChildren(parent,item.blocks);
    }
  }
  if (site.about) addChildren({work_id:'about',page_id:'about'},site.about.blocks);
  return { previews, titles, works };
}
