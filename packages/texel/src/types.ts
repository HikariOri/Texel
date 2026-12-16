/**
 * Pure-data IR v3 and Texel v2 configuration types (`docs/spec/IR_SPEC.md`, `CONFIG_SPEC.md`).
 */

export const IR_V3_SCHEMA_VERSION = 3 as const;

export type TableStyle = 'three-line' | 'normal';
export type MathRenderer = 'mathjax' | 'katex';
export type MathMode = 'static' | 'dynamic';
export type MathFont = 'newcm' | 'tex';
export type ColorScheme = 'system' | 'light' | 'dark';
export type FontFamily = 'sans' | 'serif';
export type BibliographyScope = 'book' | 'chapter';
export type PartNumberStyle = 'roman' | 'arabic' | 'none';
export type ChapterNumberMode = 'global' | 'part';
export type CounterScope = 'book' | 'part' | 'chapter' | 'section';
export type Severity = 'error' | 'warning';

export interface ProfileLink {
  label: string;
  url: string;
}

export interface SiteProfileConfig {
  name: string;
  bio?: string;
  avatar?: string;
  links?: ProfileLink[];
}

export interface NavItem {
  label: string;
  href: string;
}

export interface SiteConfig {
  title?: string;
  subtitle?: string;
  base?: string;
  output?: string;
  logo?: string;
  banner?: string;
  profile?: SiteProfileConfig;
  nav?: 'auto' | NavItem[];
  footer?: string;
}

export interface LocaleDictionaryOverride {
  ui?: Record<string, string>;
  env?: Record<string, string>;
  kind?: Record<string, string>;
  callout?: Record<string, string>;
  diagnostics?: Record<string, string>;
}

export interface I18nConfig {
  defaultLocale?: string;
  locales?: Record<string, LocaleDictionaryOverride>;
}

export interface ThemeConfig {
  colorScheme?: ColorScheme;
  fontFamily?: FontFamily;
  table?: {
    style?: TableStyle;
  };
  code?: {
    theme?: {
      light?: string;
      dark?: string;
    };
    lineNumbers?: boolean;
  };
  tokens?: Record<string, string>;
}

export interface MathConfig {
  renderer?: MathRenderer;
  mode?: MathMode;
  font?: MathFont;
  strict?: boolean;
  macros?: Record<string, string>;
}

export interface CounterConfig {
  scope?: CounterScope;
  format?: string;
  members?: string[];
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
}

export interface GraphConfig {
  maxLocalNodes?: number;
}

/**
 * User-authored `texel.config.ts` configuration shape.
 */
export interface TexelUserConfig {
  site?: SiteConfig;
  i18n?: I18nConfig;
  theme?: ThemeConfig;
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
    banner?: string;
    profile?: SiteProfileConfig;
    nav: 'auto' | NavItem[];
    footer?: string;
  };
  i18n: {
    defaultLocale: string;
    locales: Record<string, LocaleDictionaryOverride>;
  };
  theme: {
    colorScheme: ColorScheme;
    fontFamily: FontFamily;
    table: {
      style: TableStyle;
    };
    code: {
      theme: {
        light: string;
        dark: string;
      };
      lineNumbers: boolean;
    };
    tokens: Record<string, string>;
  };
  math: {
    renderer: MathRenderer;
    mode: MathMode;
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
  };
  graph: {
    maxLocalNodes: number;
  };
  includeDrafts: boolean;
}

/**
 * Compiler-only JSON payload sent to `texel-engine --config-stdin`.
 */
export interface EngineConfigPayload {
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
