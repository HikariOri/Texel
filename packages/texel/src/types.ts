import type { Selection, ThemeSet } from './theme-api.js';
import type { ResolvedGitHubOptions } from './themes/github.js';
import type { ResolvedFolioOptions } from './themes/folio.js';
import type { ActiveTheme } from './theme-resolver.js';
/**
 * Pure-data IR v3 and Texel v2 configuration types (`docs/spec/IR_SPEC.md`, `CONFIG_SPEC.md`).
 */

import type { ThemeExtension } from './theme.js';

export const IR_V3_SCHEMA_VERSION = 3 as const;

export type MathRenderer = 'mathjax' | 'katex';
export type MathFont = 'newcm' | 'tex';
export type ColorScheme = 'system' | 'light' | 'dark';
export type PreviewSourceMode = 'auto' | 'always' | 'never';
export type BibliographyScope = 'book' | 'chapter';
export type PartNumberStyle = 'roman' | 'arabic';
export type ChapterNumberMode = 'global';
export type CounterScope = 'book' | 'part' | 'chapter' | 'section';
export type Severity = 'error' | 'warning';
export type CompilerMode = 'strict' | 'loose';

export interface CompilerConfig {
  mode?: CompilerMode;
}

export interface ProfileLink {
  label: string;
  url: string;
}

export interface SiteProfileConfig {
  name: string;
  bio?: string;
  avatar?: string;
  links?: ProfileLink[];
  location?: string;
  avatarShape?: 'circle' | 'rounded' | 'square';
  stats?: boolean;
  social?: Array<{name: string; icon?: string} & (
    {url: string; qrcode?: never} | {qrcode: string; url?: never}
  )>;
}

export interface NavItem {
  label: string;
  href: string;
}

export type BlogLicense = 'CC-BY-4.0' | 'CC-BY-SA-4.0' | 'CC-BY-ND-4.0' | 'CC-BY-NC-4.0' | 'CC-BY-NC-SA-4.0' | 'CC-BY-NC-ND-4.0';

export interface SiteConfig {
  title?: string;
  subtitle?: string;
  base?: string;
  output?: string;
  logo?: string;
  favicon?: string;
  banner?: string;
  profile?: SiteProfileConfig;
  description?: string;
  url?: string;
  license?: BlogLicense;
  nav?: 'auto' | NavItem[];
  footer?: string;
}

export interface LocaleDictionaryOverride {
  ui?: Record<string, string>;
  env?: Record<string, string>;
  kind?: Record<string, string>;
  callout?: Record<string, string>;
  templates?: {
    part?: string;
    chapter?: string;
    appendix?: string;
    section?: string;
  };
  diagnostics?: Record<string, string>;
}

export interface I18nConfig {
  defaultLocale?: string;
  locales?: Record<string, LocaleDictionaryOverride>;
}

export const themePresets = {
  folio: 'Folio', atlas: 'Atlas', kami: 'Kami', codex: 'Codex',
  bloom: 'Bloom', frost: 'Frost', riso: 'Riso', gazette: 'Gazette', claude: 'Claude',
  github: 'GitHub',
  source: 'Source',
  next: 'NexT', butterfly: 'Butterfly', '3-hexo': '3-hexo', icarus: 'Icarus',
  fluid: 'Fluid', cactus: 'Cactus', material: 'Material',
} as const;
export type ThemePreset = keyof typeof themePresets;

export interface MathConfig {
  renderer?: MathRenderer;
  font?: MathFont;
  strict?: boolean;
  macros?: Record<string, string>;
}

export interface CounterConfig {
  scope: CounterScope;
  format: string;
  members: string[];
}

export interface NumberingConfig {
  part?: PartNumberStyle;
  chapter?: ChapterNumberMode;
  counters?: Record<string, CounterConfig>;
}

export interface CustomAttrConfig {
  type: 'string' | 'bool' | 'int';
  required?: boolean;
}

