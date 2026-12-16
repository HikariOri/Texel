# Semantic and Resolved IR v1
M5 实现完整多页 `BookIr` 与 `ResolvedBook`（`symbols`/`numbers`/`refs`/`citations`/`bibliographies`/`graph`/`search`），支持 Notebook cells（`span.cell`）、`Output`、`Table`/`Figure`/`FigureGroup`/`Bibliography`、声明式自定义环境属性（`meta.custom_attrs`）、内容哈希 `AssetId` 与离线知识图谱/搜索索引。详见 ADR 0007–0011。
Semantic IR 消除具体语法差异；IR 所有对象 owned，serde 编码。schema_version=1；JSON snake_case，enum tagged kind，缺失 optional 为 null；外部工具只依赖公开 schema。内部 NodeKey 在单次构建内独一（section id + preorder ordinal），不是持久引用。
```rust
struct BookIr { schema_version: u32, parts: Vec<PartIr> }
struct PartIr { id: SymbolId, title: String, chapters: Vec<ChapterIr> }
struct ChapterIr { id: SymbolId, title: String, sections: Vec<SectionIr> }
struct SectionIr { id: SymbolId, title: String, source: SourceId, blocks: Vec<BlockIr> }
struct Meta { key: NodeKey, id: Option<SymbolId>, span: SourceSpan,
 title: Option<String>, numbered: bool, relations: Vec<Relation> }
enum BlockIr {
 Paragraph(Vec<InlineIr>), Heading { meta: Meta, level: u8 },
 Environment { meta: Meta, env: String, body: Vec<BlockIr> },
 Equation { meta: Meta, tex: String },
 Figure { meta: Meta, asset: AssetId, alt: String, caption: Vec<InlineIr>, layout: FigureLayout, embed: Option<Embed> },
 FigureGroup { meta: Meta, caption: Vec<InlineIr>, layout: GridLayout, figures: Vec<FigureIr> },
 Table { meta: Meta, caption: Vec<InlineIr>, header: Vec<Cell>, rows: Vec<Vec<Cell>> },
 Code(CodeIr), Output(OutputIr), Bibliography, List(ListIr), Quote(Vec<BlockIr>),
 Footnote(FootnoteIr), ThematicBreak
}
struct Reference { targets: Vec<SymbolId>, format: RefFormat, text: Option<String>, span: SourceSpan }
struct Symbol { id: SymbolId, key: NodeKey, kind: String, title: Option<String>,
 section: Option<SymbolId>, span: Option<SourceSpan>, number: Option<String>, href: String }
struct ResolvedBook { book: BookIr, symbols: BTreeMap<SymbolId,Symbol>,
 numbers: BTreeMap<NodeKey,String>, refs: Vec<ResolvedRef>, citations: Vec<ResolvedCitation>, graph: Graph }
```
InlineIr 同 AST inline 语义，引用规范化成 Reference；citation 与 reference 分离；Math 存原始 TeX。ResolvedRef 按 occurrence key（section + inline preorder）映射 label/href/target；不直接嵌 HTML。图题可含 inline，所有内部引用同等解析。AssetId 内容 sha256 + 扩展名，产物 assets/<hash>.<ext>。路径、布局、枚举在 lowering 时验证。
无 ID 但编号对象仍有 NodeKey 和 number；为 DOM 分配保留 auto-<section>-<ordinal> 锚点，禁止源 ID 使用 auto- 前缀。图谱仅显式 ID 对象和结构节点。
示例（简化投影）：
```json
{"id":"thm-ftc","kind":"theorem","title":"牛顿—莱布尼茨公式","number":"1.2.1","href":"pages/sec-integral.html#thm-ftc"}
```
不允许 ResolvedBook 带未解析引用发布；Check 可返回部分模型用于编辑诊断。IR snapshots 必须排序并不含绝对路径/时间。版本升级需 migration 或明确拒绝旧 schema；缓存可丢弃。

## M7–M10 多作品出版

v2 清单复用每作品 BookIr，扁平章节和文章在内部通过保留 part-texel-body、part-texel-post、part-texel-appendices 适配。文章使用 sec-texel-post。ResolvedRefItem 在未收录时增加 availability = "preview_only"，href 为空；正常跳转省略 availability。集合根 ir.json 是 ProjectIr v2，works 按清单展示顺序保存 id、title、article、prefix，prefix 指向作品目录。集合根 search/graph 使用限定 ID，作品内 IR 保持本地 ID。

[使用示例](../manual/09-publication.md)

## M11　按章布局

整章 AST 按顶层 H2 划分为多个 SectionIr，允许它们共享同一个 source。H1、H2 提升为章和节的结构标题，不重复存入 blocks。SectionIr 增加可选 `heading_span`，源位置沿用整份 Markdown 的 UTF-8 字节偏移。没有对应 Markdown 标题时省略此字段。引入指令在建立章节树时消费，不进入正文 IR。引入的节保留自己的 source 和 heading_span。章导言如有内容，使用 `auto-intro-<章 ID>` 内部节承载，位置取 H1。导言不占正式节号，不单独进入目录、图谱节点和搜索结果，导言文本归属章。

## M27　视频描述

独立图的 `embed` 缺省时仍为图片，序列化普通图时省略该字段。视频的 `embed` 为 `{"type":"video","poster":null}` 或带封面资源 ID 的同型对象。`asset` 指向视频，`alt` 保存播放器标题。沿用 figure 符号、编号和链接。使用 Rust 构造 `BlockKind::Figure` 的调用方需补充 `embed` 字段。

## M31　Callout 提示块

`BlockKind::Callout { callout_kind: CalloutKind, title: Vec<Inline>, fold: CalloutFold, children: Vec<BlockIr> }` 统一承载引用块 `> [!type][+|-]` 与 `::: callout` 容器两种语法。`callout_kind` 序列化为规范小写名（`note`/`tip`/`info`/`important`/`warning`/`danger`/`question`/`abstract`/`success`/`example`/`quote`），`fold` 为 `none`/`open`/`closed`；`title` 为空时由渲染器按文档语言回退到默认标题。不可折叠输出 `<aside class="tx-callout tx-callout-<kind>">`，可折叠输出原生 `<details>` 与 `<summary>`。见 [ADR 0045](../adr/0045-callout.md)。

## M33　表格样式配置

`BlockKind::Table` 新增可选字段 `style: Option<TableStyle>`（`TableStyle` 取 `"three-line"` 或 `"normal"`）。未在单表显式指定 `style`（或 Notebook `#| tbl-style`）时保持 `None` 并在 JSON 序列化中省略；渲染期按 `style.unwrap_or(config.table.style)` 生效，并在 `<table>` 输出 `class="tx-table tx-table-<style>"` 与 `data-table-style="<style>"`。见 [ADR 0048](../adr/0048-table-style.md)。
