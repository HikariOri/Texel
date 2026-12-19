---
id: ch-tables
title: 表格
---

# 表格

用同一份数据对照 GFM 默认样式、三线表和网格表。表头下方的冒号控制列对齐，局部样式优先于站点配置。

## GFM 表格与左右居中对齐 {#gfm-table}

````markdown
| 函数 | 导数 | 在 $x=2$ 处 |
| :--- | :---: | ---: |
| $x^2$ | $2x$ | 4 |
| $x^3$ | $3x^2$ | 12 |
````

| 函数 | 导数 | 在 $x=2$ 处 |
| :--- | :---: | ---: |
| $x^2$ | $2x$ | 4 |
| $x^3$ | $3x^2$ | 12 |

## 具名三线表 {#three-line}

````markdown
::: table {#tbl-data caption="常见导数" style="three-line"}
| 函数 | 导数 | 在 $x=2$ 处 |
| :--- | :---: | ---: |
| $x^2$ | $2x$ | 4 |
| $x^3$ | $3x^2$ | 12 |
:::
````

::: table {#tbl-data caption="常见导数" style="three-line"}
| 函数 | 导数 | 在 $x=2$ 处 |
| :--- | :---: | ---: |
| $x^2$ | $2x$ | 4 |
| $x^3$ | $3x^2$ | 12 |
:::

## 带边框的普通表格 {#normal-table}

````markdown
::: table {caption="常见导数" style=normal}
| 函数 | 导数 | 在 $x=2$ 处 |
| :--- | :---: | ---: |
| $x^2$ | $2x$ | 4 |
| $x^3$ | $3x^2$ | 12 |
:::
````

::: table {caption="常见导数" style=normal}
| 函数 | 导数 | 在 $x=2$ 处 |
| :--- | :---: | ---: |
| $x^2$ | $2x$ | 4 |
| $x^3$ | $3x^2$ | 12 |
:::

## 无编号、富文本表头与竖线 {#table-rich}

````markdown
::: table {numbered=false caption="**记号** 与用法"}
| 记号 | 含义 |
| --- | --- |
| $\|x\|$ | **范数** |
| a\|b | 字面竖线 |
| `sum` | @ref(thm-sum) |
:::
````

::: table {numbered=false caption="**记号** 与用法"}
| 记号 | 含义 |
| --- | --- |
| $\|x\|$ | **范数** |
| a\|b | 字面竖线 |
| `sum` | @ref(thm-sum) |
:::