export interface EnvironmentSpecConfig {
  numbered?: boolean;
  counter?: string;
  attributes?: Record<string, CustomAttrConfig>;
}

export interface BibliographyConfig {
  sources?: string[];
  style?: string;
  locale?: string;
  scope?: BibliographyScope;
}

export interface NotebookConfig {
  python?: string;
  kernelName?: string;
  timeoutSec?: number;
  totalTimeoutSec?: number;
  echo?: boolean;
  output?: boolean;
  eval?: boolean;
  warning?: boolean;
  cache?: boolean;
  maxConcurrency?: number;
}

export interface GraphConfig {
  enabled?: boolean;
  maxLocalNodes?: number;
}

export interface OfficialThemePackage<Id extends ThemePreset = ThemePreset> {
  readonly id: Id;
  readonly stylesheet: URL;
  readonly css: string;
}

/**
 * User-authored `texel.config.ts` configuration shape.
 */
export interface TexelUserConfig {
  site?: SiteConfig;
  compiler?: CompilerConfig;
  exampleBook?: string;
  previewSource?: PreviewSourceMode;
  previewIds?: boolean;
  showRelations?: boolean;
  i18n?: I18nConfig;
  theme?: ThemePreset | Selection<string> | OfficialThemePackage | ThemeSet;
  math?: MathConfig;
  numbering?: NumberingConfig;
  environments?: Record<string, EnvironmentSpecConfig>;
  bibliography?: BibliographyConfig;
  notebook?: NotebookConfig;
  graph?: GraphConfig;
  includeDrafts?: boolean;
}

/**
 * Fully normalized configuration with all defaults applied.
 */
export interface ResolvedTexelConfig {
  site: {
    title: string;
    subtitle?: string;
    base: string;
    output: string;
    logo?: string;
    favicon?: string;
    banner?: string;
    profile?: SiteProfileConfig;
    description?: string;
    url?: string;
    license?: BlogLicense;
    nav: 'auto' | NavItem[];
    footer?: string;
  };
  compiler: {
    mode: CompilerMode;
  };
  exampleBook?: string;
  previewSource: PreviewSourceMode;
  previewIds: boolean;
  showRelations: boolean;
  i18n: {
    defaultLocale: string;
    locales: Record<string, LocaleDictionaryOverride>;
  };
  theme: {
    preset: string;
    switcher: boolean;
    choices: Record<string,string>;
    github?: ResolvedGitHubOptions;
    folio?: ResolvedFolioOptions;
    extensions: ActiveTheme[];
    colorScheme: ColorScheme;
    fontFamily: 'sans' | 'serif';
    code: {
      theme: { light: string; dark: string };
      lineNumbers: boolean;
    };
    slots?: ThemeExtension['slots'];
    components?: ThemeExtension['components'];
  };
  math: {
    renderer: MathRenderer;
    font: MathFont;
    strict: boolean;
    macros: Record<string, string>;
  };
  numbering: NumberingConfig;
  environments: Record<string, EnvironmentSpecConfig>;
  bibliography: {
    sources: string[];
    style?: string;
    locale?: string;
    scope: BibliographyScope;
  };
  notebook: {
    python: string;
    kernelName: string;
    timeoutSec: number;
    totalTimeoutSec: number;
    echo: boolean;
    output: boolean;
    eval: boolean;
    warning: boolean;
    cache: boolean;
    maxConcurrency?: number;
  };
  graph: {
    enabled: boolean;
    maxLocalNodes: number;
  };
  includeDrafts: boolean;
}

/**
 * Compiler-only JSON payload sent to `texel-engine --config-stdin`.
 */
