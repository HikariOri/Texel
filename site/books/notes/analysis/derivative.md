---
id: ch-derivative
title: 导数
tags:
  - 导数
  - 微积分
---

# 导数

## 导数的定义 {#sec-derivative}

本节演示：块级定义公式、具名三线表（`::: table`）与普通 GFM 自动编号表格。下一节是 @sec-product-rule。

::: definition {#def-derivative title="导数" depends-on="def-continuity"}
若下列极限存在，则称函数 $f$ 在 $a$ 处可导，其导数定义为

$$
f'\left(a\right) = \lim_{h \to 0} \frac{f\left(a + h\right) - f\left(a\right)}{h}
$$ {#eq-derivative}
:::

::: table {#tbl-derivatives caption="常见函数的导数"}
| 函数 | 导数 | 条件 |
|:---|:---:|---:|
| $x^n$ | $nx^{n - 1}$ | $n \in \NN$ |
| $\sin x$ | $\cos x$ | $x \in \RR$ |
| $\mathrm{e}^x$ | $\mathrm{e}^x$ | $x \in \RR$ |
:::

如 @tbl-derivatives 所示；下方是一个未包裹 `::: table` 的普通 GFM 表格，编译器同样会自动按三线表排版与编号：

| 阶数 | 记号 | 偏导形式 |
|:---|:---:|---:|
| 一阶 | $f'\left(x\right)$ | $\dfrac{\partial f}{\partial x}$ |
| 二阶 | $f''\left(x\right)$ | $\dfrac{\partial^2 f}{\partial x^2}$ |

## 乘积法则与数值微分 {#sec-product-rule}

本节演示：对齐推导（`aligned`）、算法环境（`algorithm`）与代码悬浮预览、习题与解答（`exercise` / `solution`）、任务列表与脚注。

::: theorem {#thm-product title="乘积法则" depends-on="def-derivative"}

$$
\begin{aligned}
\left(fg\right)' &= f'g + fg' \\
\left(fg\right)'' &= f''g + 2f'g' + fg''
\end{aligned}
$$ {#eq-product}

:::

::: proof {of="thm-product"}
由 @def-derivative（式 @ref(eq-derivative, format="number")）直接展开，并使用 @eq-product 的第一行。$\square$
:::

::: algorithm {#alg-diff title="中心差分近似" illustrates="def-derivative"}
取步长 $h > 0$，利用对称差商近似 $f'\left(x\right)$（悬浮引用本算法可预览代码块与公式）：

```python
def derivative(f, x, h=1e-6):
    return (f(x + h) - f(x - h)) / (2 * h)
```
:::

::: exercise {#exr-exp-deriv title="指数函数求导" related-to="def-derivative"}
利用 @def-derivative 证明 $\left(\mathrm{e}^x\right)' = \mathrm{e}^x$。
:::

::: solution {title="解答" related-to="exr-exp-deriv"}
由重要极限

$$
\lim_{h \to 0} \frac{\mathrm{e}^h - 1}{h} = 1
$$ {numbered=false}

可得

$$
\lim_{h \to 0} \frac{\mathrm{e}^{x + h} - \mathrm{e}^x}{h} = \mathrm{e}^x \cdot \lim_{h \to 0} \frac{\mathrm{e}^h - 1}{h} = \mathrm{e}^x
$$ {numbered=false}

证毕。$\square$
:::

下列无编号公式（`numbered=false`）展示欧拉恒等式：

$$
\mathrm{e}^{\mathrm{i}\pi} + 1 = 0
$$ {numbered=false}

进度检查（GFM 任务列表）：

- [x] 定义（@def-derivative）
- [x] 定理（@thm-product）与算法（@alg-diff）
- [ ] 习题（@exr-exp-deriv）

脚注示例[^1]。

[^1]: 脚注由 GFM 支持，且支持包含行内公式 $\mathrm{e}^{\mathrm{i}\pi} + 1 = 0$。
