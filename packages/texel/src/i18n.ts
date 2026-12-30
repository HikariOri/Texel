import fs from 'node:fs';
import path from 'node:path';
import pc from 'picocolors';
import type { EngineDiagnosticV3, LocaleDictionaryOverride } from './types.js';

export interface LocaleTemplates {
  part: string;
  chapter: string;
  appendix: string;
  section: string;
}

export interface LocaleDictionary {
  ui: Record<string, string>;
  env: Record<string, string>;
  kind: Record<string, string>;
  callout: Record<string, string>;
  templates: LocaleTemplates;
  diagnostics: Record<string, string>;
}

const BUILTIN_LOCALES: Record<'zh-CN' | 'en' | 'ja', LocaleDictionary> = {
  'zh-CN': {
    ui: {
      home: '首页',
      books: '书籍',
      blog: '文章',
      loadMedia: '加载外部内容，将连接至',
      openMedia: '在新窗口打开',
      categories: '分类',
      uncategorized: '未分类',
      series: '系列',
      pinned: '置顶',
      readPost: '阅读全文',
      choosePreset: '切换主题', latest: '最新文章', shelf: '书架', seeAll: '查看全部',
      syntax: '语法对照', findSyntax: '查找标题或源码，如 @ref、[!tip]、三线表',
      samples: '{n} 例', source: 'Markdown 源码', result: '渲染效果', resultOnly: '仅看效果',
      footnotes: '脚注', backToNote: '返回引用', locatorPage: '第 {n} 页', locatorChapter: '第 {n} 章',
      depends_on: '依赖', related_to: '相关', derives_from: '推导自', generalizes: '推广自', specializes: '特例源自', illustrates: '举例说明', contradicts: '反驳', of: '证明对象',
      startReading: '开始阅读', chaptersCount: '{n} 章', findPost: '按标题或标签筛选',
      noMatches: '没有匹配的文章', layouts: '原创改编', hexoLayouts: 'Hexo 改编',
      activity: '贡献动态', less: '少', moreActivity: '多',
      newer: '较新文章', older: '较早文章', relatedPosts: '相关文章', copyLink: '复制链接', subscribe: '订阅', blogTotal: '博客合计', siteTotal: '全站合计',
      prevPost: '上一篇',
      nextPost: '下一篇',
      postsCount: '文章',
      closeQr: '关闭',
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
      undated: '未标日期',
      wordsUnit: '字',
      minRead: '约 {n} 分钟',
      primaryNav: '主导航',
      bookNav: '书籍目录',
      toggleSidebar: '切换章节侧栏',
      toggleNavMenu: '切换导航菜单',
      resizeSidebar: '调整侧栏宽度',
      chapterPagination: '章节翻页',
      graphMode: '模式',
      graphLocal: '局部图',
      graphGlobal: '全局图',
      graphFocus: '中心',
      graphDepth: '深度',
      graphKind: '类型',
      graphRelation: '关系',
      graphPart: '部分',
      graphFilter: '筛选',
      graphFilterPlaceholder: 'ID / 标题…',
      graphAll: '全部',
      graphContains: '包含边',
      graphFit: '适应画布',
      graphLayout: '图谱布局', graphCenter: '中心引力', graphRepel: '节点斥力', graphLink: '连接拉力',
      graphDistance: '连接距离', graphArrows: '显示方向箭头', graphReset: '重置布局',
      graphZoomIn: '放大',
      graphZoomOut: '缩小',
      tabGroup: '内容标签页',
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
      model: '模型',
      video: '视频',
      figure_group: '图',
      table: '表',
      bibliography: '参考文献',
      blog: '文章',
      tabs: '标签组',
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
    templates: {
      part: '第 {n} 部分',
      chapter: '第 {n} 章',
      appendix: '附录 {n}',
      section: '第 {n} 节',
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
      unresolved_reference: '找不到交叉引用目标 `{target}`{suggestion_clause}',
      unresolved_reference_renamed: '找不到交叉引用目标 `{target}`；历史对比检测到该对象可能已重命名为 `{renamed_to}`（位于 {source}）',
      unresolved_reference_removed: '找不到交叉引用目标 `{target}`（上次编译时位于 {previous_source}，现已被删除）{suggestion_clause}',
      symbol_renamed_here: '疑似重命名后的新定义 `{new_id}` 位于此处',
      duplicate_id: '对象 ID 重复',
      missing_bibliography_key: '找不到参考文献条目 `{key}`',
      duplicate_bibliography_key: 'BibTeX 文献 key 重复',
      intra_book_lang_forbidden: '一本书内禁止配置多种语言：`{file}` 中不允许声明 `{field}`，请在所属书的 `index.md` 中统一设置 `lang`',
      invalid_lang_tag: 'Frontmatter 的 `{field}` 语言标签 `{value}` 无效（应为如 `zh-CN`、`en`、`ja` 的 BCP-47 标签）',
      invalid_math_macro_name: '数学宏名称 `{name}` 无效（须为 ASCII 字母控制词，可选单个前导 `\\`）',
      duplicate_math_macro_name: '数学宏 `\\{name}` 被重复定义（例如同时配置了 `{name}` 与 `\\{name}`）',
      invalid_math_macro_body: '数学宏 `\\{name}` 的展开体无效：{detail}',
      math_macro_cycle: '检测到数学宏循环定义：{cycle}',
      math_macro_missing_argument: '展开数学宏 `\\{name}` 时缺少参数（需要 {expected} 个，仅提供 {found} 个）',
      math_macro_unclosed_argument: '展开数学宏 `\\{name}` 时花括号参数 `{...}` 未闭合',
      math_macro_expansion_limit: '数学宏展开超过上限（{limit} 次），请检查是否存在递归宏参数',
    },
  },
  en: {
    ui: {
      home: 'Home',
      books: 'Books',
      blog: 'Blog',
      loadMedia: 'Load external content from',
      openMedia: 'Open in new window',
      categories: 'Categories',
      uncategorized: 'Uncategorized',
      series: 'Series',
      pinned: 'Pinned',
      readPost: 'Read more',
      choosePreset: 'Change theme', latest: 'Latest posts', shelf: 'Bookshelf', seeAll: 'View all',
      syntax: 'Syntax', findSyntax: 'Find a title or source, e.g. @ref or [!tip]',
      samples: '{n} examples', source: 'Markdown source', result: 'Result', resultOnly: 'Result only',
      footnotes: 'Footnotes', backToNote: 'Back to reference', locatorPage: 'p. {n}', locatorChapter: 'Chapter {n}',
      depends_on: 'Depends on', related_to: 'Related to', derives_from: 'Derived from', generalizes: 'Generalizes', specializes: 'Specializes', illustrates: 'Illustrates', contradicts: 'Contradicts', of: 'Proves',
      startReading: 'Start reading', chaptersCount: '{n} chapters', findPost: 'Filter by title or tag',
      noMatches: 'No matching posts', layouts: 'Interpretations', hexoLayouts: 'Hexo adaptations',
      activity: 'Contribution activity', less: 'Less', moreActivity: 'More',
      newer: 'Newer post', older: 'Older post', relatedPosts: 'Related posts', copyLink: 'Copy link', subscribe: 'Subscribe', blogTotal: 'Blog total', siteTotal: 'Site total',
      prevPost: 'Previous',
      nextPost: 'Next',
      postsCount: 'Posts',
      closeQr: 'Close',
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
      undated: 'Undated',
      wordsUnit: 'words',
      minRead: '{n} min',
      primaryNav: 'Primary navigation',
      bookNav: 'Book navigation',
      toggleSidebar: 'Toggle chapter sidebar',
      toggleNavMenu: 'Toggle navigation menu',
      resizeSidebar: 'Resize sidebar',
      chapterPagination: 'Chapter pagination',
      graphMode: 'Mode',
      graphLocal: 'Local',
      graphGlobal: 'Global',
      graphFocus: 'Focus',
      graphDepth: 'Depth',
      graphKind: 'Kind',
      graphRelation: 'Relation',
      graphPart: 'Part',
      graphFilter: 'Filter',
      graphFilterPlaceholder: 'ID / title...',
      graphAll: 'All',
      graphContains: 'contains',
      graphFit: 'Fit',
      graphLayout: 'Graph layout', graphCenter: 'Center force', graphRepel: 'Repulsion', graphLink: 'Link force',
      graphDistance: 'Link distance', graphArrows: 'Show arrows', graphReset: 'Reset layout',
      graphZoomIn: 'Zoom in',
      graphZoomOut: 'Zoom out',
      tabGroup: 'Content tabs',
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
      model: 'Model',
      video: 'Video',
      figure_group: 'Figure',
      table: 'Table',
      bibliography: 'References',
      blog: 'Article',
      tabs: 'Tabs',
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
    templates: {
      part: 'Part {n}',
      chapter: 'Chapter {n}',
      appendix: 'Appendix {n}',
      section: 'Section {n}',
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
      unresolved_reference: 'Reference target `{target}` not found{suggestion_clause}',
      unresolved_reference_renamed: 'Reference target `{target}` not found; history diff indicates it was likely renamed to `{renamed_to}` in {source}',
      unresolved_reference_removed: 'Reference target `{target}` not found (previously defined in {previous_source}, now removed){suggestion_clause}',
      symbol_renamed_here: 'Likely renamed definition `{new_id}` is located here',
      missing_bibliography_key: 'Bibliography entry `{key}` not found',
      intra_book_lang_forbidden: 'A book must use a single language: `{field}` is forbidden in `{file}`; set `lang` on the book `index.md` instead',
      invalid_lang_tag: 'Invalid `{field}` locale tag `{value}` (expected a BCP-47 tag like `zh-CN`, `en`, or `ja`)',
      invalid_math_macro_name: 'Invalid math macro name `{name}` (expected an ASCII control word, optionally prefixed by a single `\\`)',
      duplicate_math_macro_name: 'Duplicate math macro definition for `\\{name}`',
      invalid_math_macro_body: 'Invalid math macro body for `\\{name}`: {detail}',
      math_macro_cycle: 'Cyclic math macro definition detected: {cycle}',
      math_macro_missing_argument: 'Math macro `\\{name}` expects {expected} argument(s), but only {found} provided',
      math_macro_unclosed_argument: 'Unclosed `{...}` argument while expanding math macro `\\{name}`',
      math_macro_expansion_limit: 'Math macro expansion exceeded limit ({limit} expansions); check for recursive macro arguments',
    },
  },
  ja: {
    ui: {
      home: 'ホーム',
      books: '書籍',
      blog: '記事',
      loadMedia: '外部コンテンツを読み込む：',
      openMedia: '新しいウィンドウで開く',
      categories: 'カテゴリー',
      uncategorized: '未分類',
      series: 'シリーズ',
      pinned: '固定',
      readPost: '続きを読む',
      choosePreset: 'テーマを変更', latest: '最新記事', shelf: '本棚', seeAll: 'すべて見る',
      syntax: '構文一覧', findSyntax: '見出しやソースを検索（@ref、[!tip] など）',
      samples: '{n} 例', source: 'Markdown ソース', result: '表示結果', resultOnly: '結果のみ',
      footnotes: '脚注', backToNote: '参照に戻る', locatorPage: '{n} ページ', locatorChapter: '第 {n} 章',
      depends_on: '前提', related_to: '関連', derives_from: '導出元', generalizes: '一般化', specializes: '特殊化', illustrates: '例示', contradicts: '反証', of: '証明対象',
      startReading: '読み始める', chaptersCount: '全{n}章', findPost: 'タイトル・タグで絞り込む',
      noMatches: '該当する記事がありません', layouts: 'オリジナル版', hexoLayouts: 'Hexo アレンジ版',
      activity: '貢献履歴', less: '少', moreActivity: '多',
      newer: '新しい記事', older: '古い記事', relatedPosts: '関連記事', copyLink: 'リンクをコピー', subscribe: '購読', blogTotal: 'ブログ合計', siteTotal: 'サイト合計',
      prevPost: '前の記事',
      nextPost: '次の記事',
      postsCount: '記事',
      closeQr: '閉じる',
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
      undated: '日付なし',
      wordsUnit: '文字',
      minRead: '約 {n} 分',
      primaryNav: 'メインナビゲーション',
      bookNav: '書籍ナビゲーション',
      toggleSidebar: '章サイドバーを切り替え',
      toggleNavMenu: 'ナビゲーションメニューを切り替え',
      resizeSidebar: 'サイドバー幅を調整',
      chapterPagination: '章ナビゲーション',
      graphMode: 'モード',
      graphLocal: '局所図',
      graphGlobal: '全体図',
      graphFocus: '中心',
      graphDepth: '深さ',
      graphKind: '種類',
      graphRelation: '関係',
      graphPart: '部',
      graphFilter: '絞り込み',
      graphFilterPlaceholder: 'ID / タイトル…',
      graphAll: 'すべて',
      graphContains: '包含辺',
      graphFit: '全体表示',
      graphLayout: 'グラフの配置', graphCenter: '中心への引力', graphRepel: 'ノードの斥力', graphLink: 'リンクの引力',
      graphDistance: 'リンクの距離', graphArrows: '矢印を表示', graphReset: '配置をリセット',
      graphZoomIn: '拡大',
      graphZoomOut: '縮小',
      tabGroup: 'タブ切替',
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
      model: 'モデル',
      video: '動画',
      figure_group: '図',
      table: '表',
      bibliography: '参考文献',
      blog: '記事',
      tabs: 'タブ',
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
    templates: {
      part: '第 {n} 部',
      chapter: '第 {n} 章',
      appendix: '付録 {n}',
      section: '第 {n} 節',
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
      unresolved_reference: '参照先 ID `{target}` が見つかりません{suggestion_clause}',
      unresolved_reference_renamed: '参照先 ID `{target}` が見つかりません。履歴比較により、{source} で `{renamed_to}` に改名された可能性があります',
      unresolved_reference_removed: '参照先 ID `{target}` が見つかりません（前回のコンパイルでは {previous_source} に存在しましたが削除されました）{suggestion_clause}',
      symbol_renamed_here: '改名先とみられる定義 `{new_id}` はここにあります',
      missing_bibliography_key: '参考文献キー `{key}` が見つかりません',
      intra_book_lang_forbidden: '1 冊の書籍内で複数言語を設定できません：`{file}` では `{field}` を指定できません。書籍の `index.md` に `lang` を設定してください',
      invalid_lang_tag: 'Frontmatter の `{field}` 言語タグ `{value}` が不正です（`zh-CN`、`en`、`ja` などの BCP-47 形式で指定してください）',
      invalid_math_macro_name: '数式マクロ名 `{name}` が不正です（ASCII 英字の制御語、または先頭に 1 つの `\\` のみ指定可能です）',
      duplicate_math_macro_name: '数式マクロ `\\{name}` が重複定義されています',
      invalid_math_macro_body: '数式マクロ `\\{name}` の展開定義が不正です：{detail}',
      math_macro_cycle: '数式マクロの循環定義を検出しました：{cycle}',
      math_macro_missing_argument: '数式マクロ `\\{name}` の引数が不足しています（必要：{expected}、指定：{found}）',
      math_macro_unclosed_argument: '数式マクロ `\\{name}` の展開中に `{...}` 引数が閉じられていません',
      math_macro_expansion_limit: '数式マクロの展開回数が上限（{limit} 回）を超えました。再帰的なマクロ引数を確認してください',
    },
  },
};

export interface I18nContext {
  alternateUi?: I18nContext;
  locale: string;
  dict: LocaleDictionary;
  tUi: (key: string) => string;
  tEnv: (env: string) => string;
  tKind: (kind: string) => string;
  tCallout: (kind: string) => string;
  formatPartLabel: (number?: string | null) => string;
  formatPartHeading: (number: string | null | undefined, title: string) => string;
  formatChapterLabel: (number?: string | null, isAppendix?: boolean) => string;
  formatChapterHeading: (number: string | null | undefined, title: string, isAppendix?: boolean) => string;
  formatReadingMeta: (wordCount: number, readingMinutes: number) => string;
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
    templates: { ...base.templates, ...(userOverride?.templates ?? {}) },
    diagnostics: { ...base.diagnostics, ...(userOverride?.diagnostics ?? {}) },
  };

  const tUi = (key: string) => dict.ui[key] ?? BUILTIN_LOCALES.en.ui[key] ?? key;
  const tEnv = (env: string) => dict.env[env] ?? BUILTIN_LOCALES.en.env[env] ?? env;
  const tKind = (kind: string) => dict.kind[kind] ?? dict.kind[kind.replaceAll('-', '_')] ?? dict.env[kind] ?? kind;
  const tCallout = (kind: string) => dict.callout[kind] ?? BUILTIN_LOCALES.en.callout[kind] ?? kind;

  const formatPartLabel = (number?: string | null): string =>
    number ? dict.templates.part.replace('{n}', number) : '';

  const formatPartHeading = (number: string | null | undefined, title: string): string =>
    number ? `${formatPartLabel(number)} ${title}` : title;

  const formatChapterLabel = (number?: string | null, isAppendix = false): string => {
    if (!number) return '';
    const tpl = isAppendix ? dict.templates.appendix : dict.templates.chapter;
    return tpl.replace('{n}', number);
  };

  const formatChapterHeading = (
    number: string | null | undefined,
    title: string,
    isAppendix = false,
  ): string => (number ? `${formatChapterLabel(number, isAppendix)} ${title}` : title);

  const formatReadingMeta = (wordCount: number, readingMinutes: number): string => {
    const words = `${wordCount.toLocaleString('en-US')} ${tUi('wordsUnit')}`;
    const mins = tUi('minRead').replace('{n}', String(readingMinutes));
    return `${words} · ${mins}`;
  };

  const tRefLabel = (kind: string, number?: string | null, title?: string | null): string => {
    if (kind === 'part' && number) {
      return formatPartLabel(number);
    }
    if (kind === 'chapter' && number) {
      return formatChapterLabel(number, /^[A-Z]+$/.test(number));
    }
    if (kind === 'section' && number) {
      return dict.templates.section.replace('{n}', number);
    }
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

  return {
    locale,
    dict,
    tUi,
    tEnv,
    tKind,
    tCallout,
    formatPartLabel,
    formatPartHeading,
    formatChapterLabel,
    formatChapterHeading,
    formatReadingMeta,
    tRefLabel,
    tDiagnostic,
  };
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
