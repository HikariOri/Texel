# 导数

本节演示：三线表、对齐公式、方程编号、任务列表、脚注与代码块。

::: definition {#def-derivative title="导数" depends-on="def-continuity"}
$f'\left(a\right) = \lim_{h \to 0} \frac{f\left(a + h\right) - f\left(a\right)}{h}$。
:::

::: table {#tbl-derivatives caption="常见函数的导数"}
| 函数 | 导数 | 条件 |
|:---|:---:|---:|
| $x^n$ | $nx^{n - 1}$ | $n \in \NN$ |
| $\sin x$ | $\cos x$ | $x \in \RR$ |
| $\mathrm{e}^x$ | $\mathrm{e}^x$ | $x \in \RR$ |
:::

如 @tbl-derivatives 所示。

## 乘积法则

::: theorem {#thm-product title="乘积法则" depends-on="def-derivative"}

$$
\begin{aligned}
\left(fg\right)' &= f'g + fg' \\
\left(fg\right)'' &= f''g + 2f'g' + fg''
\end{aligned}
$$ {#eq-product}

:::

::: proof {of="thm-product"}
由 @def-derivative 直接展开，并使用 @eq-product 的第一行。$\square$
:::

$$
\mathrm{e}^{\mathrm{i}\pi} + 1 = 0
$$ {numbered=false}

- [x] 定义
- [x] 定理
- [ ] 习题

脚注示例[^1]。

[^1]: 脚注由 GFM 支持。

```python
def derivative(f, x, h=1e-6):
    return (f(x + h) - f(x - h)) / (2 * h)
```