export interface EngineConfigPayload {
  compiler: {
    mode: CompilerMode;
  };
  math: {
    strict: boolean;
    macros: Record<string, string>;
  };
  numbering?: {
    part?: string;
    chapter?: string;
    counters?: Record<string, CounterConfig>;
  };
  environments: Record<
    string,
    {
      numbered: boolean;
      counter?: string;
      attributes?: Record<string, CustomAttrConfig>;
    }
  >;
  bibliography: {
    sources: string[];
    style?: string;
    locale?: string;
    scope: BibliographyScope;
  };
  notebook: {
    python: string;
    kernel_name: string;
    timeout_sec: number;
    total_timeout_sec: number;
    echo: boolean;
    output: boolean;
    eval: boolean;
    warning: boolean;
    cache: boolean;
    max_concurrency?: number;
  };
  graph: {
    max_local_nodes: number;
  };
  include_drafts: boolean;
}

// ---------------------------------------------------------------------------
// IR v3 types mirrored from `crates/core/src/ir_v3.rs`
// ---------------------------------------------------------------------------

export interface SourcePos {
  line: number;
  column: number;
}

export interface SourceSpan {
  source: string;
  start: number;
  end: number;
  cell?: string | null;
}

export interface SourceLocationV3 {
  file: string;
  start: number;
  end: number;
  position?: SourcePos | null;
  cell?: string | null;
}

export interface RelatedLocationV3 {
  key: string;
  params?: Record<string, string>;
  fallback_message: string;
  location: SourceLocationV3;
}

export interface EngineDiagnosticV3 {
  code: string;
  severity: Severity;
  key: string;
  params?: Record<string, string>;
  fallback_message: string;
  primary?: SourceLocationV3 | null;
  related?: RelatedLocationV3[];
}

export interface DiagnosticsReportV3 {
  schema_version: number;
  diagnostics: EngineDiagnosticV3[];
}

export interface StyledSpanV3 {
  text: string;
  italic?: boolean;
  bold?: boolean;
  small_caps?: boolean;
  superscript?: boolean;
  subscript?: boolean;
  href?: string | null;
}

export interface BibliographyEntryV3 {
  key: string;
  anchor: string;
  plain_text: string;
  spans: StyledSpanV3[];
}

export interface GraphGroupV3 {
  part?: string | null;
  chapter?: string | null;
}

export interface GraphNodeV3 {
  id: string;
  work_id: string;
  page_id: string;
  anchor: string;
  kind: string;
  title?: string | null;
  number?: string | null;
  group: GraphGroupV3;
  in_degree: number;
  out_degree: number;
}

export interface GraphEdgeV3 {
  from: string;
  to: string;
  kind: string;
  count: number;
}

export interface BacklinkItemV3 {
  source_id: string;
  work_id: string;
  page_id: string;
  anchor: string;
  source_title?: string | null;
  excerpt?: unknown[];
}

export interface GraphV3 {
  schema_version: number;
  max_local_nodes: number;
  nodes: GraphNodeV3[];
  edges: GraphEdgeV3[];
  backlinks: Record<string, BacklinkItemV3[]>;
}

export interface SearchItemV3 {
  id: string;
  work_id: string;
  page_id: string;
  anchor: string;
  kind: string;
  number?: string | null;
  title: string;
  text: string;
  context?: string | null;
  tags?: string[];
}

export interface SearchIndexV3 {
  schema_version: number;
  items: SearchItemV3[];
}

export interface AssetManifestEntryV3 {
  id: string;
  path: string;
  sha256: string;
  ext: string;
  mime: string;
  bytes: number;
}

export interface AssetsManifestV3 {
  schema_version: number;
  assets: Record<string, AssetManifestEntryV3>;
}

// ---------------------------------------------------------------------------
// Complete SiteIrV3 / BlockIrV3 / InlineIrV3 structures
// ---------------------------------------------------------------------------

export interface WorkMetaV3 {
  title: string;
  title_inlines?: InlineIrV3[] | null;
  subtitle?: string | null;
  author?: string | null;
  lang?: string | null;
  date?: string | null;
  updated?: string | null;
  tags: string[];
  summary?: string | null;
  cover_asset_id?: string | null;
  draft: boolean;
}

export interface TocItemV3 {
  anchor: string;
  level: number;
  number?: string | null;
  title: string;
  title_inlines?: InlineIrV3[] | null;
}

