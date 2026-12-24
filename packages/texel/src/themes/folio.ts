import { bind, type Selection } from '../theme-binding.js';
import type { ColorScheme } from '../types.js';

export type FolioAccentPreset = 'prussian' | 'burgundy' | 'forest' | 'slate';
export type FolioAccent = FolioAccentPreset | `#${string}`;
export type FolioMeasure = 'compact' | 'standard' | 'wide';
export type FolioFont = 'serif' | 'sans';

export interface FolioOptions {
  colorScheme?: ColorScheme;
  fontFamily?: FolioFont;
  accent?: FolioAccent;
  darkAccent?: `#${string}`;
  measure?: FolioMeasure;
  lineNumbers?: boolean;
  codeTheme?: { light?: string; dark?: string };
  dropCap?: boolean;
}

export interface ResolvedFolioOptions {
  readonly colorScheme: ColorScheme;
  readonly fontFamily: FolioFont;
  readonly accent: string;
  readonly darkAccent: string;
  readonly measure: string;
  readonly lineNumbers: boolean;
  readonly codeTheme: Readonly<{ light: string; dark: string }>;
  readonly dropCap: boolean;
}

const folio: Selection<'folio'> & {
  configure(options: FolioOptions): Selection<'folio'>;
} = bind('folio', 'folio');

export default folio;
