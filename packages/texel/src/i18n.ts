import fs from 'node:fs';
import path from 'node:path';
import pc from 'picocolors';
import type { EngineDiagnosticV3, LocaleDictionaryOverride } from './types.js';

export interface LocaleDictionary {
  ui: Record<string, string>;
  env: Record<string, string>;
  kind: Record<string, string>;
  callout: Record<string, string>;
  diagnostics: Record<string, string>;
}

const BUILTIN_LOCALES: Record<'zh-CN' | 'en' | 'ja', LocaleDictionary> = {
  'zh-CN': {
    ui: {
      home: '首页',
      books: '书籍',
      blog: '文章',
      archives: '归档',
      tags: '标签',
      about: '关于',
      graph: '知识图谱',
      search: '搜索',
      outline: '本页目录',
      toc: '目录',
      prevChapter: '上一章',
      nextChapter: '下一章',
      backToTop: '回到顶部',
      copyCode: '复制',
      copied: '已复制',
      references: '参考文献',
      backlinks: '反向链接',
      lightMode: '浅色',
      darkMode: '深色',
      serifFont: '衬线',
      sansFont: '无衬线',
    },
    env: {
      definition: '定义',
      theorem: '定理',
      lemma: '引理',
      corollary: '推论',
      proposition: '命题',
      axiom: '公理',
      conjecture: '猜想',
      example: '例',
      counterexample: '反例',
      exercise: '习题',
      remark: '注',
      property: '性质',
      algorithm: '算法',
      assumption: '假设',
      notation: '记号',
      identity: '恒等式',
      proof: '证明',
      solution: '解答',
    },
    kind: {
      part: '部分',
      chapter: '章',
      section: '节',
      equation: '公式',
      figure: '图',
      figure_group: '图',
      table: '表',
      bibliography: '参考文献',
      blog: '文章',
    },
    callout: {
      note: '注记',
      tip: '提示',
      info: '信息',
      important: '重要',
      warning: '警告',
      danger: '危险',
      question: '思考',
      abstract: '摘要',
      success: '结论',
      example: '示例',
      quote: '引语',
    },
    diagnostics: {
      title_mismatch: '正文一级标题「{heading_title}」与 Frontmatter 中的 title「{frontmatter_title}」不一致',
      frontmatter_title_declared_here: 'Frontmatter 的 title「{title}」声明在此处',
      missing_blog_h1: '博客文章 {file} 正文开头必须写一级标题 `# {frontmatter_title}` 与 Frontmatter 保持一致',
      missing_chapter_h1: '章文件 {file} 开头必须以一级标题 `#` 作为章标题',
      empty_chapter_h1: '章文件 {file} 的一级标题不能为空',
      duplicate_chapter_h1: '章文件 {file} 内只能出现一个顶级 `#` 一级标题',
      parts_chapters_conflict: '书籍 `{book}` 不能同时声明 `parts` 与 `chapters`（二者互斥）',
      parts_declared_here: '`parts` 在此处声明',
      missing_book_structure: '书籍 `{book}` 必须在 Frontmatter 中声明 `parts` 或 `chapters` 之一',
      empty_list: 'Frontmatter 列表字段 `{field}` 不能为空',
      missing_frontmatter: '文件 {file} 开头必须包含 YAML Frontmatter',
      missing_frontmatter_field: '缺少必填 Frontmatter 字段 `{field}`',
      empty_frontmatter_field: 'Frontmatter 字段 `{field}` 不能为空',
      unknown_frontmatter_key: '未知的 Frontmatter 字段 `{field}`{suggestion_clause}',
      unknown_config_key: '配置文件 {file} 中存在未知字段 `{field}`{suggestion_clause}',
      invalid_config_enum: '配置项 `{field}` 的值 `{value}` 无效（允许值：{allowed}）',
      invalid_config_value: '配置项 `{field}` 的值 `{value}` 无效',
      invalid_relative_path: '配置项 `{field}` 必须为项目根内相对 POSIX 路径：`{path}`',
      unsafe_url_scheme: '配置项 `{field}` 使用了不安全的链接协议：`{url}`',
      multiple_config_files: '检测到多个 Texel 配置文件（{files}），请只保留一个',
      include_removed_in_v2: 'Texel v2 已移除 `\\include{{path}}` 语法，请将单章列在 Frontmatter 的 `chapters` 中',
      duplicate_about_source: '同时存在 `about/index.md` 与 `about.md`，请只保留一个',
      duplicate_work_id: '作品 ID `{id}` 重复（同时声明于 {first} 与 {second}）',
      invalid_chapter_file: '章条目 `{file}` 必须为同目录下的单个 `.md` 或 `.ipynb` 文件',
      duplicate_chapter_file: '章文件 `{file}` 被重复声明',
      invalid_date: '日期 `{value}` 格式无效，应为 YYYY-MM-DD',
      updated_before_date: '更新日期 `updated`（{updated}）不能早于发布日期 `date`（{date}）',
      output_overlaps_source: '输出目录与受保护的源文件目录 `{source}` 重叠',
      symlink_not_allowed: '不允许在项目内使用符号链接或目录联接：{path}',
      dependency_cycle: '检测到 `depends_on` 依赖环（不阻断构建，请核对前置关系）',
      unresolved_reference: '找不到交叉引用目标',
      duplicate_id: '对象 ID 重复',
      missing_bibliography_key: '找不到参考文献条目',
      duplicate_bibliography_key: 'BibTeX 文献 key 重复',
    },
  },
  en: {
    ui: {
      home: 'Home',
      books: 'Books',
      blog: 'Blog',
      archives: 'Archives',
      tags: 'Tags',
      about: 'About',
      graph: 'Graph',
      search: 'Search',
      outline: 'On this page',
      toc: 'Contents',
      prevChapter: 'Previous',
      nextChapter: 'Next',
      backToTop: 'Back to top',
      copyCode: 'Copy',
      copied: 'Copied',
      references: 'References',
      backlinks: 'Backlinks',
      lightMode: 'Light',
      darkMode: 'Dark',
      serifFont: 'Serif',
      sansFont: 'Sans',
    },
    env: {
      definition: 'Definition',
      theorem: 'Theorem',
      lemma: 'Lemma',
      corollary: 'Corollary',
      proposition: 'Proposition',
      axiom: 'Axiom',
      conjecture: 'Conjecture',
      example: 'Example',
      counterexample: 'Counterexample',
      exercise: 'Exercise',
      remark: 'Remark',
      property: 'Property',
      algorithm: 'Algorithm',
      assumption: 'Assumption',
      notation: 'Notation',
      identity: 'Identity',
      proof: 'Proof',
      solution: 'Solution',
    },
    kind: {
      part: 'Part',
      chapter: 'Chapter',
      section: 'Section',
      equation: 'Equation',
      figure: 'Figure',
      figure_group: 'Figure',
      table: 'Table',
      bibliography: 'References',
      blog: 'Article',
    },
    callout: {
      note: 'Note',
      tip: 'Tip',
      info: 'Info',
      important: 'Important',
      warning: 'Warning',
      danger: 'Danger',
      question: 'Question',
      abstract: 'Abstract',
      success: 'Success',
      example: 'Example',
      quote: 'Quote',
    },
    diagnostics: {
      title_mismatch: 'Heading `# {heading_title}` does not match frontmatter title `{frontmatter_title}`',
      frontmatter_title_declared_here: 'Frontmatter title `{title}` declared here',
      missing_blog_h1: 'Blog post {file} must start with `# {frontmatter_title}` matching its frontmatter title',
      missing_chapter_h1: 'Chapter file {file} must start with a level-1 `#` heading',
      empty_chapter_h1: 'Chapter H1 heading in {file} cannot be empty',
      duplicate_chapter_h1: 'Chapter file {file} cannot contain more than one top-level `#` heading',
      parts_chapters_conflict: 'Book `{book}` cannot declare both `parts` and `chapters`',
      parts_declared_here: '`parts` declared here',
      missing_book_structure: 'Book `{book}` must declare either `parts` or `chapters` in frontmatter',
      empty_list: 'Frontmatter list `{field}` cannot be empty',
      missing_frontmatter: 'File {file} must begin with YAML frontmatter',
      missing_frontmatter_field: 'Missing required frontmatter field `{field}`',
      empty_frontmatter_field: 'Frontmatter field `{field}` cannot be empty',
      unknown_frontmatter_key: 'Unknown frontmatter field `{field}`{suggestion_clause}',
      unknown_config_key: 'Unknown config key `{field}` in {file}{suggestion_clause}',
      invalid_config_enum: 'Invalid value `{value}` for `{field}` (allowed: {allowed})',
      invalid_config_value: 'Invalid value `{value}` for `{field}`',
      invalid_relative_path: '`{field}` must be a project-relative POSIX path: `{path}`',
      unsafe_url_scheme: 'Unsafe URL scheme in `{field}`: `{url}`',
      multiple_config_files: 'Multiple config files found ({files}); keep only one',
      include_removed_in_v2: '`\\include{{path}}` was removed in Texel v2; list chapters in frontmatter',
      duplicate_about_source: 'Both `about/index.md` and `about.md` exist; keep only one',
      duplicate_work_id: 'Duplicate work ID `{id}` ({first} and {second})',
      invalid_chapter_file: 'Chapter entry `{file}` must be a single `.md` or `.ipynb` file',
      duplicate_chapter_file: 'Chapter file `{file}` is listed more than once',
      invalid_date: 'Invalid date `{value}`; expected YYYY-MM-DD',
      updated_before_date: '`updated` ({updated}) cannot be earlier than `date` ({date})',
      output_overlaps_source: 'Output directory overlaps protected source path `{source}`',
      symlink_not_allowed: 'Symbolic link or junction is not allowed: {path}',
      dependency_cycle: 'Dependency cycle detected in `depends_on` edges',
    },
  },
  ja: {
    ui: {
      home: 'ホーム',
      books: '書籍',
      blog: '記事',
      archives: 'アーカイブ',
      tags: 'タグ',
      about: '概要',
      graph: 'ナレッジグラフ',
      search: '検索',
      outline: 'このページの目次',
      toc: '目次',
      prevChapter: '前の章',
      nextChapter: '次の章',
      backToTop: 'トップへ戻る',
      copyCode: 'コピー',
      copied: 'コピー済み',
      references: '参考文献',
      backlinks: 'バックリンク',
      lightMode: 'ライト',
      darkMode: 'ダーク',
      serifFont: '明朝',
      sansFont: 'ゴシック',
    },
    env: {
      definition: '定義',
      theorem: '定理',
      lemma: '補題',
      corollary: '系',
      proposition: '命題',
      axiom: '公理',
      conjecture: '予想',
      example: '例',
      counterexample: '反例',
      exercise: '演習',
      remark: '注意',
      property: '性質',
      algorithm: 'アルゴリズム',
      assumption: '仮定',
      notation: '記法',
      identity: '恒等式',
      proof: '証明',
      solution: '解答',
    },
    kind: {
      part: '部',
      chapter: '章',
      section: '節',
      equation: '式',
      figure: '図',
      figure_group: '図',
      table: '表',
      bibliography: '参考文献',
      blog: '記事',
    },
    callout: {
      note: '注記',
      tip: 'ヒント',
      info: '情報',
      important: '重要',
      warning: '警告',
      danger: '危険',
      question: '質問',
      abstract: '要約',
      success: '結論',
      example: '例',
      quote: '引用',
    },
    diagnostics: {
      title_mismatch: '本文の見出し `# {heading_title}` が Frontmatter の title `{frontmatter_title}` と一致しません',
      frontmatter_title_declared_here: 'Frontmatter の title `{title}` はここで宣言されています',
      missing_blog_h1: '記事 {file} の先頭には Frontmatter と一致する `# {frontmatter_title}` が必要です',
      missing_chapter_h1: '章ファイル {file} はレベル 1 の `#` 見出しで始めてください',
      parts_chapters_conflict: '書籍 `{book}` に `parts` と `chapters` を同時に指定できません',
      parts_declared_here: '`parts` はここで宣言されています',
      missing_book_structure: '書籍 `{book}` は Frontmatter で `parts` または `chapters` のいずれかを指定してください',
      unknown_frontmatter_key: '不明な Frontmatter フィールド `{field}`{suggestion_clause}',
      unknown_config_key: '設定ファイル {file} に不明なキー `{field}` があります{suggestion_clause}',
      include_removed_in_v2: 'Texel v2 では `\\include{{path}}` は廃止されました。Frontmatter の `chapters` に列挙してください',
      duplicate_about_source: '`about/index.md` と `about.md` の両方が存在します。1 つだけ残してください',
      dependency_cycle: '`depends_on` の循環依存を検出しました',
    },
  },
};

