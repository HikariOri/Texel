import React from 'react';
import type { BlockIrV3, InlineIrV3 } from '../types.js';

// Only literal markup tokens from the parser can introduce elements. No attribute
// is copied to the output, and escaped prose is never reparsed as markup.
const tags = ['mark','kbd','sup','sub','u'] as const;
type Tag = typeof tags[number];
export function safeInlines(nodes: InlineIrV3[], render: (item: InlineIrV3, index: number)=>React.ReactNode) {
  const root: React.ReactNode[] = [];
  let current = root;
  const stack: { parent: React.ReactNode[]; tag: Tag; text: string; index: number }[] = [];
  nodes.forEach((item,index)=>{
    if (item.kind !== 'markup') {
      current.push(render(item,index));
      return;
    }
    const text = item.value;
    const token = text.toLowerCase();
    const tag = tags.find(t=>token === '<'+t+'>');
    const last = stack.at(-1);
    if (tag && stack.length < 32) {
      stack.push({parent:current, tag, text, index});
      current = [];
    } else if (last && token === '</'+last.tag+'>') {
      stack.pop();
      last.parent.push(React.createElement(last.tag,{key:last.index},current));
      current = last.parent;
    } else if (/^<br\s*\/?>$/i.test(text)) {
      current.push(<br key={index}/>);
    } else {
      current.push(text);
    }
  });
  while (stack.length) {
    const last = stack.pop()!;
    last.parent.push(last.text, current);
    current = last.parent;
  }
  return root;
}

function token(block: BlockIrV3) {
  if (block.kind === 'paragraph' && block.inlines.length === 1 && block.inlines[0].kind === 'markup') {
    return block.inlines[0].value.trim();
  }
  return '';
}

// A disclosure must have one plain-text summary. Markdown blocks between
// separate opening and closing tokens still use the normal block renderer.
export function disclosures(blocks: BlockIrV3[], render: (block: BlockIrV3, i:number)=>React.ReactNode) {
  const out: React.ReactNode[] = [];
  for (let i=0; i<blocks.length; i++) {
    const match = /^<details( open)?>\s*<summary>([^<>]+)<\/summary>\s*([\s\S]*)$/i.exec(token(blocks[i]));
    if (match) {
      const raw = match[3];
      const closed = /<\/details>$/i.test(raw);
      let end = i;
      if (!closed && !raw) {
        while (++end < blocks.length && !/^<\/?details\b/i.test(token(blocks[end]))) { /* find boundary */ }
      }
      if (closed || (end > i && end < blocks.length && /^<\/details>$/i.test(token(blocks[end])))) {
        out.push(<details key={i} open={!!match[1]} className="tx-disclosure">
          <summary>{match[2]}</summary>
          {closed ? <p>{raw.slice(0,-10).trim()}</p> : blocks.slice(i+1,end).map(render)}
        </details>);
        i = end;
        continue;
      }
    }
    out.push(render(blocks[i],i));
  }
  return out;
}
