# 配置与内容组织规范（Texel v2）

> 权威依据：[ADR 0050](../adr/0050-v2-rust-engine-and-node-ssg.md)  
> 适用范围：Texel v2。v1 的 `texel.toml`、`book.toml`、`blog.toml` 与 `\include` 编排已废除。

---

## 1. 配置文件：`texel.config.ts`

项目根目录使用 **`texel.config.ts`**（亦支持 `.mts`、`.js`、`.mjs`）作为唯一全局配置文件，**不再使用 `texel.toml` 或 `texel.json`**。

配置按职责清晰分为两组：
- **前端与样式层配置**（`site`、`exampleBook`、`previewSource`、`previewIds`、`showRelations`、`i18n`、`theme`、`graph.enabled`）：仅由 Node SSG / React 前端消费，不传给 Rust 引擎。
- **编译器层配置**（`compiler.mode`、`math.macros`、`numbering`、`environments`、`bibliography`、`notebook`、`graph.maxLocalNodes`）：由 Node CLI 提取并序列化为 JSON，通过 stdin 传给 `texel-engine`。

### 1.1 完整示例

```ts
import { defineConfig } from 'texel';
import github from 'texel/themes/github';

export default defineConfig({
  // ── 站点与元信息（前端消费） ─────────────────────────────────
  site: {
    title: '数学札记',
    subtitle: '分析、代数与科学计算笔记',
    base: '/',                          // 部署子路径，默认 '/'
    output: 'dist',                     // 静态站点输出目录（项目根相对路径）
    logo: 'assets/logo.svg',
    favicon: 'assets/favicon.svg',
    banner: 'assets/banner.svg',
    profile: {
      name: '林知',
      bio: '整理数学读书笔记与技术短文。',
      avatar: 'assets/avatar.svg',
      links: [
        { label: 'GitHub', url: 'https://github.com/example' },
        { label: '邮箱', url: 'mailto:reader@example.org' },
      ],
    },
    nav: 'auto',                        // 'auto' | Array<{ label: string; href: string }>
    footer: '© 2026 林知 · CC BY 4.0',
  },

  // ── 编译器模式（传给 Rust 编译引擎，ADR 0110） ───────────────
  compiler: {
    mode: 'strict',                     // 'strict'（默认，严格阻断） | 'loose'（宽松模式，可恢复写作错误降级为警告）
  },

  // ── 阅读器与演示开关（顶层平铺，前端消费） ───────────────────
  // exampleBook: 'syntax',           // 可选：对照式语法示例书 slug
  previewSource: 'auto',                // 'auto' | 'always' | 'never'
  previewIds: false,                    // 是否在悬浮预览中显示块 ID
  showRelations: false,                 // 是否展示依赖与反链关系区块

  // ── 前端国际化（前端消费） ───────────────────────────────────
  i18n: {
    defaultLocale: 'zh-CN',             // 界面、标签与诊断默认语言：'zh-CN' | 'en' | 'ja' | 自定义
    locales: {},                        // 可选：覆盖或新增任意语言的界面/标签词条
  },

  // ── 主题与视觉样式（全部由主题自身管理，前端消费） ─────────────
  theme: github.configure({
    colorScheme: 'system',              // 'system' | 'light' | 'dark'
    lineNumbers: false,                 // 是否显示代码行号
  }),

  // ── 数学公式（宏在 Rust 编译期校验并展开；渲染与打包由前端完成） ──
  math: {
    renderer: 'mathjax',                // 'mathjax' | 'katex'（均通过 pnpm 本地依赖提供）
    font: 'newcm',                      // MathJax 字体：'newcm' | 'tex'
    strict: true,
    macros: {
      NN: '\\mathbb{N}',
      RR: '\\mathbb{R}',
      norm: '\\left\\lVert #1 \\right\\rVert', // 支持无参与 #1..#9 带参宏（编译期展开）
    },
  },

  // ── 编号与自定义环境（传给 Rust 编译引擎） ───────────────────
  numbering: {
    part: 'roman',                      // 'roman' | 'arabic'
    chapter: 'global',                  // 目前仅支持 'global'
    counters: {                        // 覆盖某个计数器时必须完整提供 scope、format 和非空 members
      theorem: {
        scope: 'section',
        format: '{chapter}.{section}.{n}',
        members: [
          'definition', 'theorem', 'lemma', 'corollary',
          'proposition', 'axiom', 'conjecture', 'property', 'identity',
        ],
      },
    },
  },
  environments: {
    // 自定义声明式数学环境
    // remarkBox: { numbered: false, counter: 'theorem' },
  },

  // ── 参考文献（传给 Rust Hayagriva CSL 引擎） ─────────────────
  bibliography: {
    sources: ['references.bib'],
    style: 'gb-t-7714-2015-numeric',    // 内置样式或项目内 .csl 路径
    locale: 'zh-CN',                    // CSL 排版地区
    scope: 'book',                      // 'book' | 'chapter'
  },

  // ── Notebook 执行策略（传给 Rust + Python Worker） ───────────
  notebook: {
    python: 'python',
    kernelName: 'python3',
    timeoutSec: 120,
    totalTimeoutSec: 600,
    echo: true,
    output: true,
    eval: true,
    warning: true,
    cache: true,
    maxConcurrency: 4,                  // 可选：`--execute` 同时运行的最大 Python 内核数（默认 min(jobs, 4)）
  },

  // ── 知识图谱（默认关闭；开启后数据上限传 Rust，视觉交互归前端）
  graph: {
    enabled: false,                     // 默认 false；设为 true 时生成 graph.html 及相关入口
    maxLocalNodes: 300,
  },
});
```

