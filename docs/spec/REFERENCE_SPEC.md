# 引用与参考文献规范（Texel v2）

> 权威依据：[ADR 0050](../adr/0050-v2-rust-engine-and-node-ssg.md) · [IR 契约](IR_SPEC.md)

## 1. 符号命名空间与对象引用

- 同一作品内全部结构与语义对象共享单一 ID 命名空间；跨作品引用采用限定名 `<work-id>::<object-id>`（文献 `bib` key 独立命名空间）。
- ID 规则：ASCII 小写 `^[a-z][a-z0-9_-]*$`；推荐语义前缀 `thm-`/`def-`/`eq-`/`fig-`/`tbl-`/`part-`/`ch-`/`sec-`（不作为类型推断依据，前缀不匹配报 `W0203`）；`auto-` 为系统保留前缀。
- 支持前向引用与跨章/跨作品引用：Rust 引擎先收集全部符号再统一解析。
- 诊断码：`E0201` 目标不存在（附最多 3 个近似 ID 候选）、`E0202` ID 重复（同时指向两处位置与改名建议）、`E0204` `proof of` 指向非定理类、`E0205` 对未编号对象使用 `format="number"`、`E0206` 非法 ID。数学 TeX 原生 `\ref`/`\label` 禁止充当引用机制。

### 前后端分工（零 HTML、全前端 i18n）
- **Rust 编译引擎**：在 `site-ir.json` 的 `InlineIr::Ref` 中仅输出逻辑目标（`target_id`、`target_work`、`target_page`、`target_anchor`、`target_kind`、`number`、`title`、`availability`），**不拼装 `.html` 路径，也不硬编码中文/英文展示词**。
- **React SSG 前端**：
  - 将逻辑目标映射为相对 URL（并自动处理跨页与页内 `#anchor`）；
  - 按前端 i18n 字典格式化展示标签（如中文 `定理 1.2.1`、`公式 (1.1)`、`图 1.1(a)`、`第 1 章`，英文 `Theorem 1.2.1` 等）；
  - `format="number"` 仅渲染纯数字；`text="..."` 优先覆盖显示文本（两者互斥）；`@refs(...)` 按输入顺序逐项可点击并以当前语言分隔符连接；
  - 悬停预览与反向链接直接消费 `site-ir.json` 中的结构化 `previews` 与 `backlinks`，禁止递归嵌套预览，禁止执行 Notebook。

## 2. 文献引用与 CSL（Hayagriva）

- BibTeX 源按 `texel.config.ts` 或作品 Frontmatter `bibliography` 声明顺序读取（项目根内相对路径，禁止联网拉取 DOI）。
- 文献 key 区分大小写；重复 key 报 `E0402`，引用缺失 key 报 `E0401`。
- 引用组语法：`[@key, pp. 8-10; @key2]`；locator（`p.`/`pp.`/`ch.` 等）直接交由 Hayagriva CSL 处理器排版，不手动拼接。
- 结构化定位信息与 `keys` 顺序一致，未写定位的条目为 null。全组无定位时省略 `locators`。悬浮预览逐条显示文献和作者所写的页、页码范围或章号，正文仍采用 CSL 的格式、排序和压缩规则。
- 风格与地区：内置支持 `gb-t-7714-2015-numeric`、`apa`、`ieee` 及项目内自定义 `.csl` 文件；`bibliography.locale` 传入 Hayagriva。内置 CSL 语言数据解码失败报 `E0002` 并阻断发布（见 [ADR 0043](../adr/0043-csl-locales.md)）。
- 作用域：`scope = "book"` 全书统一汇总参考文献；`scope = "chapter"` 每章独立汇总。同一 scope 最多一个显式 `::: bibliography` 块；未引用条目默认不输出。
- **结构化输出**：Rust 将 CSL 排版结果序列化为 `StyledSpan[]`（含斜体/粗体/上下标/安全链接）写入 `site-ir.json`，绝不向前端透出原始未转义 HTML 字符串；文献在图谱中以独立节点 `bib:<key>` 表示。

媒体引用由目标类型决定名称。Sketchfab 使用 model，本地视频与 YouTube 使用 video，Desmos 使用 figure。旧 fig- 前缀对三类媒体都有效。
