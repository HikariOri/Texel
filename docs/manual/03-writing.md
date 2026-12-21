# 03 编写笔记

**简体中文** · [English](en/03-writing.md) · [日本語](ja/03-writing.md)

Texel 的 Markdown 是 CommonMark + GFM（表格、任务列表、删除线、脚注）加上下面的扩展。扩展不会在代码块、行内代码、数学公式中生效。

## 中文与数学排版

写成“用 Python 取 3 个样本，设 $f(x) = x$。”中文与英文、数字、行内公式之间建议留一个半角空格，中文标点紧跟前文。数字与单位可写成 `10 MB`，百分数写成 `20%`。保留代码、URL、引用目标和作者定义的符号。

行内公式的定界符内侧不能留空格。写 `$x$`，避免 `$ x $`。长推导可在同一组 `$$` 内用 `aligned` 对齐，保留闭合行的公式 ID。参见[完整排版规范和章节对照](../spec/TYPOGRAPHY.md)。

## 环境（自定义 fenced block）

```markdown
::: theorem {#thm-ftc title="牛顿—莱布尼茨公式" depends-on="def-continuity"}
正文，可含公式、列表等普通 Markdown。
:::

::: proof {of="thm-ftc"}
证明……
:::
```

- 内置环境：`definition theorem lemma corollary proposition axiom conjecture example counterexample exercise remark property algorithm assumption notation identity proof solution`。
- `proof solution remark assumption notation` 默认不编号，其余默认编号；`numbered=false/true` 可覆盖。
- 嵌套时外层 fence 要更长（四个冒号包三个冒号）。列表与引用内不能放自定义块（`E0104`）。
- 公共属性：`id`（用 `#id` 简写）、`title`、`numbered`、`of`（仅 proof）以及关系属性（见下）。

### 关系属性

逗号分隔多个目标：`depends-on`、`related-to`、`derives-from`、`generalizes`、`specializes`、`illustrates`、`contradicts`。它们生成知识图谱的边（见第 05 章）。

## 数学

