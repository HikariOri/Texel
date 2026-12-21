# Texel Markdown 语法规范（Texel v2）

> 权威依据：[ADR 0050](../adr/0050-v2-rust-engine-and-node-ssg.md) · [配置与内容组织](CONFIG_SPEC.md) · [IR 契约](IR_SPEC.md)  
> 本规范定义 Texel v2 支持的 Markdown、数学环境、Callout、引用、表格、图组、嵌入媒体与结构标题规则。v1 的 `\include{...}` 与 `book.toml` 标题校验已废除。

---

## 1. 词法与兼容

- UTF-8 编码，同时支持 CRLF/LF；所有诊断 span 指原始字节范围。
- 兼容 CommonMark + GFM（表格、任务列表、删除线、脚注）。正文支持配对、无属性的 `mark`、`kbd`、`sup`、`sub`、`u` 行内标记和 `br` 换行。块级 `details` 仅允许可选的 `open`，要求首个子元素为无属性的纯文本 `summary`。用空行隔开摘要、Markdown 正文和闭标签。其他原始标签及不受支持的属性按文本转义。转义文本、代码块和行内代码不参与匹配。见 [ADR 0063](../adr/0063-reader-semantics.md)。
- 脚注按页内首次引用顺序编号。重复引用复用编号，各自有独立的回跳目标。
- 尖括号邮箱自动链接如 `<notes@example.org>` 生成 `mailto:` 目标。任务项开头的 `[ ]`、`[x]` 或 `[X]` 对应只读的未完成或已完成状态。参见[语法对照示例](../../examples/playground/books/syntax/index.md)。
- 所有 Texel 扩展语法必须在 fenced code、inline code、数学公式与转义字符之外识别。
- 自定义 fenced block 仅允许出现在顶层及其他自定义块的直属内容中；列表/引用块内部嵌套自定义块报 `E0104`（普通 Markdown 列表与引用在自定义块内可正常使用）。
- **解析约束**：先扫描保护区（code fence、inline code、math、转义），再由有栈扫描器切分自定义块，最后解析普通 Markdown 并映射原始字节偏移；禁止全局正则替换 Markdown。

---

## 2. YAML Frontmatter 与结构标题规则（Texel v2）

博客支持单路径分类、系列排序、摘要别名、封面和展示开关，详见 [CONFIG_SPEC §3](CONFIG_SPEC.md)。字段错误使用原始 UTF-8 字节范围，系列序号冲突附前一处位置。

### 2.1 通用原则
- 文件顶部支持标准 YAML Frontmatter（`---` 包裹），解析后移除正文前导块并保留原始字节偏移，确保后续行号诊断准确。
- **章是最小单文件单位**（不再支持 `\include{...}` 或将一章拆成多个 section 文件）。

### 2.2 各文件形态的标题层级与一致性校验

| 文件类型 | Frontmatter `title` | 正文 `#`（H1）规则 | `##` 及以下 |
| --- | --- | --- | --- |
| **博客文章** (`blogs/<slug>/index.md`) | **必填** | **必须**在正文开头提供唯一 `#`，且纯文本必须与 Frontmatter `title` 一致，否则报 `E0105` | `##` 起为文章节标题，禁止跳级 |
| **书籍入口** (`books/<slug>/index.md`) | **必填** | 可选；若正文出现 `#`，须与 Frontmatter `title` 一致，否则报 `E0105` | 正文作为书序/简介 |
| **Part 入口** (`books/<slug>/<part>/index.md`) | **必填** | 可选；若正文出现 `#`，须与 Frontmatter `title` 一致，否则报 `E0105` | 正文作为 Part 导读 |
| **原子单章** (`*.md`) | **可选** | **必须**在正文开头提供唯一顶层 `#` 作为**章标题**；若 Frontmatter 同时写了 `title`，两者必须一致，否则报 `E0105` | 顶层 `##` 固定开启**节（Section）**，`###` 起为子节，禁止跳级 |
| **Notebook 单章** (`*.ipynb`) | 可选（无 `#` 时必填） | 首个 Markdown cell 的顶层 `#` 作为章标题；若 Frontmatter/元数据同时提供 `title`，须一致 | 顶层 `##` 开启节 |
| **关于页** (`about/index.md` / `about.md`) | 可选 | 若两者同时存在须一致，否则报 `E0105` | `##` 起为节标题 |

