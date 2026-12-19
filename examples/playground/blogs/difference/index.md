---
title: When a smaller step makes things worse
lang: en
author: 林知
date: 2026-03-21
categories: [数学, 数值分析]
tags: [Python, 微积分]
summary: Try three step sizes in a finite difference and watch the last answer collapse to zero.
---

# When a smaller step makes things worse

> [!abstract] One experiment
> Differentiate the square function at 1. The exact slope is 2. Does shrinking the step always get us closer?

## A limit on paper {#sec-step}

Expanding the numerator of @ref(notes::eq-derivative) gives a particularly simple prediction.

$$
\frac{(1+h)^2-1}{h} = 2+h,\quad h \ne 0.
$$

::: callout {type="example" title="Try this in Python" fold="open"}
```python
for h in (1e-2, 1e-8, 1e-20):
    print(h, ((1 + h)**2 - 1) / h)
```
:::

## Where did the slope go?

> [!info] Check the sum first
> In ordinary double precision, adding $10^{-20}$ to 1 rounds back to 1. The numerator becomes zero before division even begins.

> [!danger] A misleading result
> A computed slope of zero at this point could make an optimizer stop. Check the scale of the step before accepting a stationary point.

> [!success]- A second calculation
> Evaluate the expanded expression $2+h$ directly. Even when the addition rounds to 2, the slope stays close to the correct value.

For a function you cannot simplify, compare several steps using @ref(notes::alg-diff). Look for a range over which the estimates agree.