公式使用站点本地资源在浏览器排版。保留 math.renderer 选择，旧配置请删除 math.mode，详见 [ADR 0056](../adr/0056-local-dynamic-math.md)。

site.description 提供默认页面描述，文章摘要优先。site.url 为 HTTP(S) 源，不带凭据、查询、片段或部署子路径。设置后由 base 和页面路径生成 canonical。`site.favicon` 为可选项目内相对 POSIX 路径，支持 `.svg`、`.png`、`.ico`（详见 [ADR 0101](../adr/0101-site-favicon.md)），构建时校验路径安全、禁止符号链接、校验文件头/SVG 安全并输出内容哈希资产与对应 MIME 的 `<link rel="icon">`；省略时使用内置 `assets/favicon.svg`。

site.profile 支持 location、avatarShape（circle、rounded、square）、stats（默认 false，统计文章、书籍、分类路径节点和博客标签）。social 数组在 links 后展示。每项需要非空 name，可选 icon（github、mail、wechat、qrcode），url 与 qrcode 二选一。链接仅允许 HTTP(S) 或 mailto，二维码限站点 assets/ 下的 PNG、JPEG、WebP，禁止越界及符号链接。

### 1.2 配置校验与路径安全
- 未知顶级配置键默认报错（`E0002`）并附近似键提示（含已废除的旧 `reader` 键与旧版 v1 `theme: { preset, ... }` 对象写法）。
- 所有项目路径必须为项目根内相对 POSIX 路径（`notebook.python` 可为绝对路径）；禁止 `..`、反斜杠、Windows 保留设备名、符号链接/重解析点。
- `site.output` 不得与源文件目录或 `.texel` 缓存目录重叠。
- 外部链接仅允许 `https://`、`http://`、`mailto:`，拒绝 `javascript:`、`data:` 等不安全协议。

---

### 阅读主题与顶层阅读开关（ADR 0061、[ADR 0079](../adr/0079-theme-selection.md)、[ADR 0099](../adr/0099-config-v2-cleanup-and-theme-ownership.md)）

`theme` 仅接受内置短 ID、`texel/themes/*` 入口、`@texel/theme-*` 官方 v2 主题包、`texel/theme` 定义并绑定的 v2 主题实例，以及 `defineThemeSet(...)` 集合。省略时固定使用 `'github'`。已彻底移除旧版 v1 主题对象兼容层，传入普通对象（如 `{ preset: 'github' }`）一律报 `E0002`。详见 [Theme API v2](THEME_API_V2.md) 和[全部配置与默认值](../manual/12-configuration.md)。