- 顶层 `##` 节标题可尾随 `{#sec-custom}` 声明显式 ID；省略时自动生成 `sec-<章 ID>-<从 1 开始的节序号>`。
- 标题正文不要手写编号，编号全部由 Rust 编译引擎按配置自动分配。

---

## 3. 自定义块语法

```ebnf
open = colon-run, space, kind, [space, attrs], newline ;
close = colon-run, newline ;
colon-run = ":::", {":"} ;
kind = letter, {letter | digit | "-"} ;
attrs = "{", {space | newline}, attribute, {whitespace, attribute}, "}" ;
attribute = "#", id | key, "=", (quoted | bare) ;
id = letter, {letter | digit | "_" | "-"} ;
quoted = '"', {escaped | ordinary}, '"' ;
```

- `kind`、`key`、`id` 为 ASCII；ID 全作品内唯一（跨作品通过 `work-id::object-id` 引用）。
- 嵌套块要求外层 fence 冒号数量严格多于内层，闭合长度须精确匹配。未闭合报 `E0101`，重复属性报 `E0102`，未知/非法属性报 `E0103`。

```markdown
:::: theorem {#thm-ftc title="牛顿—莱布尼茨公式" depends-on="def-continuity"}
若 $f$ 连续且 $F'=f$，则

$$
\int_a^b f(x)\,dx = F(b) - F(a)
$$ {#eq-ftc}

::: proof {of="thm-ftc"}
证明正文。
:::
::::
```

内置数学环境：`definition`、`theorem`、`lemma`、`corollary`、`proposition`、`axiom`、`conjecture`、`example`、`counterexample`、`exercise`、`remark`、`property`、`algorithm`、`assumption`、`notation`、`identity`、`proof`、`solution`（可在 `texel.config.ts` 的 `environments` 中声明式扩展）。默认 `proof`、`solution`、`remark`、`assumption`、`notation` 不编号，其余默认编号。公共属性含 `id`、`title`、`numbered`、`depends-on`、`related-to`、`derives-from`、`generalizes`、`specializes`、`illustrates`、`contradicts`、`of`（`proof` 专用）。

---

所有数学环境含自定义环境均支持可选 `fold=none|open|closed`。默认 `none`。折叠只控制正文可见性，标题、编号和引用目标保持不变。

## 4. Callout 提示块

支持两种等价语法，统一降级为语义 IR `BlockIr::Callout`：

1. **引用块语法**：首行形如 `> [!type][+|-] [可选行内标题]`。`+` 默认展开可折叠，`-` 默认收起可折叠，省略则不可折叠；省略标题时由前端按语言包回退默认标题。转义 `> \[!note]` 保持为普通引用块。
2. **容器语法**：`::: callout {type="note" title="..." fold="none|open|closed"}`，支持嵌套数学环境、表格、图组等自定义块。

内置 11 种语义类型（大小写不敏感）：`note`、`tip`（别名 `hint`）、`info`、`important`、`warning`（别名 `caution`）、`danger`（别名 `error`）、`question`（别名 `faq`）、`abstract`（别名 `summary`）、`success`（别名 `check`）、`example`、`quote`。未知类型、缺少 `type` 或非法 `fold` 值均报 `E0103`。

---

## 4.5 多标签页内容块（`tabs` / `tab`）

支持使用嵌套冒号围栏编写多标签页切换内容（外层冒号须严格多于内层），统一降级为纯数据 `BlockIr::Tabs`（见 [ADR 0053](../adr/0053-v2-multi-tab-blocks.md)）：

```markdown
:::: tabs {#tabs-install sync="pkg"}
::: tab {title="pnpm"}
```bash
pnpm add -D texel
```
:::

::: tab {title="npm"}
```bash
npm install -D texel
```
:::
::::
```

