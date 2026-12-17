---
date: 2026-04-10
series: 看懂线性代数
seriesOrder: 1
categories: [数学, 线性代数]
description: 通过旋转和反射理解矩阵如何改变空间。
pinned: true
toc: false
cover: assets/orbit.svg
tags: [线性代数, 几何]
title: 矩阵的几何意义
---

# 矩阵的几何意义

## 看向量的方向

封面上的箭头每次逆时针转过 45 度。把起点固定在原点，向量的长度始终为 1。两次旋转之后，向右的箭头正好指向上方。

$$
R_{90} = \begin{pmatrix}0 & -1 \\ 1 & 0\end{pmatrix}, \qquad
R_{90}\begin{pmatrix}1\\0\end{pmatrix}=\begin{pmatrix}0\\1\end{pmatrix}
$$

## 旋转与反射

::: definition {#def-rotation title="旋转"}
平面上的旋转保持长度和定向。
:::

在 @ref(svd::eq-svd) 中，正交矩阵还可能包含反射。
