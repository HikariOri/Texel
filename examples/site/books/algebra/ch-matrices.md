---
title: 矩阵
tags:
  - 矩阵
  - 谱定理
---

# 矩阵

## 谱定理 {#sec-spectral}

### 正交对角化

::: theorem {#thm-spectral title="谱定理"}
设 $A$ 为实对称矩阵，则存在正交矩阵 $Q$，使 $A=Q\Lambda Q^T$。
:::

### 从特征值到奇异值

对 $A^T A$ 使用谱定理，即可得到 @{blog:svd:eq-svd} 中的右奇异向量。

## 二次型 {#sec-quadratic}

::: definition {#def-positive title="正定矩阵"}
若对任意非零向量 $x$ 都有 $x^T A x > 0$，则称实对称矩阵 $A$ 正定。
:::

由 @thm-spectral，$A$ 正定当且仅当它的特征值全为正数。
