# 语义与解析后中间表示规范（IR Spec v3 / Texel v2）

> 权威依据：[ADR 0050](../adr/0050-v2-rust-engine-and-node-ssg.md)  
> 契约边界：本规范定义 **Rust 纯数据编译引擎（`texel-engine`）** 输出给 **Node.js/React SSG 前端** 的全部 JSON 数据结构。Rust 不输出任何页面 HTML、CSS 或前端 JS。

---

## 1. 引擎输出产物清单

每次运行 `texel-engine compile` 成功后，在指定中间目录（默认 `.texel/ir/`）原子写入以下确定性排序的 JSON 文件与内容哈希媒体资产：

| 文件 | 用途 |
| --- | --- |
| `site-ir.json` | 完整站点语义树与解析后数据（书籍、博客、关于页、编号、引用、文献、字数/阅读时长） |
| `graph.json` | 全局与按作品分组的知识图谱节点、边、反链与聚类数据（详见 [GRAPH_SPEC.md](GRAPH_SPEC.md)） |
| `search.json` | 面向前端模糊搜索（如 Fuse.js）的对象级索引与预览数据 |
| `diagnostics.json` | 全部结构化诊断（含错误、警告、`key + params` i18n 载荷与源位置） |
| `assets-manifest.json` | 全部引用的图片、视频、Notebook 净化后静态资源清单（`asset_id → sha256 + ext + mime + 相对路径`） |
| `assets/<sha256>.<ext>` | 经校验/净化后的内容哈希资源文件（供 Node SSG 直接复制或打包进最终站点） |

**确定性约束**：
- JSON 字段使用 `snake_case`，枚举采用 `#[serde(tag = "kind")]`（或明确标注的 tagged enum）。
- 全部 Map 使用 `BTreeMap` 按键字典序输出；所有路径均为项目相对 POSIX 路径；**严禁出现绝对私有路径或 wall-clock 时间戳**。
- 所有文档间引用均采用**逻辑目标标识符**（`work_id`、`chapter_id`、`section_id`、`anchor_id`），**不包含 `.html` 后缀或固定 URL 路径**——最终 URL 路由完全由前端 SSG 路由器映射。

---

## 2. 核心数据结构（`schema_version = 3`）

### 2.1 `site-ir.json` 顶层结构

```ts
export interface SiteIr {
  schema_version: 3;
  engine_version: string;
  config_hash: string;                 // 编译相关配置哈希（不含纯前端样式配置）
  works: WorkIr[];                     // 按确定性顺序排列的全部作品
  about: AboutIr | null;
  tags: TagIndexEntry[];               // 全站聚合标签索引（书籍、单章、博客）
  symbols: Record<string, SymbolEntry>; // 全站限定符号表（key: "work::id" 或单作品 "id"）
  backlinks: Record<string, BacklinkItem[]>; // 目标逻辑 ID -> 反向链接列表
  previews: Record<string, PreviewIr>; // 供悬浮预览、搜索与图谱面板使用的结构化 IR 片段
}
```

### 2.2 作品、Part、章、节结构