export interface I18nContext {
  locale: string;
  dict: LocaleDictionary;
  tUi: (key: string) => string;
  tEnv: (env: string) => string;
  tKind: (kind: string) => string;
  tCallout: (kind: string) => string;
  tRefLabel: (kind: string, number?: string | null, title?: string | null) => string;
  tDiagnostic: (key: string, params: Record<string, string> | undefined, fallback: string) => string;
}

/**
 * Resolve active locale from CLI override > config > environment (`LC_ALL`/`LC_MESSAGES`/`LANG`) > `'en'`.
 */
export function resolveLocale(cliLocale?: string, configLocale?: string): string {
  const raw =
    cliLocale?.trim() ||
    configLocale?.trim() ||
    process.env.LC_ALL?.trim() ||
    process.env.LC_MESSAGES?.trim() ||
    process.env.LANG?.trim() ||
    'en';
  const lower = raw.toLowerCase();
  if (lower === 'c' || lower === 'posix') return 'en';
  if (lower.startsWith('zh')) return 'zh-CN';
  if (lower.startsWith('ja')) return 'ja';
  if (lower.startsWith('en')) return 'en';
  return raw;
}

/**
 * Create a merged i18n context with optional user dictionary overrides from `texel.config.ts`.
 */
export function createI18n(
  locale: string,
  overrides: Record<string, LocaleDictionaryOverride> = {},
): I18nContext {
  const baseKey: 'zh-CN' | 'en' | 'ja' = locale.toLowerCase().startsWith('zh')
    ? 'zh-CN'
    : locale.toLowerCase().startsWith('ja')
      ? 'ja'
      : 'en';
  const base = BUILTIN_LOCALES[baseKey];
  const userOverride = overrides[locale] ?? overrides[baseKey];
  const dict: LocaleDictionary = {
    ui: { ...base.ui, ...(userOverride?.ui ?? {}) },
    env: { ...base.env, ...(userOverride?.env ?? {}) },
    kind: { ...base.kind, ...(userOverride?.kind ?? {}) },
    callout: { ...base.callout, ...(userOverride?.callout ?? {}) },
    diagnostics: { ...base.diagnostics, ...(userOverride?.diagnostics ?? {}) },
  };

  const tUi = (key: string) => dict.ui[key] ?? BUILTIN_LOCALES.en.ui[key] ?? key;
  const tEnv = (env: string) => dict.env[env] ?? BUILTIN_LOCALES.en.env[env] ?? env;
  const tKind = (kind: string) => dict.kind[kind] ?? dict.env[kind] ?? kind;
  const tCallout = (kind: string) => dict.callout[kind] ?? BUILTIN_LOCALES.en.callout[kind] ?? kind;

  const tRefLabel = (kind: string, number?: string | null, title?: string | null): string => {
    const label = tKind(kind);
    if (kind === 'equation' && number) {
      return `${label} (${number})`;
    }
    if (number) {
      return `${label} ${number}`;
    }
    if (title) {
      return `${label} ${title}`;
    }
    return label;
  };

  const tDiagnostic = (
    key: string,
    params: Record<string, string> | undefined,
    fallback: string,
  ): string => {
    const template = dict.diagnostics[key];
    if (!template) return fallback;
    const merged: Record<string, string> = { ...(params ?? {}) };
    if (merged.suggestion) {
      merged.suggestion_clause =
        baseKey === 'zh-CN'
          ? `；你是不是想写 \`${merged.suggestion}\`？`
          : baseKey === 'ja'
            ? `（もしかして \`${merged.suggestion}\` ですか？）`
            : `; did you mean \`${merged.suggestion}\`?`;
    } else {
      merged.suggestion_clause = '';
    }
    return template.replace(/\{([a-zA-Z0-9_]+)\}/g, (_, k: string) => merged[k] ?? `{${k}}`);
  };

  return { locale, dict, tUi, tEnv, tKind, tCallout, tRefLabel, tDiagnostic };
}

