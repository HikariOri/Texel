---
title: 用一条参数曲线画出三叶结
date: 2026-12-18
author: 林知
tags: [参数曲线, 几何]
categories: [数学, 几何]
series: 曲线实验室
seriesOrder: 2
summary: 让一个点绕圆环两周，再绕管壁三圈，看看交叉处发生了什么。
pinned: true
cover: assets/loops.svg
---

# 用一条参数曲线画出三叶结

沿着一根绳子走，经过三处交叉点后回到起点。只看平面图，很难分清绳子在哪儿从下面穿过。我们给每个点加上一个高度。

## 两种周期 {#sec-periods}

令 $0 \le t \le 2\pi$，取大半径 $2$、小半径 $1$。同一个时钟驱动两次公转和三次自转。

$$
\begin{aligned}
r(t) &= 2+\cos(3t) \\
x(t) &= r(t)\cos(2t) \\
y(t) &= r(t)\sin(2t) \\
z(t) &= \sin(3t)
\end{aligned}
$$ {#eq-knot}

在 @eq-knot 中加上 $t \mapsto t+\pi$ 的位移，方位角多了一整圈，而小圆上的点恰好到了对面。只有 $\cos(3t)=0$ 时两个半径才相等。此时两个高度分别是 $1$ 和 $-1$。

![三叶结的俯视投影](assets/knot.svg){#fig-knot caption="把曲线加粗后，交叉点的上下关系变得清楚。"}

## 为什么只需要一根绳子

::: proposition {#prop-close title="首次闭合"}
曲线第一次回到出发点时，参数恰好走过 $2\pi$。
:::

::: proof {of="prop-close"}
闭合要求 $2t$ 与 $3t$ 都是 $2\pi$ 的整数倍。相减可知 $t$ 也必须是 $2\pi$ 的整数倍。
:::

> [!question]- 把两个频率改成 2 和 4 会怎样？
> 此时走到 $\pi$ 就回到了起点。继续走只会把同一条曲线再描一次。

### 生成一个点

```python
from math import cos, sin

def trefoil(t):
    r = 2 + cos(3*t)
    return r*cos(2*t), r*sin(2*t), sin(3*t)
```

给每个点加上同一个旋转，就能改变观察方向。旋转的定义见 @ref(geometry::def-rotation)。如果只保留几个离散时刻，参见 @ref(sampling::eq-alias)。
