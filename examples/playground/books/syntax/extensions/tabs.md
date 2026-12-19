---
id: ch-tabs
title: 标签页与嵌套
---

# 标签页与嵌套

使用方向键切换。后两组共用一个同步名称，在任意一组选择语言，另一组会跟随变化。

## 默认首项与行内数学标题 {#tabs-basic}

````markdown
:::: tabs {default=0}
::: tab {title="函数 $f$"}
$f(x)=x^2$
:::
::: tab {title="**导数**"}
$f'(x)=2x$
:::
::::
````

:::: tabs {default=0}
::: tab {title="函数 $f$"}
$f(x)=x^2$
:::
::: tab {title="**导数**"}
$f'(x)=2x$
:::
::::

## 从 0 开始的索引与嵌套提示块 {#tabs-index}

````markdown
::::: tabs {default=1}
:::: tab {title="条件"}
$x>0$
::::
:::: tab {title="结论"}
::: callout {type="success"}
平方根存在。
:::
::::
:::::
````

::::: tabs {default=1}
:::: tab {title="条件"}
$x>0$
::::
:::: tab {title="结论"}
::: callout {type="success"}
平方根存在。
:::
::::
:::::

## 按标题选择默认项 {#tabs-title}

````markdown
:::: tabs {default="结果"}
::: tab {title="问题"}
$3^2$ 等于多少？
:::
::: tab {title="结果"}
$9$
:::
::::
````

:::: tabs {default="结果"}
::: tab {title="问题"}
$3^2$ 等于多少？
:::
::: tab {title="结果"}
$9$
:::
::::

## 同步组与键名 · 平方 {#tabs-sync-0}

````markdown
:::: tabs {#tabs-0 sync="syntax-lang" default="py"}
::: tab {title="Python" key="py"}
```python
print(3 ** 2)
```
:::
::: tab {title="JavaScript" key="js"}
```javascript
console.log(3 ** 2)
```
:::
::::
````

:::: tabs {#tabs-0 sync="syntax-lang" default="py"}
::: tab {title="Python" key="py"}
```python
print(3 ** 2)
```
:::
::: tab {title="JavaScript" key="js"}
```javascript
console.log(3 ** 2)
```
:::
::::

## 同步组与键名 · 立方 {#tabs-sync-1}

````markdown
:::: tabs {#tabs-1 sync="syntax-lang" default="py"}
::: tab {title="Python" key="py"}
```python
print(3 ** 3)
```
:::
::: tab {title="JavaScript" key="js"}
```javascript
console.log(3 ** 3)
```
:::
::::
````

:::: tabs {#tabs-1 sync="syntax-lang" default="py"}
::: tab {title="Python" key="py"}
```python
print(3 ** 3)
```
:::
::: tab {title="JavaScript" key="js"}
```javascript
console.log(3 ** 3)
```
:::
::::