/**
 * Format a structured `EngineDiagnosticV3` into a colored terminal message with source snippet.
 */
export function formatDiagnosticTerminal(
  diag: EngineDiagnosticV3,
  projectRoot: string,
  i18n: I18nContext,
): string {
  const msg = i18n.tDiagnostic(diag.key, diag.params, diag.fallback_message);
  const badge =
    diag.severity === 'error'
      ? pc.red(pc.bold(`error[${diag.code}]`))
      : pc.yellow(pc.bold(`warning[${diag.code}]`));
  const lines: string[] = [`${badge}: ${msg}`];

  if (diag.primary) {
    const pos = diag.primary.position;
    const locStr = pos
      ? `${diag.primary.file}:${pos.line}:${pos.column}`
      : `${diag.primary.file} [${diag.primary.start}..${diag.primary.end}]`;
    lines.push(`  ${pc.cyan('-->')} ${locStr}`);
    if (pos) {
      const snippet = readSourceLineSnippet(projectRoot, diag.primary.file, pos.line, pos.column);
      if (snippet) lines.push(...snippet);
    }
  }

  for (const rel of diag.related ?? []) {
    const relMsg = i18n.tDiagnostic(rel.key, rel.params, rel.fallback_message);
    const pos = rel.location.position;
    const locStr = pos
      ? `${rel.location.file}:${pos.line}:${pos.column}`
      : `${rel.location.file} [${rel.location.start}..${rel.location.end}]`;
    lines.push(`  ${pc.dim('note:')} ${relMsg} (${locStr})`);
  }

  return lines.join('\n');
}

function readSourceLineSnippet(
  projectRoot: string,
  relFile: string,
  lineNo: number,
  colNo: number,
): string[] | null {
  try {
    const full = path.join(projectRoot, relFile);
    const content = fs.readFileSync(full, 'utf8');
    const allLines = content.split(/\r?\n/);
    const lineText = allLines[lineNo - 1];
    if (lineText === undefined) return null;
    const gutter = String(lineNo);
    const pad = ' '.repeat(gutter.length);
    const caretOffset = Math.max(0, colNo - 1);
    return [
      `  ${pc.dim(`${pad} |`)}`,
      `  ${pc.dim(`${gutter} |`)} ${lineText}`,
      `  ${pc.dim(`${pad} |`)} ${' '.repeat(caretOffset)}${pc.red('^')}`,
    ];
  } catch {
    return null;
  }
}
