import { plain } from '../../theme-binding.js';
import type { ColorScheme } from '../../types.js';
import type { FolioAccentPreset, FolioFont, FolioMeasure, ResolvedFolioOptions } from '../folio.js';

type Fail = (field: string) => never;

const ACCENT_PRESETS: Record<FolioAccentPreset, { light: string; dark: string }> = {
  prussian: { light: '#1f4e79', dark: '#7fb2e5' },
  burgundy: { light: '#7c2335', dark: '#e393a3' },
  forest: { light: '#1e5641', dark: '#7ecfa9' },
  slate: { light: '#334155', dark: '#9fb2cc' },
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
    ['colorScheme', 'fontFamily', 'accent', 'darkAccent', 'measure', 'lineNumbers', 'codeTheme', 'dropCap'],
    fail,
  );

  const colorScheme = input.colorScheme ?? 'system';
  if (colorScheme !== 'system' && colorScheme !== 'light' && colorScheme !== 'dark') {
    return fail('colorScheme');
  }

  const fontFamily = input.fontFamily ?? 'serif';
  if (fontFamily !== 'serif' && fontFamily !== 'sans') {
    return fail('fontFamily');
  }

  const rawAccent = input.accent ?? 'prussian';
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

  const dropCap = input.dropCap ?? false;
  if (typeof dropCap !== 'boolean') return fail('dropCap');

  return Object.freeze({
    colorScheme: colorScheme as ColorScheme,
    fontFamily: fontFamily as FolioFont,
    accent,
    darkAccent,
    measure,
    lineNumbers,
    codeTheme: Object.freeze({ light: codeLight, dark: codeDark }),
    dropCap,
  });
}
