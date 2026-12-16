# Texel Markdown v1
阶段合同：M5 已完整实现普通 Markdown/GFM、内置及 `[environments]` 声明式自定义数学环境、数学语法、多页编号、交叉引用、显式关系属性、三线表（普通及 `::: table`）、图片与 `::: figure-group`、BibTeX/CSL 文献引用与 `::: bibliography` 及 Notebook Markdown 输出。详见 ADR 0007–0011。
## 词法与兼容
UTF-8；CRLF/LF 均支持；源 span 指原始字节。CommonMark + GFM tables、task lists、strikethrough、footnotes；raw HTML 默认作为文本。扩展必须在 fenced code、inline code、math 和转义字符之外识别。MVP 自定义 fenced block 仅顶层及其他自定义块的直属内容，禁止列表/引用内自定义块（明确报 E0104），普通 Markdown 列表与引用仍可使用。
## 块语法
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
kind/key/id 使用 ASCII，小写 ID，ID 全局唯一。属性值双引号 JSON 转义；bare 仅数字、true/false、ASCII 标识符。重复属性、未知属性报错（扩展注册可定义）；属性块可跨行，其他文本不得出现在开闭 fence 同行。嵌套要求外层 fence 更长，例如四冒号包三冒号，结束长度必须精确相等。未闭合报错，解析恢复到 EOF。外层块内 Markdown 正常解析。
```markdown
:::: theorem {#thm-ftc title="牛顿—莱布尼茨公式" depends-on="def-continuity"}
若 $f$ 连续且 $F'=f$，则

$$
\int_a^b f(x)\,dx=F(b)-F(a)
$$ {#eq-ftc}

::: proof {of="thm-ftc"}
证明正文。
:::
::::
```
环境：definition/theorem/lemma/corollary/proposition/axiom/conjecture/example/counterexample/exercise/remark/property/algorithm/assumption/notation/identity/proof/solution。默认 proof、solution、remark、assumption、notation 无编号；其他默认编号（计数器见 NUMBERING）。公共属性 id、title、numbered、depends-on、related-to、derives-from、generalizes、specializes、illustrates、contradicts、of（proof）；引用关系逗号分隔去空白。无 ID 对象仍可编号但不可被作者引用。proof of 可引用前后任何 theorem 类对象。
## 标题与结构
文件第一条 H1 可作为页面标题，若存在必须与 book.toml section.title 相同，否则 E0105；配置负责 Part/Chapter/Section 编号。H2–H6 映射 subsection 层级，禁止跳级；可尾随 {#sec-detail} 显式 ID。标题正文不写数字。
## 数学
行内 $...$（开符后、闭符前不可空白；转义美元为文本；不得跨行）；行间独占行 $$ 开始及 $$ 结束，结束可附 {#eq-id title="可选标题" numbered=false}（ID、title 与 numbered=false 可同时存在；title 用于搜索、悬浮预览、反链与图谱，不影响正文公式排版）；未闭合报错。默认全部 display 编号，inline 不编号。支持 aligned/cases/matrix 等两个引擎公共子集；align 单组编号 MVP：用 aligned，禁止 TeX 自带 label/tag/ref 与自动 numbering；多行独立编号后续通过显式 equation-group 扩展。数学文本不做 Markdown 引用扫描。
## 引用
普通语法 @thm-ftc，仅在边界（前非 ASCII 字母数字/_/@，后完整 ID）；邮箱、URL、代码不解析，\@ 为字面量。显式 @ref(thm-ftc, text="自定义")、@ref(eq-ftc, format="number")、@refs(thm-ftc, def-continuity)。文献使用 [@rudin1976, pp. 8-10; @other]，与普通引用独立命名空间。错误目标不静默降级。
## 表格（三线表与普通表格）
普通 GFM table 自动编号；具名表使用容器，恰一个 GFM table，不允许额外正文。
```markdown
::: table {#tbl-derivatives caption="导数" style="normal"}
| 函数 | 导数 |
|---|---|
| $x^2$ | $2x$ |
:::
```
表格样式默认取项目/作品配置的 `[table].style`（默认 `three-line` 学术三线表，可选 `normal` 普通边框表格）；单表可在 `::: table` 上附加可选属性 `style="three-line"` 或 `style="normal"`（支持裸标识符，且可不写 `#id` 与 `caption`）单独覆写，非法值报 `E0103`（见 [ADR 0048](../adr/0048-table-style.md)）。caption 在表上；三线表为 top/bottom 2px、header 1px、无纵线，普通表格为完整单元格边框与自适应表头底色。列对齐遵循 GFM；行宽不一致按 GFM 规则。数学中竖线用 \vert 或 \|（M0 已验证）。数学 TeX 必须从原始 source span 去除定界符取得，不使用 GFM 解码后的事件文本：pulldown-cmark 会将表格中的 \| 解码成 |，但原始 span 保留反斜杠，见 ADR 0002。CSV、合并单元格、多级表头后续。
## 图片
单独一行 Markdown image 作为 Figure，alt 用作默认 caption；可尾随 {#fig-area width="80%" align="center" caption="面积"}。正文内 image 不编号；路径相对源文件，必须在根内。默认图题在下。只允许 png/jpg/jpeg/webp/svg/gif（SVG 净化）。
```markdown
::: figure-group {#fig-comparison columns="1fr 1fr 1fr" areas="a a b; a a c" gap="16px" caption="对比"}
![主图](a.svg){#fig-a area="a"}
![局部](b.svg){#fig-b area="b"}
![结果](c.svg){#fig-c area="c"}
:::
```
columns 可整数 1–6 或 1–6 个正数 fr 权重；areas 可选，各行用 ; 分割且列数一致，区域必须矩形、每图唯一且无未使用区域；缺省按文档顺序排；layout 是 columns 的别名，两者同时出现报错。gap 0–64px；width 1–100%；align left/center/right。窄屏降为单列、保持源顺序；组标题和子标题分别编号，子图可引用。
## 文献位置
::: bibliography 独立块闭合；全书 scope 默认生成 references.html；若显式放置则全书仅一处，生成该处作为目标。chapter scope 每章独立，见 REFERENCE。
## 解析约束
先用保护区扫描找到 code fences、inline code、math、转义和 Markdown 容器边界；自定义块由有栈的 scanner 切分，再用 Markdown 库解析普通内容，映射原始 offsets；不要全文件正则替换。解析器 fixture 覆盖嵌套、CRLF、中文、转义、属性字符串中括号、引用/链接冲突。

## M7–M10 多作品出版

显式 @ref、@refs 和语义关系目标可用 work-id::object-id，两个分量各自满足现有 ID 语法。定义 ID 和简写 @id 不允许限定名。

[使用示例](../manual/09-publication.md)

三线表的默认列在 HTML 中以行首为基准对齐表头和数据。明确的 :---、:---:、---: 同时决定该列表头和数据的左、中、右对齐。

## v2 书籍的章与节标题

以下规则适用于 [v2 书籍正文](CONFIG_SPEC.md#v2-书籍正文)。整章 Markdown 的首个块必须为 H1，后续顶层 H2 开启新节。可有导言或仅写章正文。分节文件的首个块必须是 H2，文件内禁止第二个 H2 或 H1。H1 和 H2 必须在顶层，代码块内的字面文本不参与划分。节内标题从 H3 开始，禁止跳级。

结构标题取行内纯文本，去除首尾空白后不得为空，与清单同时声明时逐字比较。可选 `{#id}` 必须匹配清单中的对应 ID。单文件章 H2 未写 ID 时使用 `sec-<章 ID>-<从 1 开始的节序号>`。层级或标题冲突报 E0105，主位置指向 Markdown，标题文字冲突的 related 指向 TOML 标题值。重复 ID 报 E0202。

## 分层引入

`\include{path.md}` 在顶层顶格独占一行。路径非空，不含大括号，右花括号后仅可有空白。路径相对指令所在文件，按项目的 POSIX 相对路径规则校验，不允许 `.`、`..`、绝对路径、输出目录或跨根访问。代码、公式和行内文字中的示例不展开。

- Part 文件可先写与清单一致的 H1，随后至少一条指令，每条引入一章。各章取其 H1 的纯文本和显式 ID，省略 ID 时生成 `ch-<Part ID>-<章序号>`。
- 章文件的 H1 和可选导言之后，可以连续引入独立节文件，不能再混写顶层 H2 或在指令间、末尾添加正文。节名和 ID 取自 H2，缺省 ID 规则同单文件章。序号在父项下从 1 开始。
- 节文件不允许继续引入。指令不会执行 Notebook。语法错误、使用位置不合法、目标缺失、重复或循环引入、非法路径报 E0106。标题不合规报 E0105，指向实际文件。

## 本地视频嵌入

```markdown
::: embed {#fig-wave type="video" src="../wave.webm" poster="../cover.png" title="正弦行波" caption="沿水平方向传播的波" width="80%"}
:::
```

`embed` 是保留容器。首版要求 `type="video"`、非空 `src` 且块内无正文。可选 `poster`、`title`、`caption`、ID、`numbered`、`width`、`align` 和图的关系属性。未知类型、非法属性或非空正文报 E0103。宽度接受 1% 至 100% 的整数百分比，对齐接受 left、center、right，非法布局报 E0701。播放器名称优先使用 title，图注优先使用 caption，缺省时取 title。共享图编号与引用规则，支持 `numbered=false`。

路径相对于声明所在源文件，归一化后必须在项目内且与输出目录分离。拒绝远程 URL、绝对路径、符号链接及重解析点。视频仅允许 .mp4 与 .webm，封面遵守图片规则。路径、资源或文件头错误报 E0702。示例见[行波](../../tests/m27/fixture/notes/wave.md)。

## Callout 提示块（M31）

支持两种等价语法，统一降级为语义 IR `BlockKind::Callout`（见 [ADR 0045](../adr/0045-callout.md)）：

1. **引用块语法**：首行形如 `> [!type][+|-] [可选行内标题]`。`+` 为默认展开的可折叠块，`-` 为默认收起的可折叠块，省略则不可折叠；省略标题时按文档语言自动显示本地化默认标题。支持行内公式、交叉引用、文献、代码、列表与嵌套 Callout；转义 `> \[!note]` 保持为普通引用块。
2. **容器语法**：`callout` 为保留容器，接受属性 `id`、`type`（必填）、`title`（可选，支持行内格式与公式）、`fold`（可选：`none` / `open` / `closed`）及显式关系属性，可在块内嵌套 `::: theorem`、`::: table`、`::: figure-group` 等自定义块。

内置 11 种类型（大小写不敏感）：`note`、`tip`（别名 `hint`）、`info`、`important`、`warning`（别名 `caution`）、`danger`（别名 `error`）、`question`（别名 `faq`）、`abstract`（别名 `summary`）、`success`（别名 `check`）、`example`、`quote`。未知类型、缺少 `type` 或非法 `fold` 值均报 `E0103`。Callout 默认不自动编号，容器写法带 `#id` 时可被 `@ref` 引用并进入符号表与知识图谱。
