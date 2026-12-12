## 导数的定义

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