- `tabs` 支持可选 `#id`、`sync="<组名>"`（同组联动并持久化）、`default=<从 0 开始的整数或 key/title>`（默认首项）及关系属性。数字必须小于标签数，旧版数字减一。直接子块必须非空且全部为 `::: tab`。
- `tab` 仅允许位于 `tabs` 内，必填非空 `title="..."`（支持行内格式与公式），可选 `key="..."`；内部支持任意块级内容（代码、公式、环境、表格、图片、引用与文献），空 `tabs`、孤立 `tab` 或非法属性均报 `E0103`。

---

## 5. 数学公式

- 行内 `$...$`（开符后、闭符前不可空白；`\$` 转义为字面量；禁止跨行）。
- 行间独占行 `$$ ... $$`，闭符后可附 `{#eq-id title="可选标题" numbered=false}`。
- 默认全部行间公式编号，行内不编号。支持 `aligned`/`cases`/`matrix` 等 KaTeX 与 MathJax 公共子集；禁止 TeX 自带 `\label`/`\tag`/`\ref`。
- 数学 TeX 必须从原始 source span 去除定界符取得，防止 GFM 对表格内 `\|` 的提前反转义（见 [ADR 0002](../adr/0002-parser-offsets.md)）。

---

## 6. 交叉引用与文献引用

- 简写引用：`@thm-ftc`（仅在词边界识别；邮箱、URL、代码内不解析；`\@` 转义为字面量）。
- 显式引用：`@ref(thm-ftc, text="自定义")`、`@ref(eq-ftc, format="number")`、`@refs(thm-ftc, def-continuity)`。
- 跨作品引用：显式 `@ref`、`@refs` 与显式关系属性支持 `work-id::object-id`；定义 ID 与简写 `@id` 不允许限定名。
- 文献引用：`[@rudin1976, pp. 8-10; @other]`，与对象引用命名空间独立；可通过独立块 `::: bibliography` 指定参考文献渲染位置。

---

## 7. 表格（三线表与普通表格）

普通 GFM 表格自动编号；具名或需单独配置样式的表格使用 `::: table` 容器（内部恰包含一个 GFM 表格）：

```markdown
::: table {#tbl-derivatives caption="导数" style="normal"}
| 函数 | 导数 |
|---|---|
| $x^2$ | $2x$ |
:::
```

- 可选属性 `style` 接受 `"three-line"` 或 `"normal"`（支持裸标识符，可省略 `#id` 与 `caption`），非法值报 `E0103`。
- **职责分离**：Rust 仅校验 `style` 合法性并将其作为纯元数据写入 `BlockIr::Table.meta.attrs.style`；前端渲染 `<TableBlock>` 时按“单表属性 > `texel.config.ts` 中 `reader.table.style` > 默认 `three-line`”决定视觉样式。
- 列对齐遵循 GFM 的 `:---`、`:---:`、`---:` 规则。

---

## 8. 图片、图组与媒体嵌入

- 独立行 Markdown 图片作为 Figure，可尾随 `{#fig-area width="80%" align="center" caption="面积"}`；支持 `png`/`jpg`/`jpeg`/`webp`/`svg`/`gif`（SVG 强制净化），路径相对源文件且必须在项目根内。
- 多图排版使用 `::: figure-group {#fig-cmp columns="1fr 1fr" areas="..." gap="16px" caption="..."}`（`columns` 支持整数 1–6 或 `fr` 权重，`areas` 须为合法矩形区域）。
- 本地视频使用保留容器：

```markdown
::: embed {#fig-wave type="video" src="../assets/wave.webm" poster="../assets/cover.png" title="正弦行波" caption="沿水平方向传播的波" width="80%"}
:::
```

本地视频仅允许项目根内相对路径的 `.mp4` 与 `.webm`（校验文件头标记），与 YouTube 共用视频计数器。Sketchfab 独立使用模型计数器，Desmos 与图片、图组共用图计数器。所有类型都支持交叉引用与 numbered=false。

外部媒体复用空 embed 容器，必须提供非空 title，禁止 poster。type 为 sketchfab 时 src 是 32 位十六进制 ID，youtube 为 11 位 ASCII 字母数字、下划线或连字符，desmos 为 https://www.desmos.com/calculator/{id} 或 https://www.desmos.com/3d/{id}，仅允许 ASCII 字母数字 ID 与可选 ?embed。非法输入报 E0103。参见 [ADR 0055](../adr/0055-provider-embeds.md)。
