import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { createJiti } from 'jiti';
import { themePresets } from './types.js';
import { validateTheme } from './theme.js';
import type {
  EngineConfigPayload,
  EngineDiagnosticV3,
  ResolvedTexelConfig,
  TexelUserConfig,
} from './types.js';

const CONFIG_FILENAMES = [
  'texel.config.ts',
  'texel.config.mts',
  'texel.config.js',
  'texel.config.mjs',
] as const;

const TOP_LEVEL_KEYS = [
  'site',
  'i18n',
  'theme',
  'math',
  'numbering',
  'environments',
  'bibliography',
  'notebook',
  'graph',
  'includeDrafts',
] as const;

/**
 * Identity helper providing strict TypeScript autocomplete and type checking in `texel.config.ts`.
 */
export function defineConfig(config: TexelUserConfig): TexelUserConfig {
  return config;
}

export interface LoadedConfigResult {
  configPath: string | null;
  config: ResolvedTexelConfig;
}

export class ConfigError extends Error {
  readonly diagnostic: EngineDiagnosticV3;

  constructor(diagnostic: EngineDiagnosticV3) {
    super(diagnostic.fallback_message);
    this.name = 'ConfigError';
    this.diagnostic = diagnostic;
  }
}

/**
 * Locate, load, and strictly validate `texel.config.{ts,mts,js,mjs}` in `projectRoot`.
 * Returns normalized defaults cleanly when no config file is present.
 */
export async function loadConfig(projectRoot: string): Promise<LoadedConfigResult> {
  const absRoot = path.resolve(projectRoot);
  const found = CONFIG_FILENAMES.filter((name) => fs.existsSync(path.join(absRoot, name)));
  if (found.length > 1) {
    throw new ConfigError({
      code: 'E0002',
      severity: 'error',
      key: 'multiple_config_files',
      params: { files: found.join(', ') },
      fallback_message: `Multiple Texel config files found (${found.join(', ')}); keep only one`,
    });
  }

  let raw: unknown = {};
  let configPath: string | null = null;
  if (found.length === 1) {
    configPath = path.join(absRoot, found[0]);
    const jiti = createJiti(import.meta.url, {
      interopDefault: true,
      moduleCache: false,
      fsCache: false,
      alias: {
        texel: fileURLToPath(new URL('./index.js', import.meta.url)),
      },
    });
    try {
      const mod = await jiti.import(configPath);
      raw = (mod && typeof mod === 'object' && 'default' in mod ? (mod as { default: unknown }).default : mod) ?? {};
    } catch (err) {
      throw new ConfigError({
        code: 'E0002',
        severity: 'error',
        key: 'config_load_failed',
        params: { file: found[0], error: err instanceof Error ? err.message : String(err) },
        fallback_message: `Failed to load ${found[0]}: ${err instanceof Error ? err.message : String(err)}`,
      });
    }
  }

  const config = validateAndNormalizeConfig(raw, found[0] ?? 'texel.config.ts');
  return { configPath, config };
}

/**
 * Validate raw user config object and apply Texel v2 defaults.
 */
