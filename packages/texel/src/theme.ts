import type { ReactNode } from 'react';
import type { BlockIrV3, InlineIrV3, ResolvedTexelConfig, SiteIrV3 } from './types.js';
import type { LayoutPlan } from './theme-api.js';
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
  tokens?: Record<string, string>;
  darkTokens?: Record<string, string>;
  slots?: Partial<Record<ThemeSlot, (props: LayoutProps) => ReactNode>>;
  components?: { [K in BlockIrV3['kind']]?: (props: BlockProps<K>) => ReactNode };
}

const slots = ['layout', 'home', 'post', 'chapter', 'graph', 'footer'] satisfies ThemeSlot[];
const kinds: Record<BlockIrV3['kind'], true> = {
  paragraph:true, heading:true, environment:true, callout:true, tabs:true, equation:true,
  table:true, figure:true, figure_group:true, code:true, output:true, list:true, quote:true,
  footnote:true, bibliography_slot:true, thematic_break:true,
};

export function validatePlan(plan: LayoutPlan, fail: (field: string) => never) {
  for (const [name, map] of Object.entries({tokens:plan.tokens, darkTokens:plan.darkTokens})) {
    if (map === undefined) continue;
    if (!map || typeof map !== 'object' || Array.isArray(map)) fail(name);
    for (const [key, value] of Object.entries(map)) {
      if (!/^(?:--)?[a-zA-Z0-9][\w-]*$/.test(key) || typeof value !== 'string' || /[;<>{}]|url\s*\(|\/\*/i.test(value)) fail(name);
    }
  }
  if (plan.colorScheme !== undefined && !['system','light','dark'].includes(plan.colorScheme)) {
    fail('colorScheme');
  }
  if (plan.code !== undefined) {
    if (!plan.code || typeof plan.code !== 'object' || Array.isArray(plan.code)) fail('code');
    for (const key of Object.keys(plan.code)) {
      if (!['theme','lineNumbers'].includes(key)) fail('code.'+key);
    }
    if (plan.code.lineNumbers !== undefined && typeof plan.code.lineNumbers !== 'boolean') fail('code.lineNumbers');
    if (plan.code.theme !== undefined) {
      if (!plan.code.theme || typeof plan.code.theme !== 'object' || Array.isArray(plan.code.theme)) fail('code.theme');
      for (const [key, value] of Object.entries(plan.code.theme)) {
        if (!['light','dark'].includes(key) || typeof value !== 'string' || !value.trim()) fail('code.theme.'+key);
      }
    }
  }
  for (const [name, map, keys] of [['slots',plan.slots,slots], ['components',plan.components,Object.keys(kinds)]] as const) {
    if (map === undefined) continue;
    if (!map || typeof map !== 'object' || Array.isArray(map)) fail(name);
    for (const [key, value] of Object.entries(map)) {
      if (!(keys as string[]).includes(key) || typeof value !== 'function') fail(name);
    }
  }
}