- **表格样式、明暗方案与代码样式归属主题**：公共配置与 Rust 编译引擎不再包含 `table.style`、`colorScheme`、`code.theme`、`code.lineNumbers`。表格样式完全由当前主题的 CSS 控制（学术主题默认三线表，GitHub 主题统一采用 Primer 网格边框与隔行底色）。`github.configure(...)` 暴露 `colorScheme`（默认 `'system'`）与 `lineNumbers`（默认 `false`），代码配色固定为 `github-light` / `github-dark`；自定义 v2 主题可在 `StylePlan` 中返回 `colorScheme` 与 `code`。
- **`theme` 内置短 ID**：`folio`、`atlas`、`kami`、`codex`、`bloom`、`frost`、`riso`、`gazette`、`claude`、`github`、`source`、`next`、`butterfly`、`3-hexo`、`icarus`、`fluid`、`cactus`、`material`（区分大小写，非法 ID 报 `E0002`）。启用多主题切换请使用 `defineThemeSet({ initial, alternatives })`。
- **`exampleBook`**（顶层可选）：取非空书籍 slug，允许 ASCII 字母、数字、下划线和短横线，默认关闭。匹配的书籍首页按分部、章节、节列出示例。各节首块为语言标识 `markdown` 的代码块时，左栏显示该块，右栏照常渲染剩余块。默认导航增加匹配的公开书籍入口，自定义 `site.nav` 仍由作者控制。详见 [ADR 0062](../adr/0062-syntax-comparison.md)。
- **`previewSource`**（顶层可选）：默认 `'auto'`。同章隐藏来源，同书跨章显示章名，跨作品显示书名与章名或博客标题。`'always'` 显示完整来源，`'never'` 隐藏来源。
- **`previewIds`** / **`showRelations`**（顶层可选）：默认均为 `false`。以上选项仅影响 Node 渲染，不改变引用解析和图谱。
- **`graph.enabled`**：默认 `false`。关闭时不生成 `graph.html`、`graph.json`、`graph-data.js`、`assets/graph.js`、`assets/graph-canvas.js`，并隐藏页面内所有知识图谱导航入口。

预设由前端渲染，启用时额外加载本地 `assets/presets.css`。首页用 `site.title` 作品牌，标题优先使用 `site.subtitle`，按发布日期默认展示至多六篇公开文章，GitHub 可用 `cards.count` 改为 1–12 篇。3-hexo 可按一级分类、标题或标签检索全部公开文章。读者选择存入同源 `localStorage` 的 `texel-preset`，仅在使用 `defineThemeSet` 且值在白名单内时读取。切换更新根元素的 `data-preset` 并通知图谱重绘。固定主题忽略存储。页面路由与引擎输入不随预设变化。

主题渲染契约、CSS 变量优先级、页面插槽、React 块组件与 GitHub 布局细节见 [Theme API v2](THEME_API_V2.md) 与[主题规范](THEME_SPEC.md)。[主题参考](../manual/10-theme-reference.md)列出每个布局的内容要求与动效。

## 2. 项目目录约定与 Markdown / YAML Frontmatter 组织

Texel v2 采用**约定目录 + YAML Frontmatter** 组织全部内容，无需编写任何独立书单/文章清单文件。

```text
my-site/
├── texel.config.ts               # 全局站点与样式配置
├── references.bib                # 可选：全局参考文献
├── assets/                       # 可选：全站共享资源（logo、favicon、banner、avatar 等）
├── about/                        # 可选：关于页（也支持根目录 about.md）
│   └── index.md
├── blogs/                        # 可选：博客文章根目录
│   └── svd-notes/
│       ├── index.md              # 博客正文 + YAML Frontmatter
│       └── diagram.svg           # 文章局部资源
└── books/                        # 可选：书籍根目录
    ├── analysis/                 # 形态 A：有 Part 的书
    │   ├── index.md              # 书元信息 + parts 有序列表
    │   ├── assets/               # 书籍配图/视频
    │   ├── calculus/             # Part 目录
    │   │   ├── index.md          # Part 元信息 + chapters 有序列表
    │   │   ├── limits.md         # 原子单章（# 章标题，## 节标题）
    │   │   └── derivative.md
    │   └── lab/
    │       ├── index.md
    │       └── numeric.ipynb     # Notebook 也可直接作为单章
    └── linear-algebra/           # 形态 B：无 Part 的书
        ├── index.md              # 书元信息 + chapters 有序列表（直接省去 Part）
        ├── assets/
        ├── matrices.md           # 原子单章（# 章标题，## 节标题）
        └── eigenvalues.md
```

---

## 3. 博客规范（`blogs/<slug>/index.md`）