```ts
export type WorkIr = BookWorkIr | BlogWorkIr;

export interface WorkMeta {
  title: string;
  subtitle?: string | null;
  author?: string | null;
  lang?: string | null;                // 可选作品级语言覆写（仅允许在书根或博客根声明；Part/章禁用）
  date?: string | null;
  updated?: string | null;
  tags: string[];
  summary?: string | null;
  cover_asset_id?: string | null;
  draft: boolean;
}

export interface BookWorkIr {
  kind: 'book';
  id: string;
  slug: string;
  meta: WorkMeta;
  word_count: number;                  // 整书所有章节与附录的编译期确定性字数之和
  reading_minutes: number;             // 整书所有章节与附录的预计阅读分钟数之和
  intro_blocks: BlockIr[];             // books/<slug>/index.md 正文（可选）
  has_parts: boolean;                  // true: 形态 A（有 Part）；false: 形态 B（无 Part）
  parts: PartIr[];                     // 无 Part 时仍用单个隐式容器或直接空 parts + chapters，见下说明
  chapters: ChapterIr[];               // 无 Part 时直接挂载于此；有 Part 时挂于各 PartIr.chapters
  appendices: ChapterIr[];
  bibliography: BibliographyEntry[];   // 已由 Hayagriva 按 CSL 格式化好的结构化文献条目
}

export interface PartIr {
  id: string;
  slug: string;
  title: string;
  number: string | null;               // 例如 "I", "II" 或 null
  intro_blocks: BlockIr[];             // books/<slug>/<part>/index.md 正文（可选）
  chapters: ChapterIr[];
}

export interface ChapterIr {
  id: string;
  slug: string;
  title: string;
  number: string | null;               // 例如 "1", "A"
  source: string;                      // 项目相对 POSIX 路径，如 "books/analysis/calculus/limits.md"
  source_kind: 'markdown' | 'notebook';
  tags: string[];
  summary: string | null;
  word_count: number;                  // 编译期确定性中英混排字数
  reading_minutes: number;             // 预计阅读分钟数
  intro_blocks: BlockIr[];             // H1 之后、首个 H2 之前的导言块
  sections: SectionIr[];               // 每个顶层 H2 开启一节
  toc: TocItem[];                      // 章内目录（H2–H4 逻辑锚点）
  bibliography: BibliographyEntry[];   // 当 scope = "chapter" 时填充
}

export interface SectionIr {
  id: string;
  title: string;
  number: string | null;               // 例如 "1.1"
  level: 2;
  blocks: BlockIr[];
}

export interface BlogWorkIr {
  options: {
    categories: string[];
    series: string | null;
    series_order: number | null;
    pinned: boolean;
    show_toc: boolean;
    comments: boolean | null;
  };
  kind: 'blog';
  id: string;
  slug: string;
  meta: WorkMeta;
  source: string;                      // "blogs/<slug>/index.md"
  word_count: number;
  reading_minutes: number;
  toc: TocItem[];
  blocks: BlockIr[];
  bibliography: BibliographyEntry[];
}
```

### 2.3 块级与行内 IR（零 HTML、零样式逻辑）

```ts
export interface BlockMeta {
  key: string;                         // 本次构建唯一 NodeKey
  id: string | null;                   // 显式作者 ID（可被引用/入图）
  anchor: string;                      // 最终页面锚点 ID（有 id 用 id，否则 "auto-..."）
  number: string | null;               // 编译器分配的编号，如 "1.2.1"
  numbered: boolean;
  title: InlineIr[] | null;
  span: SourceSpan;
  /**
   * 透传给前端渲染层的纯展示/扩展元数据（Rust 不包含任何 CSS/HTML 逻辑）。
   * 例如表格的 `{ style: "normal" }` 或图片的 `{ width: "80%", align: "center" }`。
   */
  attrs: Record<string, string | number | boolean>;
  relations: RelationEdge[];
}

export type BlockIr =
  | { kind: 'paragraph'; inlines: InlineIr[] }
  | { kind: 'heading'; meta: BlockMeta; level: 2 | 3 | 4 | 5 | 6; inlines: InlineIr[] }
  | { kind: 'environment'; meta: BlockMeta; env: string; body: BlockIr[] }
  | { kind: 'callout'; meta: BlockMeta; callout_kind: CalloutKind; fold: 'none' | 'open' | 'closed'; title: InlineIr[]; body: BlockIr[] }
  | { kind: 'tabs'; meta: BlockMeta; sync?: string | null; default_index: number; items: { key: string; title: InlineIr[]; blocks: BlockIr[] }[] }
  | { kind: 'equation'; meta: BlockMeta; tex: string }
  | { kind: 'table'; meta: BlockMeta; caption: InlineIr[]; alignments: ('none' | 'left' | 'center' | 'right')[]; header: TableCellIr[]; rows: TableCellIr[][] }
  | { kind: 'figure'; meta: BlockMeta; asset_id?: string; alt: string; caption: InlineIr[]; embed?: VideoEmbedIr | { kind: 'remote'; provider: 'sketchfab' | 'youtube' | 'desmos' | 'desmos3d'; id: string } }
  | { kind: 'figure_group'; meta: BlockMeta; caption: InlineIr[]; columns: string; areas: string[][] | null; gap_px: number | null; figures: FigureIr[] }
  | { kind: 'code'; meta: BlockMeta; language: string | null; code: string; from_notebook: boolean }
  | { kind: 'output'; meta: BlockMeta; outputs: SanitizedOutputIr[] }
  | { kind: 'list'; ordered: boolean; start: number; items: ListItemIr[] }
  | { kind: 'quote'; body: BlockIr[] }
  | { kind: 'footnote'; id: string; body: BlockIr[] }
  | { kind: 'bibliography_slot' }
  | { kind: 'thematic_break' };

export interface ListItemIr {
  checked?: boolean; // 普通项省略，任务项为 true 或 false
  blocks: BlockIr[];
}
```