export interface TagTargetV3 {
  kind: string;
  work_id: string;
  page_id: string;
  title: string;
  book_title?: string | null;
  date?: string | null;
}

export interface TagIndexEntryV3 {
  tag: string;
  slug: string;
  targets: TagTargetV3[];
}

export interface SymbolEntryV3 {
  id: string;
  work_id: string;
  local_id: string;
  page_id: string;
  anchor: string;
  kind: string;
  title?: string | null;
  number?: string | null;
}

export interface PreviewIrV3 {
  id: string;
  kind: string;
  number?: string | null;
  title?: string | null;
  work_id: string;
  page_id: string;
  anchor: string;
  blocks: BlockIrV3[];
}

export type AttrValueV3 = string | boolean | number;

export interface RelationEdgeV3 {
  kind: string;
  target: string;
}

export interface BlockMetaV3 {
  key: string;
  id?: string | null;
  anchor: string;
  number?: string | null;
  numbered: boolean;
  title?: InlineIrV3[] | null;
  span: SourceSpan;
  attrs?: Record<string, AttrValueV3>;
  relations?: RelationEdgeV3[];
}

export interface RemoteEmbedV3 {
  kind: 'remote';
  provider: 'sketchfab' | 'desmos' | 'desmos3d' | 'youtube';
  id: string;
}

export interface VideoEmbedV3 {
  kind: 'video';
  poster_asset_id?: string | null;
}

export interface SubFigureV3 {
  meta: BlockMetaV3;
  asset_id: string;
  alt: string;
  caption: InlineIrV3[];
}

export interface ListItemV3 {
  checked?: boolean | null;
  blocks: BlockIrV3[];
}

export interface TabItemV3 {
  key?: string | null;
  title: InlineIrV3[];
  blocks: BlockIrV3[];
}

export type SanitizedOutputV3 =
  | { kind: 'text'; stream: string; text: string }
  | { kind: 'asset_image'; asset_id: string; mime: string }
  | { kind: 'sanitized_html'; html: string };

export type Alignment = 'none' | 'left' | 'center' | 'right';

export type BlockIrV3 =
  | { kind: 'paragraph'; inlines: InlineIrV3[] }
  | { kind: 'heading'; meta: BlockMetaV3; level: number; inlines: InlineIrV3[] }
  | { kind: 'environment'; meta: BlockMetaV3; env: string; body: BlockIrV3[] }
  | {
      kind: 'callout';
      meta: BlockMetaV3;
      callout_kind: string;
      fold: 'none' | 'open' | 'closed';
      title: InlineIrV3[];
      body: BlockIrV3[];
    }
  | {
      kind: 'tabs';
      meta: BlockMetaV3;
      sync?: string | null;
      default_index: number;
      items: TabItemV3[];
    }
  | { kind: 'equation'; meta: BlockMetaV3; tex: string }
  | {
      kind: 'table';
      meta: BlockMetaV3;
      caption: InlineIrV3[];
      alignments: Alignment[];
      header: InlineIrV3[][];
      rows: InlineIrV3[][][];
    }
  | {
      kind: 'figure';
      meta: BlockMetaV3;
      asset_id?: string;
      alt: string;
      caption: InlineIrV3[];
      embed?: VideoEmbedV3 | RemoteEmbedV3 | null;
    }
  | {
      kind: 'figure_group';
      meta: BlockMetaV3;
      caption: InlineIrV3[];
      columns: string;
      areas?: string[][] | null;
      gap_px?: number | null;
      figures: SubFigureV3[];
    }
  | { kind: 'code'; meta: BlockMetaV3; language?: string | null; code: string; from_notebook: boolean }
  | { kind: 'output'; meta: BlockMetaV3; outputs: SanitizedOutputV3[] }
  | { kind: 'list'; ordered: boolean; start: number; items: ListItemV3[] }
  | { kind: 'quote'; body: BlockIrV3[] }
  | { kind: 'footnote'; id: string; body: BlockIrV3[] }
  | { kind: 'bibliography_slot' }
  | { kind: 'thematic_break' };

