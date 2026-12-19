---
id: ch-math
title: 公式与编号
---

# 公式与编号

行内数学用单个美元符号。行间公式的开闭符各占一行，编号与锚点由 Texel 管理。本页使用本地 KaTeX。

## 行内数学与字面美元 {#inline-math}

````markdown
从 $a^2+b^2=c^2$ 得到 $c=\sqrt{a^2+b^2}$。费用为 \$5。
````

从 $a^2+b^2=c^2$ 得到 $c=\sqrt{a^2+b^2}$。费用为 \$5。

## 行间公式、标题与编号 {#math-id}

````markdown
$$
\int_0^1 x^2\,\mathrm{d}x = \frac{1}{3}
$$ {#eq-area title="曲线下的面积"}

积分结果见 @eq-area。
````

$$
\int_0^1 x^2\,\mathrm{d}x = \frac{1}{3}
$$ {#eq-area title="曲线下的面积"}

积分结果见 @eq-area。

## 取消编号 {#math-unnumbered}

````markdown
$$
\mathrm{e}^{i\pi}+1=0
$$ {numbered=false}
````

$$
\mathrm{e}^{i\pi}+1=0
$$ {numbered=false}

## 多行对齐 {#math-align}

````markdown
$$
\begin{aligned}
(a+b)^2 &= (a+b)(a+b) \\
        &= a^2+2ab+b^2
\end{aligned}
$$
````

$$
\begin{aligned}
(a+b)^2 &= (a+b)(a+b) \\
        &= a^2+2ab+b^2
\end{aligned}
$$

## 分段函数 {#math-cases}

````markdown
$$
|x|=\begin{cases}
-x, & x<0,\\
x, & x\geq 0.
\end{cases}
$$
````

$$
|x|=\begin{cases}
-x, & x<0,\\
x, & x\geq 0.
\end{cases}
$$

## 矩阵与行列式 {#math-matrices}

````markdown
$$
\det\begin{bmatrix}
a & b\\c & d
\end{bmatrix} = ad-bc
$$
````

$$
\det\begin{bmatrix}
a & b\\c & d
\end{bmatrix} = ad-bc
$$

## 项目宏与集合 {#math-macros}

````markdown
配置中定义的宏给出 $\NN\subset\RR$ 和 $\eps>0$。

$$
\sum_{k=1}^\infty 2^{-k}=1
$$
````

配置中定义的宏给出 $\NN\subset\RR$ 和 $\eps>0$。

$$
\sum_{k=1}^\infty 2^{-k}=1
$$
