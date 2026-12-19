---
title: 看见正弦波的相位
date: 2026-12-16
author: 林知
tags: [可视化, Python]
categories: [图形学, 动画]
series: 曲线实验室
seriesOrder: 1
summary: 固定一个观察点，对比行波的传播方向和单个点的运动。
cover: assets/wave.svg
---

# 看见正弦波的相位

把一根绳子的左端上下振动。波峰向右跑，绳子上的标记却只是上下移动。试着在下面的视频里盯住画面中央的一列像素。

::: embed {#vid-wave type="video" src="assets/wave.webm" title="正弦行波" caption="暂停后拖动进度条，逐帧比较波峰的位置。"}
:::

## 两种观察方式 {#sec-wave}

取 $y(x,t)=\sin(x-2t)$。要跟着同一个波峰走，必须保持相位 $x-2t$ 不变。

:::: tabs {sync="viewpoint"}
::: tab {title="跟着波峰" key="moving"}
令 $x=2t+\pi/2$，代入就得到 $y=1$。波峰每秒向右移动两个单位。
:::
::: tab {title="固定位置" key="fixed"}
令 $x=0$，得到 $y=-\sin(2t)$。原点处的标记每隔 $\pi$ 秒回到相同的运动状态。
:::
::::

## 用代码复核

:::: tabs {sync="viewpoint"}
::: tab {title="跟着波峰" key="moving"}
```python
from math import pi, sin
for t in (0, 1, 2):
    x = 2*t + pi/2
    print(sin(x - 2*t))
```
:::
::: tab {title="固定位置" key="fixed"}
```python
from math import sin
for t in (0, 1, 2):
    print(sin(-2*t))
```
:::
::::

> [!tip]+ 试一试
> 把减号改成加号，视频倒放时波峰就沿这个方向移动。用 @ref(notes::alg-diff) 可以估算固定位置的瞬时速度。
