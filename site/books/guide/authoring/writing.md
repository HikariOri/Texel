---
id: ch-writing
---

# Markdown 与数学写作语法

简体中文 · @ref(guide-en::ch-writing, text="English") · @ref(guide-ja::ch-writing, text="日本語")

Texel 的标记语言基于 **CommonMark + GFM**（三线表、删除线、任务列表、脚注、自动链接），并在此基础上扩展了数学环境块、公式编号、语义交叉引用、文献引用与多图布局。所有 Texel 扩展在围栏代码块、缩进代码块、行内代码与数学公式内部均自动关闭保护，不会发生误解析。

## 中文与数学排版 {#sec-writing-typography}

把“用Python取3个样本”写成“用 Python 取 3 个样本”。中文和行内公式之间也建议留空格，例如“设 $f(x) = x$，求曲线下的面积。”中文标点紧跟前文。数字与单位可写成 `10 MB`，百分数写成 `20%`。

行内公式写 `$x$`，定界符内侧不能留空格。长推导需要共用一个编号时，在同一组 `$$` 内用 `aligned` 对齐，保留闭合行的公式 ID。代码、链接目标、引用参数和作者定义的符号保持原样。

## 数学环境（自定义围栏块） {#sec-environments}

使用三个及以上冒号 `:::` 编写数学环境块，开头行可附带花括号属性块 `{#id title="..." ...}`：

```markdown
::: theorem {#thm-ftc title="牛顿—莱布尼茨公式" depends-on="def-continuity,def-derivative"}
设 $f$ 在闭区间 $\left[a, b\right]$ 上连续且 $F' = f$，则

$$
\int_{a}^{b} f\left(x\right) \, \mathrm{d}x = F\left(b\right) - F\left(a\right)
$$ {#eq-ftc title="微积分基本定理公式"}
:::

::: proof {of="thm-ftc"}
由导数定义与中值定理即可得证。$\square$
:::
```

- **嵌套规则**：嵌套自定义块时，外层冒号数量必须严格多于内层（例如外层用 `::::`，内层用 `:::`），见 @ref(notes::thm-squeeze) 的实际效果。
- **结构限制**：不能在 Markdown 列表或引用块（`>`）内部嵌套自定义块（`E0104`），以保持块级语义清晰。
- **公共属性**：`#id`（`id="..."` 的简写）、`title`、`numbered=true/false`、`of`（仅限 `proof` 环境）以及关系属性。

