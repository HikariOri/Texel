# 极限与连续

本节演示：编号环境、行内与行间公式、显式依赖关系、交叉引用与文献引用。

::: definition {#def-limit title="函数极限"}
设 $f \colon \RR \to \RR$。称 $\lim_{x \to a} f\left(x\right) = L$，若对任意 $\eps > 0$，存在 $\delta > 0$，使得当 $0 < \left\lvert x - a \right\rvert < \delta$ 时，有 $\left\lvert f\left(x\right) - L \right\rvert < \eps$。
:::

::: definition {#def-continuity title="连续" depends-on="def-limit"}
若 $\lim_{x \to a} f\left(x\right) = f\left(a\right)$，则称 $f$ 在 $a$ 处连续。
:::

::: example {#ex-poly title="多项式连续" illustrates="def-continuity"}
多项式在 $\RR$ 上处处连续。
:::

::: remark
未编号的注记：编号由编译器产生，作者只需填写 ID。
:::

## 夹逼与保号

::: theorem {#thm-squeeze title="夹逼定理" depends-on="def-limit"}
若 $g \leq f \leq h$ 且 $\lim g = \lim h = L$，则 $\lim f = L$。
:::

::: proof {of="thm-squeeze"}
对任意 $\eps > 0$，取公共的 $\delta$ 使 $L - \eps < g\left(x\right) \leq f\left(x\right) \leq h\left(x\right) < L + \eps$。$\square$
:::

::: technique {#tech-geom title="几何级数求和"}
当 $\left\lvert r \right\rvert < 1$ 时，

$$
\sum_{n = 0}^{\infty} r^n = \frac{1}{1 - r}
$$ {#eq-geom}
:::

更多内容见 @thm-ftc 与 @def-continuity，参考 [@rudin1976, pp. 83-90]。自定义显示文本：@ref(def-limit, text="极限的定义")。批量引用：@refs(def-limit, def-continuity)。
