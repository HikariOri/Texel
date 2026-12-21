import { bundledLanguages, codeToHtml } from 'shiki';
import type { BlockIrV3, ResolvedTexelConfig, SiteIrV3 } from '../types.js';

export type HighlightMap = Map<string, string>;

export function codeKey(language: string | null | undefined, code: string): string {
  return `${(language ?? '').trim().toLowerCase()}\0${code}`;
}

/**
 * Pre-highlight every fenced/notebook code block in `siteIr` using Shiki dual-theme CSS variables
 * (`--shiki-light` / `--shiki-dark`). Zero client-side syntax-highlighting JS is emitted.
 */
export async function prepareCodeHighlights(
  siteIr: SiteIrV3,
  config: ResolvedTexelConfig,
): Promise<HighlightMap> {
  const unique = new Map<string, { lang: string; code: string }>();

  const collectBlocks = (blocks: BlockIrV3[]) => {
    for (const b of blocks) {
      if (b.kind === 'code') {
        const lang = (b.language ?? '').trim().toLowerCase();
        if (lang && lang in bundledLanguages) {
          const k = codeKey(lang, b.code);
          if (!unique.has(k)) unique.set(k, { lang, code: b.code });
        }
      } else if (b.kind === 'environment' || b.kind === 'callout' || b.kind === 'quote' || b.kind === 'footnote') {
        collectBlocks(b.body);
      } else if (b.kind === 'list') {
        for (const it of b.items) collectBlocks(it.blocks);
      } else if (b.kind === 'tabs') {
        for (const it of b.items) collectBlocks(it.blocks);
      }
    }
  };

  for (const w of siteIr.works) {
    if (w.kind === 'book') {
      collectBlocks(w.intro_blocks);
      for (const p of w.parts) {
        collectBlocks(p.intro_blocks);
        for (const c of p.chapters) {
          collectBlocks(c.intro_blocks);
          for (const s of c.sections) collectBlocks(s.blocks);
        }
      }
      for (const c of w.chapters) {
        collectBlocks(c.intro_blocks);
        for (const s of c.sections) collectBlocks(s.blocks);
      }
      for (const c of w.appendices) {
        collectBlocks(c.intro_blocks);
        for (const s of c.sections) collectBlocks(s.blocks);
      }
    } else {
      collectBlocks(w.blocks);
    }
  }
  if (siteIr.about) collectBlocks(siteIr.about.blocks);

  const map: HighlightMap = new Map();
  const lightTheme = config.reader.code.theme.light;
  const darkTheme = config.reader.code.theme.dark;

  await Promise.all(
    Array.from(unique.entries()).map(async ([k, item]) => {
      try {
        const html = await codeToHtml(item.code, {
          lang: item.lang,
          themes: { light: lightTheme, dark: darkTheme },
          defaultColor: false,
        });
        map.set(k, html);
      } catch {
        // Fallback to plain escaped <pre><code> in React component.
      }
    }),
  );

  return map;
}
