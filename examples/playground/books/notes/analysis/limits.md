---
id: ch-limits
title: 极限与连续
tags:
  - 极限
  - 连续性
---

# 极限与连续

本章用一个 Markdown 文件写完，每个 H2 开启一节。

## 函数极限与连续 {#sec-limit}

本节演示：全部常见编号与非编号环境（`notation`、`assumption`、`definition`、`property`、`example`、`remark`、`theorem`、`proof`、`identity` 与自定义 `technique`）、嵌套围栏块（`::::` 嵌套 `:::`）、行内与行间公式、分段函数 `cases`、显式标题 ID、引用块、列表与转义保护。

::: notation
本文统一记 $\RR$ 为实数集，$\NN$ 为正整数集，并用 $\left\lvert x \right\rvert$ 表示实数 $x$ 的绝对值。
:::

::: assumption
除非另有说明，本节所讨论的函数均定义在 $\RR$ 的开区间上。
:::

::: definition {#def-limit title="函数极限"}
设 $f \colon \RR \to \RR$。称

$$
\lim_{x \to a} f\left(x\right) = L
$$ {numbered=false}

若对任意 $\eps > 0$，存在 $\delta > 0$，使得当 $0 < \left\lvert x - a \right\rvert < \delta$ 时，有 $\left\lvert f\left(x\right) - L \right\rvert < \eps$。
:::

::: definition {#def-continuity title="连续" depends-on="def-limit"}
若函数 $f$ 满足

$$
\lim_{x \to a} f\left(x\right) = f\left(a\right)
$$ {numbered=false}

则称 $f$ 在 $a$ 处连续。
:::

::: property {#prop-cont-algebra title="连续函数的四则运算" depends-on="def-continuity"}
若 $f$ 与 $g$ 均在 $a$ 处连续，则 $f + g$、$f - g$ 与 $fg$ 也在 $a$ 处连续；若 $g\left(a\right) \neq 0$，则 $f / g$ 在 $a$ 处连续。
:::

::: example {#ex-abs title="绝对值函数的分段表示与连续性" illustrates="def-continuity"}
绝对值函数可写为分段形式：

$$
\left\lvert x \right\rvert = \begin{cases}
    x, & x \geq 0, \\
    -x, & x < 0.
\end{cases}
$$ {#eq-abs}

多项式与绝对值函数在 $\RR$ 上处处连续。
:::

::: remark
未编号的注记：所有编号均由编译器统一生成，作者只需编写稳定 ID。
:::

## 夹逼与保号 {#sec-squeeze}

:::: theorem {#thm-squeeze title="夹逼定理" depends-on="def-limit"}
若在 $a$ 的某去心邻域内满足 $g\left(x\right) \leq f\left(x\right) \leq h\left(x\right)$，且

$$
\lim_{x \to a} g\left(x\right) = \lim_{x \to a} h\left(x\right) = L
$$ {numbered=false}

则

$$
\lim_{x \to a} f\left(x\right) = L
$$ {numbered=false}

::: proof {of="thm-squeeze"}
对任意 $\eps > 0$，取公共的 $\delta > 0$，使当 $0 < \left\lvert x - a \right\rvert < \delta$ 时有 $L - \eps < g\left(x\right) \leq f\left(x\right) \leq h\left(x\right) < L + \eps$。$\square$
:::
::::

::: identity {#id-diff-squares title="平方差恒等式"}
对任意 $u, v \in \RR$，有

$$
u^2 - v^2 = \left(u - v\right)\left(u + v\right)
$$ {#eq-diff-squares}
:::

### 常见级数技巧 {#sec-geom-series}

::: technique {#tech-geom title="几何级数求和" difficulty="基础" depends-on="def-limit"}
当 $\left\lvert r \right\rvert < 1$ 时，

$$
\sum_{n = 0}^{\infty} r^n = \frac{1}{1 - r}
$$ {#eq-geom title="几何级数求和公式"}
:::

> **排版与转义示例**：正文支持 **粗体**、*斜体*、~~删除线~~、`行内代码` 以及 [CommonMark 规范](https://commonmark.org/) 等标准链接；同时金额 \$100、转义符 \@author、邮箱 texel@example.org 以及原始标签 `<span>literal</span>`（或直接书写 <span>安全转义文本</span>）都不会被误解析为公式、引用或可执行 HTML。

---

学习路径建议（有序列表与嵌套无序列表）：

1. 先掌握 @def-limit 与 @def-continuity：
   - 理解 $\eps$-$\delta$ 语言；
   - 熟练使用 @thm-squeeze 与式 @ref(eq-geom, format="number")。
2. 接着阅读后续章节中的 @thm-product、@alg-diff、@tbl-derivatives、@fig-circle 与 @thm-ftc。

更多内容参考 [@rudin1976, pp. 83-90]。自定义显示文本：@ref(def-limit, text="极限的定义")。批量引用：@refs(def-limit, def-continuity)。
