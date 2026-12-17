---
categories: [计算机图形学, 渲染管线]
series: 图形学实验
seriesOrder: 1
title: The Graphics Rendering Pipeline
date: 2026-05-04
summary: 从三维模型到平面图像，动手观察视角、曲线和空间关系。
tags: [Graphics, Desmos]
---

# The Graphics Rendering Pipeline

渲染管线把三维场景变为屏幕上的像素。先选一个模型上的细节，再转动视角，观察它何时被其他表面遮住。从 @ref(fig-model) 开始，接着查看 @ref(fig-plane)，最后可以播放 @ref(video-demo)。

## 观察三维模型

::: embed {#fig-model type="sketchfab" src="25c098543a2d4f579bee56ba7d82b70d" title="旋转三维模型" caption="拖动改变视角，滚轮调整距离。"}
:::

## 对照二维图像

透视除法将齐次坐标转换为标准化坐标。当 $w \ne 0$ 时，横坐标为 $x_{ndc}=x_c/w$。

把坐标轴当作屏幕上的参考线。放大原点附近的区域，比较四张图中的曲线与网格，试着区分视图缩放和函数变化。

::: embed {#fig-plane type="desmos" src="https://www.desmos.com/calculator/4ssj1lzhvp?embed" title="二维图像实验 1" caption="二维坐标系 · 1 / 4"}
:::

::: embed {type="desmos" src="https://www.desmos.com/calculator/yj9pdz1cws?embed" title="二维图像实验 2" caption="二维坐标系 · 2 / 4"}
:::

::: embed {type="desmos" src="https://www.desmos.com/calculator/h4ung9cru1?embed" title="二维图像实验 3" caption="二维坐标系 · 3 / 4"}
:::

::: embed {type="desmos" src="https://www.desmos.com/calculator/tpsuk871fg?embed" title="二维图像实验 4" caption="二维坐标系 · 4 / 4"}
:::

## 回到三维空间

::: embed {type="desmos" src="https://www.desmos.com/3d/23cep9amn9" title="三维坐标系" caption="旋转坐标系，观察三个轴在屏幕上的投影。"}
:::

## 视频播放器示例

下面使用 YouTube 的示例视频测试播放和全屏功能。

::: embed {#video-demo type="youtube" src="M7lc1UVf-VE" title="YouTube 播放演示"}
:::