export interface ResolvedRefItemV3 {
  target_id: string;
  target_work: string;
  target_page: string;
  target_anchor: string;
  target_kind: string;
  number?: string | null;
  title?: string | null;
  availability: 'linked' | 'preview_only' | 'unresolved';
}

export type InlineIrV3 =
  | { kind: 'markup'; value: string }
  | { kind: 'text'; value: string }
  | { kind: 'emphasis'; children: InlineIrV3[] }
  | { kind: 'strong'; children: InlineIrV3[] }
  | { kind: 'strikethrough'; children: InlineIrV3[] }
  | { kind: 'code'; value: string }
  | { kind: 'math'; tex: string; span: SourceSpan }
  | { kind: 'soft_break' }
  | { kind: 'hard_break' }
  | { kind: 'link'; href: string; external: boolean; title?: string | null; children: InlineIrV3[] }
  | { kind: 'inline_image'; asset_id: string; alt: string }
  | { kind: 'footnote_ref'; id: string }
  | { kind: 'ref'; items: ResolvedRefItemV3[]; format: string; custom_text?: string | null }
  | { kind: 'citation'; keys: string[]; anchors: string[]; rendered: StyledSpanV3[];
      locators?: ({kind: 'page' | 'chapter'; value: string} | null)[] };

export interface SectionIrV3 {
  id: string;
  title: string;
  title_inlines?: InlineIrV3[] | null;
  number?: string | null;
  level: number;
  blocks: BlockIrV3[];
}

export interface ChapterIrV3 {
  id: string;
  slug: string;
  title: string;
  title_inlines?: InlineIrV3[] | null;
  number?: string | null;
  source: string;
  source_kind: 'markdown' | 'notebook';
  tags: string[];
  summary?: string | null;
  word_count: number;
  reading_minutes: number;
  intro_blocks: BlockIrV3[];
  sections: SectionIrV3[];
  toc: TocItemV3[];
  bibliography: BibliographyEntryV3[];
}

export interface PartIrV3 {
  id: string;
  slug: string;
  title: string;
  title_inlines?: InlineIrV3[] | null;
  number?: string | null;
  intro_blocks: BlockIrV3[];
  chapters: ChapterIrV3[];
}

export interface BookWorkIrV3 {
  kind: 'book';
  id: string;
  slug: string;
  meta: WorkMetaV3;
  word_count: number;
  reading_minutes: number;
  intro_blocks: BlockIrV3[];
  has_parts: boolean;
  parts: PartIrV3[];
  chapters: ChapterIrV3[];
  appendices: ChapterIrV3[];
  bibliography: BibliographyEntryV3[];
}

export interface BlogWorkIrV3 {
  options: {
    categories: string[];
    series: string | null;
    series_order: number | null;
    pinned: boolean;
    show_toc: boolean;
    comments: boolean | null;
  };
  kind: 'blog';
  id: string;
  slug: string;
  meta: WorkMetaV3;
  source: string;
  word_count: number;
  reading_minutes: number;
  toc: TocItemV3[];
  blocks: BlockIrV3[];
  bibliography: BibliographyEntryV3[];
}

export type WorkIrV3 = BookWorkIrV3 | BlogWorkIrV3;

export interface AboutIrV3 {
  title?: string | null;
  title_inlines?: InlineIrV3[] | null;
  source: string;
  word_count: number;
  reading_minutes: number;
  toc: TocItemV3[];
  blocks: BlockIrV3[];
  bibliography: BibliographyEntryV3[];
}

export interface SiteIrV3 {
  schema_version: number;
  engine_version: string;
  config_hash: string;
  works: WorkIrV3[];
  about?: AboutIrV3 | null;
  tags: TagIndexEntryV3[];
  symbols: Record<string, SymbolEntryV3>;
  backlinks: Record<string, BacklinkItemV3[]>;
  previews: Record<string, PreviewIrV3>;
}