> **视觉样式边界（ADR 0099）**：表格边框、隔行底色、明暗配色与代码行号均属于前端主题表现，Rust IR 不承载 `table.style` / `tbl-style` 等视觉属性。

### 2.4 行内节点、引用与 CSL 文献（结构化而非 HTML 字符串）

```ts
export type InlineIr =
  | { kind: 'text'; value: string }
  | { kind: 'markup'; value: string } // 来自原始标记事件的不可信字面量，禁止直接插入 DOM
  | { kind: 'emphasis'; children: InlineIr[] }
  | { kind: 'strong'; children: InlineIr[] }
  | { kind: 'strikethrough'; children: InlineIr[] }
  | { kind: 'code'; value: string }
  | { kind: 'math'; tex: string; span: SourceSpan }
  | { kind: 'soft_break' }
  | { kind: 'hard_break' }
  | { kind: 'link'; href: string; external: boolean; title: string | null; children: InlineIr[] }
  | { kind: 'inline_image'; asset_id: string; alt: string }
  | { kind: 'footnote_ref'; id: string } // 按页内第一次引用排序，前端生成上标和返回锚点
  | { kind: 'ref'; items: ResolvedRefItem[]; format: 'default' | 'number' | 'title'; custom_text: string | null }
  | { kind: 'citation'; keys: string[]; anchors: string[]; rendered: StyledSpan[];
      locators?: ({kind: 'page' | 'chapter'; value: string} | null)[] };

export interface ResolvedRefItem {
  target_id: string;                   // 逻辑 ID（如 "algebra::thm-spectral"）
  target_work: string;
  target_page: string;                 // 逻辑页 ID（如 "ch-matrices" 或 "blog"），由前端解析为相对 URL
  target_anchor: string;
  target_kind: string;                 // "theorem" | "equation" | "figure" | "table" | "section" | ...
  number: string | null;               // 例如 "1.1.1"（标签词 "定理"/"Theorem" 由前端 i18n 拼接！）
  title: string | null;
  availability: 'linked' | 'preview_only' | 'unresolved'; // 'unresolved' 仅在 compiler.mode='loose' 下用于无断链回退展示
}

export interface StyledSpan {
  text: string;
  italic?: boolean;
  bold?: boolean;
  small_caps?: boolean;
  superscript?: boolean;
  subscript?: boolean;
  href?: string;                       // 经协议校验的安全链接
}
```

> **关键设计**：`ResolvedRefItem` 仅传 `target_kind`、`number` 与 `title`，**不再由 Rust 拼出硬编码中文/英文的 `"定理 1.1.1"` 字符串**；由前端根据 `i18n` 语言包与 `format` 拼出本地化引用文本（如 `定理 1.1.1` / `Theorem 1.1.1` / `定理 1.1.1`），实现真正的全前端 i18n！

### 2.5 Notebook 输出安全契约（`SanitizedOutputIr`）

- 纯文本/错误输出：`{ kind: 'text', text, stream: 'stdout' | 'stderr' | 'error' }`
- 静态图像（PNG/JPEG/SVG）：均写入内容哈希资产并做 SVG 净化，输出 `{ kind: 'asset_image', asset_id, mime }`
- 富文本 HTML（`text/html`）：在 Rust 编译期强制经白名单 HTML 净化器过滤（剥离 `<script>`、`<iframe>`、事件处理器与危险协议），标记 `{ kind: 'sanitized_html', html }`；前端仅在专用沙箱容器渲染，禁止直接执行脚本。

---

## 3. 结构化诊断契约（`diagnostics.json`）

为了将 CLI 报错的 i18n 也收口到前端 / Node CLI，Rust 不再内置多语言翻译表，而是输出结构化诊断：

```ts
export interface EngineDiagnostic {
  code: string;                        // 如 "E0105", "E0201", "W0601"
  severity: 'error' | 'warning';
  key: string;                         // 稳定语义键，如 "title_mismatch", "unresolved_reference_renamed", "unresolved_reference_removed"
  params: Record<string, string>;      // 模板参数，如 { target: "...", renamed_to: "...", source: "..." }
  fallback_message: string;            // 英文兜底说明（供无字典或调试场景使用）
  primary: SourceLocation | null;      // 文件相对路径、字节区间、1-based 行列号
  related: RelatedLocation[];          // 关联位置（每项含 key + params + location，如 "symbol_renamed_here"）
}
```

前端 / Node CLI 根据 `i18n.defaultLocale`（或环境变量 `LC_ALL`/`LANG`）查找 `key` 对应模板并代入 `params` 展示，找不到时优雅回退至 `fallback_message`。