1. **目录与 ID**：`blogs/` 下每个直接子目录 `<slug>` 为一篇文章，入口固定为 `blogs/<slug>/index.md`。默认文章 ID 为 `<slug>`（可在 Frontmatter 用 `id` 显式覆盖；须符合 ASCII 标识符规范且全站唯一）。
2. **YAML Frontmatter 字段**：

| 字段 | 类型 | 必填 | 说明 |
| --- | --- | --- | --- |
| `title` | `string` | **是** | 文章标题（非空） |
| `id` | `string` | 否 | 显式作品 ID，默认取目录名 `<slug>` |
| `date` | `YYYY-MM-DD` | 否 | 发布日期 |
| `updated` | `YYYY-MM-DD` | 否 | 更新日期（不得早于 `date`） |
| `author` | `string` | 否 | 作者名 |
| `lang` | `string` | 否 | 可选作品语言覆写（如 `zh-CN`、`en`、`ja`；省略时继承 `texel.config.ts` 的 `i18n.defaultLocale`） |
| `tags` | `string[]` | 否 | 标签列表（禁空白项，按声明顺序去重） |
| `categories` | string 或 string[] | 否 | 从根到叶的单条路径，非空且无空白项 |
| `series` | string | 否 | 非空系列名 |
| `seriesOrder` | 正整数 | 否 | 必须有系列名，同一系列中唯一，最大 4294967295 |
| `description` | string | 否 | 非空摘要别名，与 summary 同时提供时去首尾空白后须一致 |
| `cover` | string | 否 | 本篇 assets/ 下的图片 |
| `pinned` | boolean | 否 | 默认 false，仅博客列表置顶 |
| `toc` | boolean | 否 | 默认 true，关闭仅隐藏文章目录 |
| `comments` | boolean | 否 | 预留意向，不加载评论服务 |
| `summary` | `string` | 否 | 摘要（用于列表页与 SEO） |
| `draft` | `boolean` | 否 | 默认 `false`；为 `true` 时不参与正式发布 |
| `bibliography` | `string \| string[]` | 否 | 相对文章目录的 `.bib` 覆盖 |

3. **一级标题一致性规则（强制）**：
   - 正文首个顶级标题须为 `# <标题>`，且纯文本内容必须与 Frontmatter 中的 `title` **逐字一致**；不一致或缺失时报告 `E0105`（附两处行列位置）并阻断发布。
   - 正文内章节从 `##` 开始，禁止跳级。

---

## 4. 书籍规范（`books/<slug>/`）

### 4.1 书籍入口 `books/<slug>/index.md`

书籍根目录下必须存在 `index.md`（正文部分可选，用作书籍简介/序言）。YAML Frontmatter 字段：

| 字段 | 类型 | 必填 | 说明 |
| --- | --- | --- | --- |
| `title` | `string` | **是** | 书名（正文若有 `#` 标题，须与 `title` 一致，否则报 `E0105`） |
| `id` | `string` | 否 | 显式书籍 ID，默认取目录名 `<slug>` |
| `subtitle` | `string` | 否 | 副标题 |
| `author` | `string` | 否 | 作者 |
| `lang` | `string` | 否 | 可选整书语言覆写（如 `zh-CN`、`en`、`ja`；作用于书首页、Part、全部章节/附录与参考文献页；省略时继承全站 `i18n.defaultLocale`） |
| `date` / `updated` | `YYYY-MM-DD` | 否 | 首版与更新日期 |
| `tags` | `string[]` | 否 | 书籍级标签 |
| `summary` | `string` | 否 | 书架页简介 |
| `cover` | `string` | 否 | 相对书目录的封面图路径 |
| `parts` | `string[]` | 二选一 | **有 Part 形态**：有序 Part 子目录名列表（如 `['calculus', 'lab']`） |
| `chapters` | `string[]` | 二选一 | **无 Part 形态**：有序单章文件名列表（如 `['matrices.md', 'eigenvalues.md']`） |
| `appendices` | `string[]` | 否 | 可选：有序附录单章文件名列表（如 `['appendix-notation.md']`） |
| `bibliography` | `string \| string[]` | 否 | 可选：相对书目录的 `.bib` 文件 |
| `draft` | `boolean` | 否 | 默认 `false` |

> **互斥约束**：`parts` 与 `chapters` 必须且只能声明其一；同时存在、均缺失或为空数组均报 `E0002` 并阻断发布。