export function validateAndNormalizeConfig(raw: unknown, fileLabel = 'texel.config.ts'): ResolvedTexelConfig {
  if (!raw || typeof raw !== 'object' || Array.isArray(raw)) {
    throw new ConfigError({
      code: 'E0002',
      severity: 'error',
      key: 'invalid_config_export',
      params: { file: fileLabel },
      fallback_message: `${fileLabel} must default-export a plain configuration object`,
    });
  }

  const obj = raw as Record<string, unknown>;
  for (const key of Object.keys(obj)) {
    if (!(TOP_LEVEL_KEYS as readonly string[]).includes(key)) {
      const suggestion = closestKey(key, TOP_LEVEL_KEYS);
      const params: Record<string, string> = { field: key, file: fileLabel };
      if (suggestion) params.suggestion = suggestion;
      throw new ConfigError({
        code: 'E0002',
        severity: 'error',
        key: 'unknown_config_key',
        params,
        fallback_message: suggestion
          ? `Unknown config key \`${key}\` in ${fileLabel}; did you mean \`${suggestion}\`?`
          : `Unknown config key \`${key}\` in ${fileLabel}`,
      });
    }
  }

  const input = obj as TexelUserConfig;
  const {theme} = input;
  if (theme !== undefined && typeof theme !== 'string' &&
      (!theme || typeof theme !== 'object' || Array.isArray(theme))) {
    throw new ConfigError({code:'E0002', severity:'error', key:'invalid_config_value',
      params:{field:'theme'}, fallback_message:'Expected a theme preset name or theme object'});
  }
  // Names go through the same registry check as v1 objects. Never import a string from config.
  const user = {...input, theme: typeof theme === 'string' ? {preset:theme} : theme};

  const output = user.site?.output ?? 'dist';
  assertSafeRelPosixPath(output, 'site.output');

  const tableStyle = user.theme?.table?.style ?? 'three-line';
  if (tableStyle !== 'three-line' && tableStyle !== 'normal') {
    throw invalidEnum('theme.table.style', String(tableStyle), ['three-line', 'normal']);
  }

  validateTheme(user.theme ?? {}, field => {
    throw new ConfigError({code:'E0002', severity:'error', key:'invalid_config_value',
      params:{field}, fallback_message:'Invalid '+field});
  });
  const switcher = user.theme?.switcher ?? false;
  if (typeof switcher !== 'boolean') {
    throw invalidEnum('theme.switcher', String(switcher), ['true', 'false']);
  }
  const preset = user.theme?.preset === undefined ? 'github' : user.theme.preset;
  const exampleBook = user.theme?.exampleBook;
  const previewSource = user.theme?.previewSource ?? 'auto';
  if (!['auto','always','never'].includes(previewSource)) {
    throw invalidEnum('theme.previewSource', String(previewSource), ['auto','always','never']);
  }
  for (const key of ['previewIds','showRelations'] as const) {
    if (user.theme?.[key] !== undefined && typeof user.theme[key] !== 'boolean') {
      throw invalidEnum('theme.'+key, String(user.theme[key]), ['true','false']);
    }
  }
  if (exampleBook !== undefined && (typeof exampleBook !== 'string' || !/^[a-zA-Z0-9_-]+$/.test(exampleBook))) {
    throw invalidEnum('theme.exampleBook', String(exampleBook), ['book slug']);
  }
  if (typeof preset !== 'string' || !Object.hasOwn(themePresets, preset)) {
    throw invalidEnum('theme.preset', String(preset), Object.keys(themePresets));
  }
  const colorScheme = user.theme?.colorScheme ?? 'system';
  if (colorScheme !== 'system' && colorScheme !== 'light' && colorScheme !== 'dark') {
    throw invalidEnum('theme.colorScheme', String(colorScheme), ['system', 'light', 'dark']);
  }

  const fontFamily = user.theme?.fontFamily ?? 'sans';
  if (fontFamily !== 'sans' && fontFamily !== 'serif') {
    throw invalidEnum('theme.fontFamily', String(fontFamily), ['sans', 'serif']);
  }

  const renderer = user.math?.renderer ?? 'mathjax';
  if (renderer !== 'mathjax' && renderer !== 'katex') {
    throw invalidEnum('math.renderer', String(renderer), ['mathjax', 'katex']);
  }


  const font = user.math?.font ?? 'newcm';
  if (font !== 'newcm' && font !== 'tex') {
    throw invalidEnum('math.font', String(font), ['newcm', 'tex']);
  }

  const bibScope = user.bibliography?.scope ?? 'book';
  if (bibScope !== 'book' && bibScope !== 'chapter') {
    throw invalidEnum('bibliography.scope', String(bibScope), ['book', 'chapter']);
  }

  const invalidSite = (field: string): never => {
    throw new ConfigError({code:'E0002', severity:'error', key:'invalid_config_value',
      params:{field}, fallback_message: 'Invalid ' + field});
  };
  const license = user.site?.license;
  if (license !== undefined && (typeof license !== 'string' || !/^CC-BY(-NC)?(-SA|-ND)?-4\.0$/.test(license))) invalidSite('site.license');
  if (user.site?.url !== undefined) {
    const base = user.site.base ?? '/';
    if (typeof base !== 'string' || /[?#\\\s]/.test(base) || base.split('/').some(segment => /^(?:\.|%2e){1,2}$/i.test(segment))) invalidSite('site.base');
    const origin = URL.parse(user.site.url);
    if (!origin || !/^https?:$/.test(origin.protocol) || origin.username || origin.password ||
        origin.pathname !== '/' || origin.search || origin.hash) invalidSite('site.url');
  }
  if (user.site?.description !== undefined && typeof user.site.description !== 'string') invalidSite('site.description');
  if (user.site?.profile) {
    const p = user.site.profile;
    if (p.stats !== undefined && typeof p.stats !== 'boolean') invalidSite('site.profile.stats');
    if (p.location !== undefined && typeof p.location !== 'string') invalidSite('site.profile.location');
    if (p.avatarShape !== undefined && !['circle','rounded','square'].includes(p.avatarShape)) invalidSite('site.profile.avatarShape');
    if (p.social !== undefined && !Array.isArray(p.social)) invalidSite('site.profile.social');
    for (const item of p.social ?? []) {
      if (!item || typeof item.name !== 'string' || !item.name.trim() ||
          (item.url !== undefined) === (item.qrcode !== undefined)) invalidSite('site.profile.social');
      if (item.url !== undefined) {
        const link = URL.parse(item.url);
        if (!link || link.username || link.password) invalidSite('site.profile.social.url');
        assertSafeExternalUrl(item.url, 'site.profile.social.url');
      } else if (typeof item.qrcode !== 'string' || !/^assets\/(?:[^/\\:]+\/)*[^/\\:]+\.(png|jpe?g|webp)$/i.test(item.qrcode)
          || item.qrcode.split('/').some(part => part === '.' || part === '..')) invalidSite('site.profile.social.qrcode');
    }
    if (!user.site.profile.name?.trim()) {
      throw new ConfigError({
        code: 'E0002',
        severity: 'error',
        key: 'empty_config_field',
        params: { field: 'site.profile.name' },
        fallback_message: '`site.profile.name` cannot be empty',
      });
    }
    for (const link of user.site.profile.links ?? []) {
      assertSafeExternalUrl(link.url, 'site.profile.links[].url');
    }
  }

  if (Array.isArray(user.site?.nav)) {
    for (const item of user.site.nav) {
      if (!item.label?.trim()) {
        throw new ConfigError({
          code: 'E0002',
          severity: 'error',
          key: 'empty_config_field',
          params: { field: 'site.nav[].label' },
          fallback_message: '`site.nav[].label` cannot be empty',
        });
      }
      assertSafeNavHref(item.href);
    }
  }

  const maxLocalNodes = user.graph?.maxLocalNodes ?? 300;
  if (!Number.isInteger(maxLocalNodes) || maxLocalNodes < 1) {
    throw new ConfigError({
      code: 'E0002',
      severity: 'error',
      key: 'invalid_config_value',
      params: { field: 'graph.maxLocalNodes', value: String(maxLocalNodes) },
      fallback_message: '`graph.maxLocalNodes` must be a positive integer',
    });
  }

  const maxConcurrency = user.notebook?.maxConcurrency;
  if (maxConcurrency !== undefined && (!Number.isInteger(maxConcurrency) || maxConcurrency < 1)) {
    throw new ConfigError({
      code: 'E0002',
      severity: 'error',
      key: 'invalid_config_value',
      params: { field: 'notebook.maxConcurrency', value: String(maxConcurrency) },
      fallback_message: '`notebook.maxConcurrency` must be a positive integer',
    });
  }

  return {
    site: {
      title: user.site?.title ?? 'Texel Notes',
      subtitle: user.site?.subtitle,
      base: user.site?.base ?? '/',
      output,
      logo: user.site?.logo,
      banner: user.site?.banner,
      profile: user.site?.profile,
      description: user.site?.description,
      url: user.site?.url,
      license,
      nav: user.site?.nav ?? 'auto',
      footer: user.site?.footer,
    },
    i18n: {
      defaultLocale: user.i18n?.defaultLocale ?? 'zh-CN',
      locales: user.i18n?.locales ?? {},
    },
    theme: {
      apiVersion: user.theme?.apiVersion,
      id: user.theme?.id,
      css: user.theme?.css,
      presetCss: user.theme?.presetCss,
      darkTokens: user.theme?.darkTokens,
      categoryColors: Object.fromEntries(Object.entries(user.theme?.categoryColors ?? {}).map(
        ([name,color]) => [name.normalize('NFC').trim(),color],
      )),
      slots: user.theme?.slots,
      components: user.theme?.components,
      preset,
      switcher,
      exampleBook,
      previewSource,
      previewIds: user.theme?.previewIds ?? false,
      showRelations: user.theme?.showRelations ?? false,
      colorScheme,
      fontFamily,
      table: {
        style: tableStyle,
      },
      code: {
        theme: {
          light: user.theme?.code?.theme?.light ?? 'github-light',
          dark: user.theme?.code?.theme?.dark ?? 'github-dark',
        },
        lineNumbers: user.theme?.code?.lineNumbers ?? false,
      },
      tokens: user.theme?.tokens ?? {},
    },
    math: {
      renderer,
      font,
      strict: user.math?.strict ?? true,
      macros: normalizeMathMacros(user.math?.macros ?? {}),
    },
    numbering: user.numbering ?? {},
    environments: user.environments ?? {},
    bibliography: {
      sources: user.bibliography?.sources ?? [],
      style: user.bibliography?.style,
      locale: user.bibliography?.locale ?? user.i18n?.defaultLocale,
      scope: bibScope,
    },
    notebook: {
      python: user.notebook?.python ?? 'python',
      kernelName: user.notebook?.kernelName ?? 'python3',
      timeoutSec: user.notebook?.timeoutSec ?? 120,
      totalTimeoutSec: user.notebook?.totalTimeoutSec ?? 600,
      echo: user.notebook?.echo ?? true,
      output: user.notebook?.output ?? true,
      eval: user.notebook?.eval ?? true,
      warning: user.notebook?.warning ?? true,
      cache: user.notebook?.cache ?? true,
      ...(maxConcurrency !== undefined ? { maxConcurrency } : {}),
    },
    graph: {
      maxLocalNodes,
    },
    includeDrafts: user.includeDrafts ?? false,
  };
}

/**
 * Strip all frontend/style/i18n fields and emit ONLY the compiler payload accepted by `texel-engine`.
 */
export function extractEngineConfig(cfg: ResolvedTexelConfig): EngineConfigPayload {
  const environments: EngineConfigPayload['environments'] = {};
  for (const [name, spec] of Object.entries(cfg.environments)) {
    environments[name] = {
      numbered: spec.numbered ?? true,
      ...(spec.counter ? { counter: spec.counter } : {}),
      ...(spec.attributes ? { attributes: spec.attributes } : {}),
    };
  }
  const payload: EngineConfigPayload = {
    math: {
      strict: cfg.math.strict,
      macros: cfg.math.macros,
    },
    environments,
    bibliography: {
      sources: cfg.bibliography.sources,
      ...(cfg.bibliography.style ? { style: cfg.bibliography.style } : {}),
      ...(cfg.bibliography.locale ? { locale: cfg.bibliography.locale } : {}),
      scope: cfg.bibliography.scope,
    },
    notebook: {
      python: cfg.notebook.python,
      kernel_name: cfg.notebook.kernelName,
      timeout_sec: cfg.notebook.timeoutSec,
      total_timeout_sec: cfg.notebook.totalTimeoutSec,
      echo: cfg.notebook.echo,
      output: cfg.notebook.output,
      eval: cfg.notebook.eval,
      warning: cfg.notebook.warning,
      cache: cfg.notebook.cache,
      ...(cfg.notebook.maxConcurrency !== undefined
        ? { max_concurrency: cfg.notebook.maxConcurrency }
        : {}),
    },
    graph: {
      max_local_nodes: cfg.graph.maxLocalNodes,
    },
    include_drafts: cfg.includeDrafts,
  };
  if (cfg.numbering && Object.keys(cfg.numbering).length > 0) {
    payload.numbering = {
      ...(cfg.numbering.part ? { part: cfg.numbering.part } : {}),
      ...(cfg.numbering.chapter ? { chapter: cfg.numbering.chapter } : {}),
      ...(cfg.numbering.counters ? { counters: cfg.numbering.counters } : {}),
    };
  }
  return payload;
}

function invalidEnum(field: string, value: string, allowed: string[]): ConfigError {
  return new ConfigError({
    code: 'E0002',
    severity: 'error',
    key: 'invalid_config_enum',
    params: { field, value, allowed: allowed.join(', ') },
    fallback_message: `Invalid value \`${value}\` for \`${field}\` (expected one of: ${allowed.join(', ')})`,
  });
}

function assertSafeRelPosixPath(rel: string, field: string): void {
  if (!rel || rel.startsWith('/') || rel.includes('\\') || rel.split('/').some((seg) => seg === '..')) {
    throw new ConfigError({
      code: 'E0002',
      severity: 'error',
      key: 'invalid_relative_path',
      params: { field, path: rel },
      fallback_message: `\`${field}\` must be a safe project-relative POSIX path: \`${rel}\``,
    });
  }
}

function assertSafeExternalUrl(url: string, field: string): void {
  const lower = url.trim().toLowerCase();
  if (!(lower.startsWith('https://') || lower.startsWith('http://') || lower.startsWith('mailto:'))) {
    throw new ConfigError({
      code: 'E0002',
      severity: 'error',
      key: 'unsafe_url_scheme',
      params: { field, url },
      fallback_message: `Unsafe URL scheme in \`${field}\`: \`${url}\` (only https://, http://, mailto: allowed)`,
    });
  }
}

function assertSafeNavHref(href: string): void {
  const trimmed = href.trim();
  const lower = trimmed.toLowerCase();
  if (lower.startsWith('javascript:') || lower.startsWith('data:') || lower.startsWith('vbscript:')) {
    throw new ConfigError({
      code: 'E0002',
      severity: 'error',
      key: 'unsafe_url_scheme',
      params: { field: 'site.nav[].href', url: href },
      fallback_message: `Unsafe URL scheme in \`site.nav[].href\`: \`${href}\``,
    });
  }
}

function closestKey(needle: string, allowed: readonly string[]): string | null {
  const n = needle.toLowerCase();
  const maxDist = n.length <= 3 ? 1 : 2;
  let best: [string, number] | null = null;
  let tied = false;
  for (const cand of allowed) {
    const d = editDistance(n, cand.toLowerCase());
    if (d <= maxDist) {
      if (!best || d < best[1]) {
        best = [cand, d];
        tied = false;
      } else if (d === best[1]) {
        tied = true;
      }
    }
  }
  return tied ? null : (best?.[0] ?? null);
}

function normalizeMathMacros(raw: Record<string, string>): Record<string, string> {
  const out: Record<string, string> = {};
  for (const [k, v] of Object.entries(raw)) {
    const bare = k.replace(/^\\+/, '');
    if (bare) out[bare] = v;
  }
  return out;
}

function editDistance(a: string, b: string): number {
  const dp = Array.from({ length: b.length + 1 }, (_, i) => i);
  for (let i = 0; i < a.length; i++) {
    let prev = dp[0];
    dp[0] = i + 1;
    for (let j = 0; j < b.length; j++) {
      const cost = a[i] === b[j] ? 0 : 1;
      const cur = dp[j + 1];
      dp[j + 1] = Math.min(dp[j + 1] + 1, dp[j] + 1, prev + cost);
      prev = cur;
    }
  }
  return dp[b.length];
}
