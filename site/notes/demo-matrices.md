# 矩阵、几何与多图布局

本节演示矩阵（`bmatrix`）、向量范数与内积、单图（`width` / `align` / `caption`）、带网格区域布局（`areas`）的三图 `figure-group`、SVG 净化、灯箱点击放大与跨页富媒体悬浮预览。

::: theorem {#thm-det title="二阶行列式与可逆性" depends-on="def-group"}

$$
\mathbf{A} = \begin{bmatrix}
    a & b \\
    c & d
\end{bmatrix},
\qquad
\det\left(\mathbf{A}\right) = ad - bc
$$ {#eq-det title="二阶行列式公式"}

$\mathbf{A}$ 可逆当且仅当 $\det\left(\mathbf{A}\right) \neq 0$。
:::

::: property {#prop-inner-norm title="欧氏内积与二范数"}
对任意 $\mathbf{u}, \mathbf{v} \in \RR^n$，标准内积与二范数满足柯西—施瓦茨不等式：

$$
\left\lvert \left\langle \mathbf{u}, \mathbf{v} \right\rangle \right\rvert \leq \left\lVert \mathbf{u} \right\rVert_2 \left\lVert \mathbf{v} \right\rVert_2
$$ {#eq-cs title="柯西—施瓦茨不等式"}
:::

![单位圆](../figures/circle.svg){#fig-circle width="36%" align="center" caption="单位圆（点击可打开灯箱放大）"}

::: figure-group {#fig-transforms columns="1fr 1fr 1fr" areas="a a b; a a c" gap="16px" caption="单位圆与两种平面线性变换"}
![单位圆参考](../figures/circle.svg){#fig-ref-circle area="a"}
![旋转变换](../figures/rotate.svg){#fig-rotate area="b"}
![缩放变换](../figures/scale.svg){#fig-scale area="c"}
:::

@fig-circle、@fig-transforms 与子图 @fig-rotate 展示了几何直观；矩阵公式见 @eq-det 与 @eq-cs，算法实现见 @alg-diff，线性代数参考 [@axler2015]。
