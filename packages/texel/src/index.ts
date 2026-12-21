export { createElement as h } from 'react';
export { defineTheme } from './theme.js';
export { themePresets } from './types.js';
export type { ThemeSlot, ThemeExtension, ThemeDefinition, LayoutProps, BlockProps } from './theme.js';
export type { BlockIrV3, InlineIrV3, SiteIrV3 } from './types.js';
export { defineConfig, loadConfig, validateAndNormalizeConfig, extractEngineConfig, ConfigError } from './config.js';
export { createI18n, resolveLocale, formatDiagnosticTerminal } from './i18n.js';
export { resolveEngineBinary, invokeEngine } from './engine.js';
export { createBlog, createBook, createPart, createChapter } from './new.js';
export { initProject, type InitProjectOptions, type InitProjectResult } from './init.js';
export {
  buildSite,
  renderSiteFromIr,
  type BuildOptions,
  type BuildResult,
  type RenderFromIrOptions,
} from './ssg/build.js';
export {
  startPreviewServer,
  parseSingleByteRange,
  type PreviewServerOptions,
  type RunningPreviewServer,
} from './server/preview.js';
export {
  startDevServer,
  type DevServerOptions,
  type DevBuildEvent,
  type RunningDevServer,
} from './server/dev.js';
export { SiteRouter } from './ssg/router.js';
export type {
  TexelUserConfig,
  ResolvedTexelConfig,
  EngineConfigPayload,
  SiteConfig,
  ReaderConfig,
  ResolvedReaderConfig,
  ThemeConfig,
  ThemePreset,
  I18nConfig,
  MathConfig,
  NumberingConfig,
  BibliographyConfig,
  NotebookConfig,
  GraphConfig,
  TableStyle,
  MathRenderer,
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
