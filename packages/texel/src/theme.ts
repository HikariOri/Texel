import type { ReactNode } from 'react';
import type { BlockIrV3, InlineIrV3, ResolvedTexelConfig, SiteIrV3, ThemeConfig } from './types.js';
import type { I18nContext } from './i18n.js';

export type ThemeSlot = 'layout' | 'home' | 'post' | 'chapter' | 'graph' | 'footer';

interface ThemeContext {
  children: ReactNode;
  site: Readonly<ResolvedTexelConfig['site']>;
  locale: string;
  t: I18nContext['tUi'];
  pagePath: string;
  href: (path: string, anchor?: string) => string;
}

export interface LayoutProps extends ThemeContext {
  siteIr: Readonly<SiteIrV3>;
  slot: ThemeSlot;
}

export interface BlockProps<K extends BlockIrV3['kind'] = BlockIrV3['kind']> extends ThemeContext {
  block: Extract<BlockIrV3, {kind: K}>;
  renderBlocks: (blocks: BlockIrV3[]) => ReactNode;
  renderInlines: (inlines: InlineIrV3[]) => ReactNode;
}

export interface ThemeExtension {
  apiVersion?: 1;
  id?: string;
  css?: string;
  presetCss?: string;
  darkTokens?: Record<string, string>;
  slots?: Partial<Record<ThemeSlot, (props: LayoutProps) => ReactNode>>;
  components?: { [K in BlockIrV3['kind']]?: (props: BlockProps<K>) => ReactNode };
}

export type ThemeDefinition = ThemeConfig & { apiVersion: 1; id: string };

export function defineTheme(theme: ThemeDefinition): ThemeDefinition {
  return theme;
}

const slots = ['layout', 'home', 'post', 'chapter', 'graph', 'footer'] satisfies ThemeSlot[];
const kinds: Record<BlockIrV3['kind'], true> = {
  paragraph:true, heading:true, environment:true, callout:true, tabs:true, equation:true,
  table:true, figure:true, figure_group:true, code:true, output:true, list:true, quote:true,
  footnote:true, bibliography_slot:true, thematic_break:true,
};

export function validateTheme(theme: ThemeConfig, fail: (field: string) => never) {
  const colors = theme.categoryColors;
  if (colors !== undefined) {
    if (!colors || typeof colors !== 'object' || Array.isArray(colors)) fail('theme.categoryColors');
    const seen = new Set<string>();
    for (const [name,color] of Object.entries(colors)) {
      const key = name.normalize('NFC').trim();
      if (!key || seen.has(key) || typeof color !== 'string' || !/^#[0-9a-f]{6}$/i.test(color)) fail('theme.categoryColors');
      seen.add(key);
    }
  }
  const {apiVersion, id, css, presetCss, slots: layouts, components} = theme;
  if ([apiVersion,id,css,presetCss,layouts,components].some(x => x !== undefined)) {
    if (apiVersion !== 1) fail('theme.apiVersion');
    if (typeof id !== 'string' || !/^[a-z0-9]+(?:-[a-z0-9]+)*$/.test(id)) fail('theme.id');
  }
  if (presetCss !== undefined && !theme.preset) fail('theme.preset');
  for (const [name, value] of Object.entries({css,presetCss})) {
    if (value !== undefined && (typeof value !== 'string' || /@import\b|url\s*\(|<\/style/i.test(value))) fail('theme.'+name);
  }
  for (const [name, map] of Object.entries({tokens:theme.tokens, darkTokens:theme.darkTokens})) {
    if (map === undefined) continue;
    if (!map || typeof map !== 'object' || Array.isArray(map)) fail('theme.'+name);
    for (const [key, value] of Object.entries(map)) {
      if (!/^(?:--)?[a-zA-Z0-9][\w-]*$/.test(key) || typeof value !== 'string' || /[;<>{}]|url\s*\(|\/\*/i.test(value)) fail('theme.'+name);
    }
  }
  for (const [name, map, keys] of [['slots',layouts,slots], ['components',components,Object.keys(kinds)]] as const) {
    if (map === undefined) continue;
    if (!map || typeof map !== 'object' || Array.isArray(map)) fail('theme.'+name);
    for (const [key, value] of Object.entries(map)) {
      if (!(keys as string[]).includes(key) || typeof value !== 'function') fail('theme.'+name);
    }
  }
}
