---
id: ch-media
title: 视频与交互媒体
---

# 视频与交互媒体

本地视频可离线播放。其余四例仅在主动点击加载后连接第三方网站。视频、模型与图使用不同的计数器。

## 本地视频与封面 {#local-video}

````markdown
::: embed {#video-wave type=video src="assets/wave.webm" poster="assets/wave.svg" width="90%" align=center title="正弦行波" caption="沿横轴传播的波"}
:::
````

::: embed {#video-wave type=video src="assets/wave.webm" poster="assets/wave.svg" width="90%" align=center title="正弦行波" caption="沿横轴传播的波"}
:::

## YouTube 视频 {#yt}

````markdown
::: embed {#video-yt type=youtube src="M7lc1UVf-VE" title="播放器演示"}
:::
````

::: embed {#video-yt type=youtube src="M7lc1UVf-VE" title="播放器演示"}
:::

## Sketchfab 模型 {#sketchfab}

````markdown
::: embed {#model-3d type=sketchfab src="25c098543a2d4f579bee56ba7d82b70d" title="三维模型"}
:::
````

::: embed {#model-3d type=sketchfab src="25c098543a2d4f579bee56ba7d82b70d" title="三维模型"}
:::

## Desmos 平面图 {#desmos}

````markdown
::: embed {#plot-2d type=desmos src="https://www.desmos.com/calculator/4ssj1lzhvp?embed" title="二维坐标系"}
:::
````

::: embed {#plot-2d type=desmos src="https://www.desmos.com/calculator/4ssj1lzhvp?embed" title="二维坐标系"}
:::

## Desmos 空间图 {#desmos-space}

````markdown
::: embed {#plot-3d type=desmos src="https://www.desmos.com/3d/23cep9amn9" title="三维坐标系"}
:::

@refs(video-wave, video-yt, model-3d, plot-2d, plot-3d)
````

::: embed {#plot-3d type=desmos src="https://www.desmos.com/3d/23cep9amn9" title="三维坐标系"}
:::

@refs(video-wave, video-yt, model-3d, plot-2d, plot-3d)
