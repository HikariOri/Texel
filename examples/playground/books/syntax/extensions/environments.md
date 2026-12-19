---
id: ch-environments
title: 数学环境
---

# 数学环境

用同一组奇偶性问题对照 18 种内置环境。点证明或解答的标题可折叠正文。本站在 `texel.config.ts` 中注册了 `technique`，与定理共用计数器，中文名称为“技巧”。`difficulty` 是作者定义的元数据。

## 定义 · definition {#env-definition}

````markdown
::: definition {#def-even title="偶数"}
若存在整数 $k$ 使 $n=2k$，则称 $n$ 为偶数。
:::
````

::: definition {#def-even title="偶数"}
若存在整数 $k$ 使 $n=2k$，则称 $n$ 为偶数。
:::

## 公理 · axiom {#env-axiom}

````markdown
::: axiom {#ax-add title="加法交换律"}
对任意整数 $a,b$，有 $a+b=b+a$。
:::
````

::: axiom {#ax-add title="加法交换律"}
对任意整数 $a,b$，有 $a+b=b+a$。
:::

## 假设 · assumption {#env-assumption}

````markdown
::: assumption
以下 $m,n$ 均为整数。
:::
````

::: assumption
以下 $m,n$ 均为整数。
:::

## 记号 · notation {#env-notation}

````markdown
::: notation
记 $2\mathbb Z$ 为所有偶数的集合。
:::
````

::: notation
记 $2\mathbb Z$ 为所有偶数的集合。
:::

## 引理 · lemma {#env-lemma}

````markdown
::: lemma {#lem-double depends-on="def-even"}
整数的两倍是偶数。
:::
````

::: lemma {#lem-double depends-on="def-even"}
整数的两倍是偶数。
:::

## 定理 · theorem {#env-theorem}

````markdown
::: theorem {#thm-sum title="偶数相加" depends-on="def-even,lem-double"}
两个偶数之和仍为偶数。
:::
````

::: theorem {#thm-sum title="偶数相加" depends-on="def-even,lem-double"}
两个偶数之和仍为偶数。
:::

## 证明 · proof {#env-proof}

````markdown
::: proof {fold=open of="thm-sum"}
设 $m=2a,n=2b$。于是 $m+n=2(a+b)$，由 @def-even 即得。
:::
````

::: proof {fold=open of="thm-sum"}
设 $m=2a,n=2b$。于是 $m+n=2(a+b)$，由 @def-even 即得。
:::

## 推论 · corollary {#env-corollary}

````markdown
::: corollary {derives-from="thm-sum"}
任意有限个偶数的和是偶数。
:::
````

::: corollary {derives-from="thm-sum"}
任意有限个偶数的和是偶数。
:::

## 命题 · proposition {#env-proposition}

````markdown
::: proposition {#prop-multiple generalizes="thm-sum"}
同一个整数的两个倍数相加仍是它的倍数。
:::
````

::: proposition {#prop-multiple generalizes="thm-sum"}
同一个整数的两个倍数相加仍是它的倍数。
:::

## 性质 · property {#env-property}

````markdown
::: property {specializes="prop-multiple"}
两个 3 的倍数相加，结果还是 3 的倍数。
:::
````

::: property {specializes="prop-multiple"}
两个 3 的倍数相加，结果还是 3 的倍数。
:::

## 恒等式 · identity {#env-identity}

````markdown
::: identity {title="平方差"}
$a^2-b^2=(a+b)(a-b)$。
:::
````

::: identity {title="平方差"}
$a^2-b^2=(a+b)(a-b)$。
:::

## 猜想 · conjecture {#env-conjecture}

````markdown
::: conjecture {#conj-prime title="待检验的命题"}
是否所有素数都是奇数？
:::
````

::: conjecture {#conj-prime title="待检验的命题"}
是否所有素数都是奇数？
:::

## 反例 · counterexample {#env-counterexample}

````markdown
::: counterexample {contradicts="conj-prime"}
2 是素数，但它是偶数。
:::
````

::: counterexample {contradicts="conj-prime"}
2 是素数，但它是偶数。
:::

## 示例 · example {#env-example}

````markdown
::: example {illustrates="thm-sum"}
$4+6=10$，三者都是偶数。
:::
````

::: example {illustrates="thm-sum"}
$4+6=10$，三者都是偶数。
:::

## 算法 · algorithm {#env-algorithm}

````markdown
::: algorithm {title="奇偶判断"}
1. 计算 $n$ 除以 2 的余数。
2. 余数为零时返回真，否则返回假。
:::
````

::: algorithm {title="奇偶判断"}
1. 计算 $n$ 除以 2 的余数。
2. 余数为零时返回真，否则返回假。
:::

## 习题 · exercise {#env-exercise}

````markdown
::: exercise {#ex-even related-to="def-even"}
证明两个奇数的和是偶数。
:::
````

::: exercise {#ex-even related-to="def-even"}
证明两个奇数的和是偶数。
:::

## 解答 · solution {#env-solution}

````markdown
::: solution {#sol-even fold=closed related-to="ex-even"}
$(2a+1)+(2b+1)=2(a+b+1)$。
:::
````

::: solution {#sol-even fold=closed related-to="ex-even"}
$(2a+1)+(2b+1)=2(a+b+1)$。
:::

## 注记 · remark {#env-remark}

````markdown
::: remark
这里无需假设整数为正。
:::
````

::: remark
这里无需假设整数为正。
:::

## 自定义环境 · technique {#env-technique}

````markdown
::: technique {id="tech-mod" difficulty="基础" fold=open}
只关心奇偶性时，可以对 2 取模。
:::
````

::: technique {id="tech-mod" difficulty="基础" fold=open}
只关心奇偶性时，可以对 2 取模。
:::

## 手动控制编号 {#env-overrides}

````markdown
::: theorem {numbered=true}
偶数乘整数的积仍为偶数。
:::

::: theorem {numbered=false}
每个偶数都是 2 的倍数。
:::
````

::: theorem {numbered=true}
偶数乘整数的积仍为偶数。
:::

::: theorem {numbered=false}
每个偶数都是 2 的倍数。
:::

## 定理中嵌套证明 {#env-nested}

````markdown
:::: theorem {#thm-product-even title="偶数乘整数"}
偶数与任意整数的乘积仍为偶数。

::: proof {of="thm-product-even"}
$(2k)m=2(km)$。
:::
::::
````

:::: theorem {#thm-product-even title="偶数乘整数"}
偶数与任意整数的乘积仍为偶数。

::: proof {of="thm-product-even"}
$(2k)m=2(km)$。
:::
::::
