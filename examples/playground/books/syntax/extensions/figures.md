---
id: ch-figures
title: 图片与图组
---

# 图片与图组

点击图像打开灯箱。单图可设宽度和对齐方式。图组支持 1 至 6 列，窄屏自动改成单列。

## 独立图片 {#image-basic}

````markdown
![单位圆](assets/circle.svg)
````

![单位圆](assets/circle.svg)

## 图题、宽度与居中 {#image-center}

````markdown
![单位圆](assets/circle.svg){#fig-unit width="55%" align="center" caption="半径为 1 的圆"}
````

![单位圆](assets/circle.svg){#fig-unit width="55%" align="center" caption="半径为 1 的圆"}

## 左右对齐与不编号 {#image-edges}

````markdown
![旋转](assets/rotate.svg){width="40%" align=left numbered=false}

![缩放](assets/scale.svg){width="40%" align=right numbered=false}
````

![旋转](assets/rotate.svg){width="40%" align=left numbered=false}

![缩放](assets/scale.svg){width="40%" align=right numbered=false}

## 等宽图组与子图引用 {#group-equal}

````markdown
::: figure-group {#fig-pair columns=2 gap="12px" caption="变换对比"}
![旋转](assets/rotate.svg){#sub-rot caption="旋转"}
![缩放](assets/scale.svg){#sub-scale caption="缩放"}
:::

对比 @refs(sub-rot, sub-scale)。
````

::: figure-group {#fig-pair columns=2 gap="12px" caption="变换对比"}
![旋转](assets/rotate.svg){#sub-rot caption="旋转"}
![缩放](assets/scale.svg){#sub-scale caption="缩放"}
:::

对比 @refs(sub-rot, sub-scale)。

## 比例列宽与 layout 别名 {#group-weight}

````markdown
::: figure-group {layout="2fr 1fr" gap="8px" numbered=false}
![单位圆](assets/circle.svg)
![缩放](assets/scale.svg)
:::
````

::: figure-group {layout="2fr 1fr" gap="8px" numbered=false}
![单位圆](assets/circle.svg)
![缩放](assets/scale.svg)
:::

## 命名区域与跨行排列 {#group-areas}

````markdown
::: figure-group {columns="2fr 1fr" areas="a b; a c" gap="8px" caption="原图与变换"}
![圆](assets/circle.svg){area=a}
![旋转](assets/rotate.svg){area=b}
![缩放](assets/scale.svg){area=c}
:::
````

::: figure-group {columns="2fr 1fr" areas="a b; a c" gap="8px" caption="原图与变换"}
![圆](assets/circle.svg){area=a}
![旋转](assets/rotate.svg){area=b}
![缩放](assets/scale.svg){area=c}
:::
