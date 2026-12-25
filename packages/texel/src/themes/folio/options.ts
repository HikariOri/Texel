import { plain } from '../../theme-binding.js';
import type { ColorScheme } from '../../types.js';
import type { FolioAccentPreset, FolioFont, FolioMeasure, ResolvedFolioOptions } from '../folio.js';

type Fail = (field: string) => never;

const ACCENT_PRESETS: Record<FolioAccentPreset, { light: string; dark: string }> = {
  cobalt: { light: '#1d4ed8', dark: '#60a5fa' },
  vermilion: { light: '#d93829', dark: '#f87171' },
  emerald: { light: '#0f766e', dark: '#34d399' },
  carbon: { light: '#111827', dark: '#e5e7eb' },
};

const MEASURE_MAP: Record<FolioMeasure, string> = {
  compact: '41rem',
  standard: '46rem',
  wide: '52rem',
};

const HEX_RE = /^#[0-9a-f]{6}$/i;

function liftHexForDark(hex: string): string {
  const r = parseInt(hex.slice(1, 3), 16);
  const g = parseInt(hex.slice(3, 5), 16);
  const b = parseInt(hex.slice(5, 7), 16);
  const mix = (c: number) => Math.round(c + (255 - c) * 0.48).toString(16).padStart(2, '0');
  return `#${mix(r)}${mix(g)}${mix(b)}`;
}

function checkFields(obj: Record<string, unknown>, prefix: string, keys: readonly string[], fail: Fail): void {
  for (const key of Object.keys(obj)) {
    if (!keys.includes(key)) fail(prefix ? `${prefix}.${key}` : key);
  }
}

export function resolveFolio(input: unknown, fail: Fail): ResolvedFolioOptions {
  if (!plain(input)) return fail('options');
  checkFields(
    input,
    '',
    ['colorScheme', 'fontFamily', 'accent', 'darkAccent', 'measure', 'lineNumbers', 'codeTheme', 'home'],
    fail,
  );

  const colorScheme = input.colorScheme ?? 'system';
  if (colorScheme !== 'system' && colorScheme !== 'light' && colorScheme !== 'dark') {
    return fail('colorScheme');
  }

  const fontFamily = input.fontFamily ?? 'sans';
  if (fontFamily !== 'sans' && fontFamily !== 'serif') {
    return fail('fontFamily');
  }

  const rawAccent = input.accent ?? 'cobalt';
  let accent: string;
  let derivedDark: string;
  if (typeof rawAccent === 'string' && Object.hasOwn(ACCENT_PRESETS, rawAccent)) {
    const preset = ACCENT_PRESETS[rawAccent as FolioAccentPreset];
    accent = preset.light;
    derivedDark = preset.dark;
  } else if (typeof rawAccent === 'string' && HEX_RE.test(rawAccent)) {
    accent = rawAccent.toLowerCase();
    derivedDark = liftHexForDark(accent);
  } else {
    return fail('accent');
  }

  let darkAccent = derivedDark;
  if (input.darkAccent !== undefined) {
    if (typeof input.darkAccent !== 'string' || !HEX_RE.test(input.darkAccent)) {
      return fail('darkAccent');
    }
    darkAccent = input.darkAccent.toLowerCase();
  }

  const rawMeasure = input.measure ?? 'standard';
  if (typeof rawMeasure !== 'string' || !Object.hasOwn(MEASURE_MAP, rawMeasure)) {
    return fail('measure');
  }
  const measure = MEASURE_MAP[rawMeasure as FolioMeasure];

  const lineNumbers = input.lineNumbers ?? false;
  if (typeof lineNumbers !== 'boolean') return fail('lineNumbers');

  let codeLight = 'github-light';
  let codeDark = 'github-dark';
  if (input.codeTheme !== undefined) {
    if (!plain(input.codeTheme)) return fail('codeTheme');
    checkFields(input.codeTheme, 'codeTheme', ['light', 'dark'], fail);
    if (input.codeTheme.light !== undefined) {
      if (typeof input.codeTheme.light !== 'string' || !input.codeTheme.light.trim()) {
        return fail('codeTheme.light');
      }
      codeLight = input.codeTheme.light.trim();
    }
    if (input.codeTheme.dark !== undefined) {
      if (typeof input.codeTheme.dark !== 'string' || !input.codeTheme.dark.trim()) {
        return fail('codeTheme.dark');
      }
      codeDark = input.codeTheme.dark.trim();
    }
  }

  let postCount = 6;
  let showBooks = true;
  let showAuthor = true;
  if (input.home !== undefined) {
    if (!plain(input.home)) return fail('home');
    checkFields(input.home, 'home', ['postCount', 'showBooks', 'showAuthor'], fail);
    if (input.home.postCount !== undefined) {
      if (!Number.isInteger(input.home.postCount) || (input.home.postCount as number) < 1 || (input.home.postCount as number) > 12) {
        return fail('home.postCount');
      }
      postCount = input.home.postCount as number;
    }
    if (input.home.showBooks !== undefined) {
      if (typeof input.home.showBooks !== 'boolean') return fail('home.showBooks');
      showBooks = input.home.showBooks;
    }
    if (input.home.showAuthor !== undefined) {
      if (typeof input.home.showAuthor !== 'boolean') return fail('home.showAuthor');
      showAuthor = input.home.showAuthor;
    }
  }

  return Object.freeze({
    colorScheme: colorScheme as ColorScheme,
    fontFamily: fontFamily as FolioFont,
    accent,
    darkAccent,
    measure,
    lineNumbers,
    codeTheme: Object.freeze({ light: codeLight, dark: codeDark }),
    home: Object.freeze({ postCount, showBooks, showAuthor }),
  });
}
