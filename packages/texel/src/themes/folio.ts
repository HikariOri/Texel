import { bind, type Selection } from '../theme-binding.js';
import type { ColorScheme } from '../types.js';

export type FolioAccentPreset = 'cobalt' | 'vermilion' | 'emerald' | 'carbon';
export type FolioAccent = FolioAccentPreset | `#${string}`;
export type FolioMeasure = 'compact' | 'standard' | 'wide';
export type FolioFont = 'sans' | 'serif';

export interface FolioHomeOptions {
  postCount?: number;
  showBooks?: boolean;
  showAuthor?: boolean;
}

export interface FolioOptions {
  colorScheme?: ColorScheme;
  fontFamily?: FolioFont;
  accent?: FolioAccent;
  darkAccent?: `#${string}`;
  measure?: FolioMeasure;
  lineNumbers?: boolean;
  codeTheme?: { light?: string; dark?: string };
  home?: FolioHomeOptions;
}

export interface ResolvedFolioOptions {
  readonly colorScheme: ColorScheme;
  readonly fontFamily: FolioFont;
  readonly accent: string;
  readonly darkAccent: string;
  readonly measure: string;
  readonly lineNumbers: boolean;
  readonly codeTheme: Readonly<{ light: string; dark: string }>;
  readonly home: Readonly<Required<FolioHomeOptions>>;
}

const folio: Selection<'folio'> & {
  configure(options: FolioOptions): Selection<'folio'>;
} = bind('folio', 'folio');

export default folio;