- 行内：`$x^2$`（开符后、闭符前不能有空白，不跨行；字面美元写 `\$`）。
- 行间：独占一行的 `$$ … $$`；结束行可附 `{#eq-id title="可选标题" numbered=false}`（`title` 用于搜索、悬浮预览与图谱，不影响正文公式排版）。默认每个行间公式按章编号。可[按节重置或自定义格式](02-project.md#公式编号实测)。
- 多行对齐用 `aligned`，不要用 TeX 自带的 `label/tag`。
- 宏在 `texel.config.ts` 的 `math.macros` 声明，例如 `{ RR: '\\mathbb{R}' }`。

## 排版、折叠与标签页

正文可用 `<mark>重点</mark>`、`<kbd>Tab</kbd>`、`H<sub>2</sub>O`、`m<sup>2</sup>`、`<u>下划线</u>`、`<br>`。这些标签不接受属性。下面的摘要点击后展开，写成 `<details open>` 可默认展开。

```markdown
<details>
<summary>计算过程</summary>

面积为 $\pi r^2$。

</details>
```

数学环境也可使用 `fold=open` 或 `fold=closed`。不写或设为 `none` 时不折叠。打印时展开，跳转到折叠内容时自动打开对应的容器。

**迁移提示**　`tabs` 的数字 `default` 已改为从 0 开始。原来用 `default=2` 指向第二项，现在写 `default=1`。省略时仍选第一项，按 key 或标题选择无需改动。

## 自定义数学环境与提示块

在项目配置中注册数学环境，按语言指定显示名。下面的 `technique` 与定理共用计数器。

```ts
environments: {
  technique: {
    numbered: true,
    counter: 'theorem',
    attributes: { difficulty: { type: 'string', required: false } },
  },
},
i18n: { locales: { 'zh-CN': { env: { technique: '技巧' }, callout: { tip: '小窍门' } } } },
```

```markdown
::: technique {#tech-mod title="判断奇偶" difficulty="基础" fold=open}
只关注奇偶性时，可对 2 取模。
:::

::: callout {type=tip title="快速检查" fold=closed}
先用 0 和 1 检验结论。
:::
```

`difficulty` 进入元数据，当前主题不自动显示此字段。Callout 可通过 `i18n.locales` 改内置类型的默认标题，也可用 `title` 单独指定标题。仅增加词典项不会注册新的 Callout 类型。

## 引用

| 写法 | 含义 |
|---|---|
| `@thm-ftc` | 引用对象，显示 “定理 1.2.1” 之类（可前向、可跨页） |
| `@ref(thm-ftc, text="自定义文字")` | 自定义显示文本 |
| `@ref(eq-ftc, format="number")` | 只显示编号 |
| `@refs(def-a, def-b)` | 批量引用 |
| `[@rudin1976, pp. 8-10; @lang2002]` | 文献引用（独立命名空间） |
| `\@` | 字面 `@` |

目标不存在会报错，不会静默降级。

## 表格与图片

```markdown
::: table {#tbl-d caption="导数"}
| 函数 | 导数 |
|---|---|
| $x^2$ | $2x$ |
:::

![单位圆](../figures/circle.svg){#fig-circle width="40%" align="center" caption="单位圆"}

::: figure-group {#fig-g columns="1fr 1fr" gap="16px" caption="对比"}
![旋转](a.svg){#fig-a}
![缩放](b.svg){#fig-b}
:::
```

- 普通 GFM 表格也会自动编号；表格样式默认继承 `texel.config.ts` 中的 `reader.table.style`（默认 `'three-line'` 三线表，可统一设为 `'normal'` 普通表格），单表可通过 `::: table {style="normal"}` 或 `::: table {style="three-line"}` 单独覆写（可省略 `#id` 与 `caption`）。数学里的竖线用 `\vert` 或 `\|`。
- 独占一行的图片成为带编号的 Figure；路径相对当前源文件，必须在项目内。允许 png/jpg/jpeg/webp/svg/gif，SVG 会被净化。
- `figure-group` 支持 `columns`（1–6 或 fr 权重）、`areas`、`gap`（0–64px），窄屏自动单列；子图编号如 `2.3(a)`。

## 本地视频

```markdown
::: embed {#fig-wave type="video" src="../wave.webm" poster="../cover.png" title="Sine wave" width="80%"}
:::

@ref(fig-wave)
```

把视频与封面放在当前 Markdown 文件的上一级目录，确保都在项目根内。也可使用同目录文件名。视频支持 MP4 和 WebM，能否播放取决于浏览器和编码。封面可省略，沿用图片规则。播放器显示原生控件，不自动播放。

`title` 提供播放器名称，默认也用作图注。用 `caption` 单独设置图注，`width` 接受 1% 到 100% 的整数百分比，`align` 可选 `left`、`center` 或 `right`。视频参与图编号，附加 `numbered=false` 可关闭。保持块内为空。远程 URL、iframe 和自定义脚本均不支持。

## Callout 提示块

支持引用块与容器两种写法，均支持行内公式、交叉引用、文献、代码、嵌套及原生折叠（禁用 JS 仍可展开/收起）：

```markdown
> [!note]
> 省略标题时按文档语言自动显示默认标题，支持公式 $a^2 + b^2 = c^2$。

> [!tip]+ 默认展开的可折叠提示
> 点击标题栏可收起；把 `+` 改为 `-` 表示默认收起。

:::: callout {#cal-example type="warning" title="容器写法" fold="closed"}
容器写法支持 `#id` 与嵌套定理、三线表或图组。
::::
```

内置类型（大小写不敏感）：`note`、`tip`（`hint`）、`info`、`important`、`warning`（`caution`）、`danger`（`error`）、`question`（`faq`）、`abstract`（`summary`）、`success`（`check`）、`example`、`quote`。未知类型、缺少 `type` 或非法 `fold` 会报错 `E0103`。需要普通引用块且行首恰为字面 `[!note]` 时，写 `> \[!note]` 转义。

## 文献

在 `texel.config.ts` 配置 `bibliography.sources` 后引用即可，书籍默认生成 `references.html`，博客文章在文末自动附参考文献区。也可在某处放置一个空的 `::: bibliography` 块指定位置。未被引用的条目不输出。Texel 不联网获取 DOI。

## 标题

单章文件以 `#`（H1）作为章标题，`##`（H2）作为节标题，`###`–`######` 作为子节。层级不能跳级，可尾随 `{#sec-detail}` 指定 ID。标题编号由编译器生成。

更多书籍与博客组织见 [09 项目、书籍与博客](09-publication.md)。

## 嵌入交互媒体

独立空容器支持 Sketchfab 模型、Desmos 二维和三维图、YouTube 视频。提供非空标题，模型与视频填写 ID，Desmos 使用完整链接。仅点击按钮后连接第三方站点。离线、打印或禁止脚本时仍保留来源链接。不要粘贴 iframe 或 Hexo 标签。

~~~markdown
::: embed {type="sketchfab" src="25c098543a2d4f579bee56ba7d82b70d" title="3D model"}
:::

::: embed {type="desmos" src="https://www.desmos.com/calculator/4ssj1lzhvp?embed" title="Graph"}
:::

::: embed {type="desmos" src="https://www.desmos.com/3d/23cep9amn9" title="3D graph"}
:::

::: embed {type="youtube" src="M7lc1UVf-VE" title="YouTube demo"}
:::
~~~

Sketchfab 单独编号为「模型」，本地视频与 YouTube 共用「视频」编号，Desmos 与图片共用「图」编号。

~~~markdown
::: embed {type="youtube" src="M7lc1UVf-VE" title="Demo" numbered=false}
:::
~~~
