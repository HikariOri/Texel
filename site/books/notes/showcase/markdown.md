---
id: ch-markdown
---

# Markdown 与 GFM 全特性展示

本节集中展示 Texel 支持的全部 CommonMark、GFM 与 Texel 扩展排版特性，便于一次性检查不同主题与数学模式下的渲染效果：标题层级（H1–H6）、行内样式与链接、多语言围栏代码块与缩进代码块、多级有序/无序/混合/宽松/任务列表、嵌套引用块、分割线、普通与具名三线表、行内图片与单图/多图布局、脚注以及数学公式与富文本悬浮预览。

## 标题层级演示 {#sec-md-headings}

Texel 自动为各级标题生成层级编号，并禁止跳级（从 H1 依次递进至 H6）；所有带显式 ID 的标题均会自动收入页内目录与知识图谱。

### 三级标题 {#sec-md-h3}

三级标题可用于划分具体子主题，并在页内目录中按缩进展示。

#### 四级标题 {#sec-md-h4}

四级标题适用于展开细节说明或推导步骤。

##### 五级标题 {#sec-md-h5}

五级标题适合细分边界条件与特例。

###### 六级标题 {#sec-md-h6}

六级标题是最深层级的标准 Markdown 标题。

---

## 行内样式、链接与转义 {#sec-md-inline}

普通段落支持 **粗体**、*斜体*、***粗斜体***、~~删除线~~、~~**删除粗体**~~、行内代码 `cargo test --workspace` 以及包含字面反引号的行内代码 `` `texel build` ``。

硬换行演示（行尾使用反斜杠 `\`）：\
这一行紧接在 `<br>` 之后，仍在同一个段落内。

链接与行内图片演示：

- 行内链接：[CommonMark 规范](https://commonmark.org/ "CommonMark 官方规范")
- 引用式链接：[GFM 规范][gfm-spec] 与 [Texel 规范说明][commonmark-ref]
- 自动链接：<https://commonmark.org/>
- 行内图片（嵌入段落正文，不参与图编号）：行内图标 ![单位圆图标](assets/circle.svg) 可直接与文字混排。
- 转义与安全保护：金额 \$100、字面量 \@author、转义符号 \*非斜体\* 与 \`非代码\`、邮箱 texel@example.org，以及原始 HTML 标签 <span>安全转义文本</span> 与 <script>window.__demo_xss = 1</script> 都会按纯文本安全转义。

---

## 代码块与语法保护 {#sec-md-code}

### 多语言围栏代码块 {#sec-md-fenced-code}

Python 围栏代码块（带类型标注与数值积分实现）：

```python
from collections.abc import Callable


def trapezoidal(f: Callable[[float], float], a: float, b: float, n: int = 1000) -> float:
    """用复合梯形公式近似定积分。"""
    h = (b - a) / n
    total = 0.5 * (f(a) + f(b))
    for k in range(1, n):
        total += f(a + k * h)
    return total * h
```

Rust 围栏代码块（展示泛型、`Result` 与错误处理）：

```rust
pub fn safe_div(a: f64, b: f64) -> Result<f64, &'static str> {
    if b == 0.0 {
        Err("division by zero")
    } else {
        Ok(a / b)
    }
}
```

Shell / Bash 命令代码块：

```bash
texel check --project examples/textbook
texel build --project examples/textbook --renderer mathjax --math-mode static --theme default
```

TOML / JSON 配置代码块：

```toml
schema_version = 2

[math]
renderer = "mathjax"
mode = "static"
```

```json
{
  "renderer": "katex",
  "mode": "dynamic",
  "strict": true
}
```

### 无语言标记代码块与缩进代码块 {#sec-md-plain-code}

无语言标记的围栏代码块（目录结构示意）：

```
examples/textbook/
├── texel.config.ts
├── references.bib
└── books/
    └── notes/
        ├── index.md
        ├── analysis/
        │   ├── index.md
        │   ├── limits.md
        │   ├── derivative.md
        │   └── ftc.ipynb
        └── showcase/
            └── markdown.md
