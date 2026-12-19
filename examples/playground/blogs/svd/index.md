---
series: 看懂线性代数
seriesOrder: 2
categories: [数学, 线性代数]
comments: false
title: 理解奇异值分解
date: 2026-12-12
updated: 2026-12-15
author: 林知
cover: assets/cover.svg
summary: 把矩阵拆成旋转、伸缩和反射，一步步看圆如何变成椭圆。
tags:
  - 线性代数
---

# 理解奇异值分解

## 矩阵的分解

由 @ref(algebra::thm-spectral) 可知，实矩阵 $A$ 可以分解为

$$
A = U \Sigma V^T
$$ {#eq-svd}

## 几何解释

对单位圆上的点，先用 $V^T$ 变换坐标轴，再用 $\Sigma$ 沿两个坐标轴分别伸缩，最后用 $U$ 把椭圆放回观察坐标系。正交变换可能包含 @ref(geometry::def-rotation)，也可能改变定向。

例如取对角矩阵 $\operatorname{diag}(3,1)$，水平半径从 1 变成 3，竖直半径保持 1。这两个半径正是矩阵的奇异值。
