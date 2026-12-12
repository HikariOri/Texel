# 矩阵与几何

本节演示：矩阵公式、图片（单图）、图组布局与图引用。

::: theorem {#thm-det title="行列式与可逆" depends-on="def-group"}

$$
\mathbf{A} = \begin{bmatrix}
    a & b \\
    c & d
\end{bmatrix},
\qquad
\det\left(\mathbf{A}\right) = ad - bc
$$ {#eq-det}

$\mathbf{A}$ 可逆当且仅当 $\det\left(\mathbf{A}\right) \neq 0$。
:::

![单位圆](../figures/circle.svg){#fig-circle width="40%" align="center" caption="单位圆"}

::: figure-group {#fig-transforms columns="1fr 1fr" gap="16px" caption="两种线性变换"}
![旋转](../figures/rotate.svg){#fig-rotate}
![缩放](../figures/scale.svg){#fig-scale}
:::

@fig-circle 与 @fig-transforms 展示了几何直观；公式见 @eq-det，文献见 [@axler2015]。