::: table {#tbl-builtin-envs caption="Texel 18 种内置数学环境及其默认编号与语义色族"}
| 环境类型 | 中文显示名 | 默认编号 | 语义色族 |
|:---|:---|:---:|:---|
| `definition` / `axiom` / `notation` / `assumption` | 定义 / 公理 / 记号 / 假设 | 定义、公理编号 | 概念设定（青绿） |
| `theorem` / `lemma` / `corollary` / `proposition` / `property` / `identity` | 定理 / 引理 / 推论 / 命题 / 性质 / 恒等式 | 全部编号 | 核心结论（学术蓝） |
| `example` | 例 | 编号 | 实例演示（翠绿） |
| `algorithm` | 算法 | 编号 | 算法过程（典雅紫） |
| `exercise` | 习题 | 编号 | 练习题目（琥珀橙） |
| `conjecture` / `counterexample` | 猜想 / 反例 | 编号 | 开放与警示（玫瑰红） |
| `proof` / `solution` / `remark` | 证明 / 解答 / 注 | 不编号 | 辅助推导（中性灰） |
:::

## 显式语义关系属性 {#sec-relations}

在环境属性块中可以声明对象之间的逻辑关系（多个目标用逗号分隔），编译器会据此构建彩色知识图谱与反向链接：

::: table {#tbl-relations caption="Texel 支持的全部显式与隐式关系类型"}
| 属性 / 写法 | 图谱边类型 | 中文语义标签 | 说明 |
|:---|:---|:---|:---|
| `depends-on="a,b"` | `depends_on` | 依赖于 | 逻辑前置依赖（成环时给出 `W0601` 警告） |
| `of="thm-x"` | `proves` | 证明了 | 仅用于 `proof`，指向被证明的定理类对象 |
| `illustrates="def-x"` | `illustrates` | 举例说明 | 例子或算法对概念的具体诠释 |
| `derives-from="thm-x"` | `derives_from` | 推导自 | 直接推演来源 |
| `generalizes="thm-x"` | `generalizes` | 推广了 | 更一般的推广结论 |
| `specializes="thm-x"` | `specializes` | 特化了 | 特殊情形 |
| `contradicts="conj-x"` | `contradicts` | 反驳了 | 反例对猜想的否证 |
| `related-to="id-x"` | `related_to` | 相关于 | 一般主题关联 |
| 正文 `@id` / `[@bib]` | `references` / `cites` | 引用了 / 文献引用 | 由正文交叉引用与文献引用自动生成 |
:::

## 数学公式与自定义宏 {#sec-math-syntax}

- **行内公式**：使用 `$...$`，开符后与闭符前不能有空白且不跨行；字面美元符号写作 `\$`。
- **行间公式**：使用独占一行的 `$$` 包裹；闭合行可附加属性 `{#eq-id title="可选名称" numbered=false}`。
  - 每个行间公式默认自动编号；不需要编号时附加 `{numbered=false}`。
  - 可选 `title="..."` 会展示在离线搜索结果、悬浮预览与知识图谱中，而不干扰正文右侧公式编号排版（例如 @ref(notes::eq-geom)）。
- **多行对齐与矩阵**：使用 `\begin{aligned}...\end{aligned}`、`cases`、`pmatrix`、`bmatrix`、`vmatrix` 等标准环境；禁止在公式内手动书写 `\label`、`\tag` 或 `\ref`（编号一律交由 Texel 编译器管理）。
- **自定义宏**：在 `texel.config.ts` 的 `math.macros` 中声明后，即可在所有页面直接使用（例如本站已声明 `\RR`、`\NN`、`\ZZ`、`\eps`）。

## 交叉引用与参考文献 {#sec-refs-cites}

::: table {#tbl-ref-syntax caption="交叉引用与文献引用语法速查"}
| 写法 | 渲染效果与用途 |
|:---|:---|
| `@sec-math-syntax` | 自动解析为带编号的链接（如 @sec-math-syntax），支持前向与跨页引用 |
| `@ref(notes::thm-ftc)` | 引用站点内另一部作品的对象，冒号前是作品 ID（如 @ref(notes::thm-ftc)） |
| `@ref(notes::def-limit, text="极限定义")` | 自定义显示文本（如 @ref(notes::def-limit, text="极限定义")） |
| `@ref(notes::eq-geom, format="number")` | 仅输出纯编号（如式 @ref(notes::eq-geom, format="number")） |
| `@refs(notes::def-limit, notes::def-continuity)` | 批量合并引用（如 @refs(notes::def-limit, notes::def-continuity)） |
| `[@rudin1976, pp. 83-90; @knuth1984]` | BibTeX 文献引用与定位符（独立命名空间） |
| `\@` | 输出字面 `@` 字符 |
:::

引用任何不存在的目标 ID 或文献键都会在编译阶段直接报错（`E0201` / `E0401`），并给出相近候选拼写建议。

## 嵌入本地视频 {#sec-embed-video}

```markdown
::: embed {#fig-wave type="video" src="../wave.webm" poster="../cover.png" title="Sine wave" width="80%"}
:::

@ref(fig-wave)
```

路径相对于当前 Markdown 文件，必须位于项目根内。使用浏览器支持的 MP4 或 WebM，封面可省略。块内留空，播放器默认不自动播放。暂不支持远程网址、iframe 或脚本。

`title` 是播放器名称，也是默认图注。可用 `caption` 单独设置图注，`width` 为 1% 到 100% 的整数百分比，`align` 支持 `left`、`center`、`right`。视频与图片共用编号，`numbered=false` 可关闭编号。

播放 @ref(fig-wave)，观察波峰的位置随时间如何变化。

::: embed {#fig-wave type="video" src="assets/wave.webm" poster="assets/cover.png" title="正弦行波" width="80%"}
:::

## 表格样式、单图与多图布局 {#sec-tables-figures}

Texel 默认将普通 GFM 表格与具名 `::: table` 均排版为学术三线表并自动编号；也可以在 `texel.config.ts` 的 `reader.table.style` 中统一切换为 `'three-line'` 或 `'normal'`，或在单个表格上用 `::: table {style="normal"}` / `style="three-line"` 单独覆写（Notebook 单元格支持 `#| tbl-style:`）。独占一段的图片自动成为带编号的 Figure，支持 `width`、`align`、`caption` 与点击灯箱放大。多张图片可通过 `::: figure-group` 组成网格布局，支持整数列数、`fr` 权重以及 CSS Grid 风格的 `areas`（详见 @ref(notes::fig-transforms) 与 @ref(notes::fig-md-pair)）：

```markdown
::: figure-group {#fig-transforms columns="1fr 1fr 1fr" areas="a a b; a a c" gap="16px" caption="网格区域布局"}
![左大图](../figures/circle.svg){#fig-ref-circle area="a"}
![右上图](../figures/rotate.svg){#fig-rotate area="b"}
![右下图](../figures/scale.svg){#fig-scale area="c"}
:::
```

- 图片路径必须位于项目目录内，允许 `png`、`jpg`、`jpeg`、`webp`、`svg`、`gif`；所有 SVG 均会经过严格净化，剔除脚本与非法实体声明。
- 标题禁止跳级。单章文件以 `#`（H1）作为章标题，`##`（H2）作为节标题，`###`–`######` 作为更深小节（章 Frontmatter 中 `title` 可选，但填写时必须与 `#` 一致）。标题行尾可附带 `{#sec-xxx}` 显式 ID 纳入目录与图谱。

## Callout 提示块 {#sec-callouts}

Texel 同时支持 Obsidian / GitHub 风格的引用块语法（`> [!type][+|-]`）与可嵌套 Texel 自定义块的 `::: callout` 容器语法，禁用 JavaScript 仍可原生折叠与阅读：

```markdown
> [!tip]+ 默认展开的可折叠提示
> 正文支持公式 $e^{i\pi}+1=0$、代码、交叉引用与嵌套 Callout；将 `+` 改为 `-` 默认收起。

:::: callout {#cal-demo type="warning" title="容器写法" fold="closed"}
容器写法支持 `#id` 与在内部嵌套定理、三线表或图组。
::::
```

> [!tip]+ 实际效果预览
> 这是一个默认展开的 Callout，标题与正文均支持行内公式 $e^{i\pi}+1=0$ 与浅色 / 深色主题自动适配。

内置 11 种语义类型（大小写不敏感）：`note`、`tip`（`hint`）、`info`、`important`、`warning`（`caution`）、`danger`（`error`）、`question`（`faq`）、`abstract`（`summary`）、`success`（`check`）、`example`、`quote`。未知类型、缺少 `type` 或非法 `fold` 均报 `E0103`；若需字面 `[!note]` 引用块可写 `> \[!note]` 转义。

## 多标签页内容块 {#sec-tabs}

使用外层 `:::: tabs` 与内层 `::: tab {title="..."}` 可在同一位置并排切换多语言代码、平台命令或多种解法。外层支持 `#id`、同组联动 `sync="<group>"`（自动跨组同步并记住偏好）与 `default=<0-based-index | key | title>`；内层必填 `title`，可选 `key` 用于跨组精确匹配：

```markdown
:::: tabs {sync="pkg"}
::: tab {title="pnpm" key="pnpm"}
`pnpm add -D texel`
:::
::: tab {title="npm" key="npm"}
`npm install -D texel`
:::
::::
```

:::: tabs {#tabs-install-demo sync="pkg"}
::: tab {title="pnpm" key="pnpm"}
```bash
pnpm add -D texel
```
:::
::: tab {title="npm" key="npm"}
```bash
npm install -D texel
```
:::
::::

标签页内可嵌套公式、代码块、表格与交叉引用（跳转到隐藏标签页中的锚点会自动切换到对应标签并高亮）；打印模式下会自动展开全部标签并显示标题。空 `tabs`、非 `tab` 直接子块、孤立 `tab`、缺少 `title` 或非法 `default` 均在编译期报 `E0103`。
