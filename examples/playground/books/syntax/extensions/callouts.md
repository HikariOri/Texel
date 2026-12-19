---
id: ch-callouts
title: 提示块 Callout
---

# 提示块 Callout

前十一例使用默认标题。继续往下可以对照别名、折叠状态、富文本标题和容器嵌套。

## 注记 · note {#callout-note}

````markdown
> [!note]
> 记号 $r$ 表示半径。
````

> [!note]
> 记号 $r$ 表示半径。

## 提示 · tip {#callout-tip}

````markdown
> [!tip]
> 先把两边同时除以 $r$。
````

> [!tip]
> 先把两边同时除以 $r$。

## 信息 · info {#callout-info}

````markdown
> [!info]
> 横轴的单位是秒。
````

> [!info]
> 横轴的单位是秒。

## 重要 · important {#callout-important}

````markdown
> [!important]
> 这里假设 $r>0$。
````

> [!important]
> 这里假设 $r>0$。

## 警告 · warning {#callout-warning}

````markdown
> [!warning]
> 角度和弧度不可混用。
````

> [!warning]
> 角度和弧度不可混用。

## 危险 · danger {#callout-danger}

````markdown
> [!danger]
> 分母为零时不能约分。
````

> [!danger]
> 分母为零时不能约分。

## 问题 · question {#callout-question}

````markdown
> [!question]
> 圆周长与直径之比是多少？
````

> [!question]
> 圆周长与直径之比是多少？

## 摘要 · abstract {#callout-abstract}

````markdown
> [!abstract]
> 本节研究圆的面积与周长。
````

> [!abstract]
> 本节研究圆的面积与周长。

## 成功 · success {#callout-success}

````markdown
> [!success]
> 两种推导的结果相同。
````

> [!success]
> 两种推导的结果相同。

## 示例 · example {#callout-example}

````markdown
> [!example]
> 当 $r=2$ 时，面积为 $4\pi$。
````

> [!example]
> 当 $r=2$ 时，面积为 $4\pi$。

## 引语 · quote {#callout-quote}

````markdown
> [!quote]
> 先从最简单的情形看起。
````

> [!quote]
> 先从最简单的情形看起。

## 六种别名与大小写 {#aliases}

````markdown
> [!HINT] hint → tip
> 可先作辅助线。

> [!caution] caution → warning
> 注意区间端点。

> [!error] error → danger
> 假设矛盾。

> [!faq] faq → question
> 怎样还原比例？

> [!summary] summary → abstract
> 本节研究相似变换。

> [!check] check → success
> 两式相等。
````

> [!HINT] hint → tip
> 可先作辅助线。

> [!caution] caution → warning
> 注意区间端点。

> [!error] error → danger
> 假设矛盾。

> [!faq] faq → question
> 怎样还原比例？

> [!summary] summary → abstract
> 本节研究相似变换。

> [!check] check → success
> 两式相等。

## 默认展开与行内标题 {#fold-open}

````markdown
> [!tip]+ 试算 **半径** $r=2$
> 周长是 $4\pi$。
````

> [!tip]+ 试算 **半径** $r=2$
> 周长是 $4\pi$。

## 默认折叠 {#fold-closed}

````markdown
> [!question]- 点开核对答案
> 半径变为两倍，面积变为四倍。
````

> [!question]- 点开核对答案
> 半径变为两倍，面积变为四倍。

## 容器写法与普通标题 {#container}

````markdown
::: callout {#box-angle type="note" title="角度换算" fold="none"}
半周对应 $\pi$ 弧度。
:::
````

::: callout {#box-angle type="note" title="角度换算" fold="none"}
半周对应 $\pi$ 弧度。
:::

## 长围栏嵌套与多行属性 {#nested-callout}

````markdown
:::: callout {type="info"
  title="把半径代入公式" fold="open"}
::: example {numbered=false}
取 $r=3$，面积为 $9\pi$。
:::
::::
````

:::: callout {type="info"
  title="把半径代入公式" fold="open"}
::: example {numbered=false}
取 $r=3$，面积为 $9\pi$。
:::
::::

## 容器折叠与关系 {#closed-container}

````markdown
::: callout {type=tip fold=closed related-to="box-angle"}
四分之一周对应 $\pi/2$。
:::
````

::: callout {type=tip fold=closed related-to="box-angle"}
四分之一周对应 $\pi/2$。
:::

## 转义为普通引用 {#escaped-marker}

````markdown
> \[!note] 这里保留原始标记。
````

> \[!note] 这里保留原始标记。
