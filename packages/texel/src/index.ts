export { defineConfig, loadConfig, validateAndNormalizeConfig, extractEngineConfig, ConfigError } from './config.js';
export { createI18n, resolveLocale, formatDiagnosticTerminal } from './i18n.js';
export { resolveEngineBinary, invokeEngine } from './engine.js';
export { createBlog, createBook, createPart, createChapter } from './new.js';
export { buildSite, type BuildOptions, type BuildResult } from './ssg/build.js';
export { SiteRouter } from './ssg/router.js';
export type {
  TexelUserConfig,
  ResolvedTexelConfig,
  EngineConfigPayload,
  SiteConfig,
  ThemeConfig,
  I18nConfig,
  MathConfig,
  NumberingConfig,
  BibliographyConfig,
  NotebookConfig,
  GraphConfig,
  TableStyle,
  MathRenderer,
  MathMode,
  MathFont,
  ColorScheme,
  FontFamily,
  EngineDiagnosticV3,
  DiagnosticsReportV3,
  GraphV3,
  GraphNodeV3,
  GraphEdgeV3,
  SearchIndexV3,
  AssetsManifestV3,
  StyledSpanV3,
  BibliographyEntryV3,
} from './types.js';