```

四空格缩进代码块（CommonMark Indented Code Block）：

    fn main() {
        println!("Hello from an indented code block!");
    }

### 代码块内的语法保护 {#sec-md-code-protection}

代码块内出现的 `:::` 环境、`$$` 公式、`@id` 交叉引用与 `[@key]` 文献引用均受保护，不会被 Texel 解析：

```markdown
::: theorem {#not-parsed title="代码块内不解析"}
$$E = mc^2$$
这里写 @thm-ftc 与 [@rudin1976] 均保持源码字面量。
:::
```

---

## 列表全类型展示 {#sec-md-lists}

### 无序列表与多级嵌套 {#sec-md-ul}

- 第一层无序项 A
  - 第二层无序项 A.1（支持行内代码 `vec![]` 与公式 $x^2 + y^2 = 1$）
    - 第三层无序项 A.1.a
    - 第三层无序项 A.1.b
  - 第二层无序项 A.2
- 第一层无序项 B

### 有序列表与自定义起始编号 {#sec-md-ol}

标准从 1 开始的有序列表：

1. 运行 `texel check` 检查语法、引用与编号。
2. 运行 `texel build` 生成静态 HTML 站点，动态公式需要访问 CDN。
3. 打开 `graph.html` 查看知识图谱与反向链接。

从指定序号（`5.`）开始的有序列表：

5. 第五步：切换到 `--math-mode static` 生成零 JS 依赖的静态公式。
6. 第六步：通过顶栏按钮切换浅色/深色主题与无衬线/衬线字体。

### 混合嵌套与宽松列表 {#sec-md-loose-lists}

1. 有序列表项可以包含多个段落、嵌套无序子列表、引用块与代码块。

   这是同一列表项下的第二段文字，说明宽松列表（Loose List）的排版间距。

   - 混合嵌套的无序子项一；
   - 混合嵌套的无序子项二。

   > 列表项内部的引用块：支持 **强调** 与行内公式 $\sin^2 \theta + \cos^2 \theta = 1$。

   ```python
   squares = [k * k for k in range(1, 6)]
   ```

2. 第二个有序列表项恢复紧凑排版，并与上一项保持清晰对齐。

### GFM 任务列表 {#sec-md-tasklist}

- [x] CommonMark 基础语法（标题、段落、强调、链接、图片、代码块、列表、引用块、分割线）
- [x] GFM 扩展语法（三线表、删除线、任务列表、脚注、自动链接）
  - [x] 支持嵌套任务项
  - [x] 支持在任务项中混排公式 $\mathrm{e}^{\mathrm{i}\pi} + 1 = 0$ 与代码 `--theme`
- [ ] 待读者扩展的自定义笔记章节

---

## 引用块与分割线 {#sec-md-quotes}

单段引用块：

> 数学是研究数量、结构、变化以及空间模型等概念的一门学科。

多段、嵌套与复合内容引用块：

> 第一层引用：可以在引用块中编写多个段落。
>
> > 第二层嵌套引用：常用于摘录引文中的注释或反驳。
> >
> > > 第三层嵌套引用：验证多层左边框缩进与层级层次。
>
> 引用块内同样支持列表、代码与公式：
>
> - 内联代码：`cargo clippy --all-targets -- -D warnings`
> - 行内公式：$\left\lvert x + y \right\rvert \leq \left\lvert x \right\rvert + \left\lvert y \right\rvert$

上方使用了 `---` 分割线，下方展示 `***` 水平分割线：

***

## 表格展示 {#sec-md-tables}

### 普通 GFM 自动编号表格 {#sec-md-gfm-table}

未包裹 `::: table` 的标准 GFM 表格同样采用学术三线表样式，并演示左对齐、居中、右对齐以及单元格内的代码、样式与公式：

| 特性 | 语法示例 | 渲染说明 | 编号 |
|:---|:---:|:---|---:|
| 行内代码 | `` `x + 1` `` | 等宽字体保护区 | 1 |
| 样式组合 | ~~旧~~ / **新** | 支持 *斜体* 与链接 [CommonMark][commonmark-ref] | 2 |
| 行内公式 | $\left\lvert x \right\rvert \leq 1$ | 支持绝对值与转义竖线 | 3 |

### 具名三线表 {#sec-md-named-table}

::: table {#tbl-md-summary caption="常见矩阵与范数记号速查"}
| 对象 | 记号 | 定义 |
|:---|:---:|:---|
| 向量二范数 | $\left\lVert \mathbf{v} \right\rVert_2$ | $\sqrt{v_1^2 + \dots + v_n^2}$ |
| 矩阵行列式 | $\det\left(\mathbf{A}\right)$ | 线性变换的体积缩放因子 |
| 整除关系 | $a \mid b$ | 存在整数 $k$ 使 $b = ak$ |
:::

如 @tbl-md-summary 所示，具名三线表支持显式 ID、表题与跨页富文本悬浮预览。

### 普通边框表格覆写 {#sec-md-normal-table}

在默认三线表配置下，可通过 `style="normal"` 为单个表格切换为带完整单元格边框与表头底色的普通表格（也可在 `texel.config.ts` 的 `theme.table.style` 中统一配置为 `'normal'`）：

::: table {#tbl-md-normal caption="普通边框表格样式示例" style="normal"}
| 配置层级 | 写法 | 适用范围 |
|:---|:---|:---|
| 全站统一配置 | `texel.config.ts` 中 `theme: { table: { style: 'normal' } }` | 全站所有未单独指定样式的表格 |
| 单表覆写 | `::: table {style="normal"}` 或 `style="three-line"` | 仅当前表格（支持省略 `#id` 与 `caption`） |
| Notebook 单元格 | `#\| tbl-style: normal` 或 `three-line` | 当前代码单元格生成的表格输出 |
:::

如 @tbl-md-normal 所示，普通表格同样支持编号、表题、列对齐与浅/深色主题自适应。

---

## 图片与多图布局 {#sec-md-figures}

单图对齐演示（`align="left"`、`align="right"` 与 `width`）：

![左对齐单位圆](assets/circle.svg){#fig-md-left width="28%" align="left" caption="左对齐单图示例"}

![右对齐旋转示意](assets/rotate.svg){#fig-md-right width="28%" align="right" caption="右对齐单图示例"}

整数列数（`columns=2`）的 `figure-group` 布局：

::: figure-group {#fig-md-pair columns=2 gap="16px" caption="两列并排图组示例"}
![旋转变换示意](assets/rotate.svg){#fig-md-pair-a}
![缩放变换示意](assets/scale.svg){#fig-md-pair-b}
:::

---

## 脚注展示 {#sec-md-footnotes}

正文支持数字脚注[^1] 与命名脚注[^md-note]。

[^1]: 这是数字脚注，可包含 **强调**、行内代码 `texel check` 以及行内公式 $a^2 + b^2 = c^2$。

[^md-note]: 这是包含多段落与代码的命名脚注。

    脚注的第二段同样可以正确缩进，并包含 `inline_code` 与引用 @def-limit。

---

## 数学公式与悬浮预览联动 {#sec-md-math-link}

本段补充 `pmatrix`、`vmatrix` 与无编号公式示例：

$$
\det \begin{pmatrix}
    \cos \theta & -\sin \theta \\
    \sin \theta & \cos \theta
\end{pmatrix}
= \begin{vmatrix}
    \cos \theta & -\sin \theta \\
    \sin \theta & \cos \theta
\end{vmatrix}
= \cos^2 \theta + \sin^2 \theta = 1
$$ {#eq-rot-det}

以及不参与编号的行间公式：

$$
\sum_{k = 1}^{\infty} \frac{1}{k^2} = \frac{\pi^2}{6}
$$ {numbered=false}

将鼠标悬停在下列任意链接上，即可测试完整渲染的富文本预览（含公式、代码块、图片、三线表与文献）：

- 环境与公式：@def-limit、@thm-squeeze、@thm-product、@tech-geom、@thm-lagrange、@thm-ftc、@eq-rot-det
- 代码块与算法：@alg-diff
- 三线表：@tbl-derivatives、@tbl-md-summary
- 图片与图组：@fig-circle、@fig-transforms、@fig-md-pair
- 文献引用：[@rudin1976, pp. 83-90]、[@axler2015]、[@lang2002]

[gfm-spec]: https://github.github.com/gfm/ "GitHub Flavored Markdown Spec"
[commonmark-ref]: https://commonmark.org/