### 4.2 Part 入口 `books/<slug>/<part>/index.md`（仅形态 A）

| 字段 | 类型 | 必填 | 说明 |
| --- | --- | --- | --- |
| `title` | `string` | **是** | Part 标题（正文若有 `#` 标题，须与 `title` 一致，否则报 `E0105`） |
| `id` | `string` | 否 | 显式 Part ID，默认 `part-<part目录名>` |
| `chapters` | `string[]` | **是** | 非空有序单章文件名列表（如 `['limits.md', 'derivative.md', 'numeric.ipynb']`） |

> **单书单语约束（ADR 0051）**：Part Frontmatter 禁止声明 `lang` 或 `locale`（触发 `E0002` / `intra_book_lang_forbidden`），整书语言须在 `books/<slug>/index.md` 统一设置。

### 4.3 原子单章文件（`*.md` 或 `*.ipynb`）

- **单文件最小单位**：每章直接为一个 `.md` 或 `.ipynb` 文件（**不支持**建章子目录，**不支持**再把一章拆成多个 section 子文件，图片等资源放在同级或书级 `assets/` 目录并通过相对路径引用）。
- **全局统一的标题层级**：无论所属书籍是否有 Part，章文件内部永远固定：
  - `#`（H1）= **章标题**（文件内必须且仅能出现一次顶层 `#`）
  - `##`（H2）= **节（Section）标题**
  - `###`–`######` = 小节层级（禁止跳级）
- **可选 YAML Frontmatter**：

| 字段 | 类型 | 必填 | 说明 |
| --- | --- | --- | --- |
| `title` | `string` | **否** | 可选。省略时直接采用正文 `#` 标题；**若显式填写，则必须与正文 `#` 标题一致**，否则报 `E0105`（`.ipynb` 首个 Markdown cell 无 `#` 时可用 `title` 提供章标题） |
| `id` | `string` | 否 | 显式章 ID，默认 `ch-<去后缀文件名>` |
| `tags` | `string[]` | 否 | 单章级标签（自动汇总进全站 `tags` 索引） |
| `summary` | `string` | 否 | 章摘要 |
| `draft` | `boolean` | 否 | 默认 `false` |

> **单书单语约束（ADR 0051）**：单章 Frontmatter 禁止声明 `lang` 或 `locale`（触发 `E0002` / `intra_book_lang_forbidden`），一本书内不允许混配多种语言。

---

## 5. 关于页（`about/index.md` 或 `about.md`）

- 项目根下存在 `about/index.md` 或 `about.md`（二者同时存在时报错 `E0002`）即自动生成关于页，走完整 Markdown、数学、Callout、跨作品引用与反链编译管线。
- YAML Frontmatter 支持可选 `title`（若正文有 `#` 标题须一致，否则报 `E0105`；两者都省略时由前端 i18n 回退为“关于 / About / このサイトについて”）。

## M46 博客阅读与订阅

- 博客侧栏汇总非草稿文章。首页开启 `site.profile.stats` 时，再计入公开书籍的章节、附录和关于页。以 IR 的 word_count、reading_minutes 分别求和。引擎对中日韩指定字区逐字计数，其他连续字母数字计一次，代码和公式按源码文本计入。每篇或章按 220 词/分钟向下取整，最少 1 分钟。
- 时间导航按日期降序、无日期最后、ID 升序排列，独立于置顶和系列。共同标签去重计数，加共同分类前缀层数，正分降序取前三，同分沿用时间顺序。
- `site.url` 启用 canonical、Open Graph 与文章复制链接。部署路径由 `site.base` 提供，不接受查询、片段、反斜线、空白或点路径段。文章有封面时输出 og:image。草稿页 noindex，不输出公开分享元数据。
- 仅设置 site.url 且存在带 date 的非草稿博客时，在输出根生成 rss.xml、atom.xml，并提供自动发现链接。订阅按时间导航排序，使用公开绝对地址和纯文本摘要。日期取 UTC 零点，Atom 更新时间取 updated 或 date 的最大值。即使 --include-drafts 也过滤草稿。
- `site.license` 默认未设置，可选 CC-BY-4.0、CC-BY-SA-4.0、CC-BY-ND-4.0、CC-BY-NC-4.0、CC-BY-NC-SA-4.0、CC-BY-NC-ND-4.0。在公开博客文末展示对应链接。
