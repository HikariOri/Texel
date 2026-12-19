---
id: ch-references
title: 交叉引用与文献
---

# 交叉引用与文献

悬停查看目标，点击跳到原文。正文引文由 CSL 排版。悬停在引文上可查看每一条的页码或章号。关系属性生成的边可以在知识图谱中检查。

## 简写与显式引用 {#ref-short}

````markdown
简写 @thm-sum 与显式 @ref(thm-sum) 指向同一个定理。
````

简写 @thm-sum 与显式 @ref(thm-sum) 指向同一个定理。

## 默认标签、纯编号与自定义文字 {#ref-formats}

````markdown
@ref(eq-area, format="default")

式（@ref(eq-area, format="number")）

@ref(eq-area, text="查看面积公式")
````

@ref(eq-area, format="default")

式（@ref(eq-area, format="number")）

@ref(eq-area, text="查看面积公式")

## 批量引用与跨章引用 {#ref-multi}

````markdown
依次阅读 @refs(def-even, lem-double, thm-sum)。
````

依次阅读 @refs(def-even, lem-double, thm-sum)。

## 跨书、跨博客 {#ref-works}

````markdown
@ref(notes::def-limit, text="极限的定义")

@refs(geometry::def-rotation, svd::eq-svd)
````

@ref(notes::def-limit, text="极限的定义")

@refs(geometry::def-rotation, svd::eq-svd)

## 跨书引用 Notebook 章节 {#ref-notebook}

````markdown
@ref(notes::sec-ftc, text="查看积分实验")
````

@ref(notes::sec-ftc, text="查看积分实验")

## 节、表、图与子图 {#ref-targets}

````markdown
@ref(heading-levels) 与 @ref(tbl-data)、@refs(fig-unit, fig-pair)、@ref(sub-rot)
````

@ref(heading-levels) 与 @ref(tbl-data)、@refs(fig-unit, fig-pair)、@ref(sub-rot)

## 图谱关系与跨作品依赖 {#relations}

````markdown
::: remark {#rel-links depends-on="notes::def-limit" related-to="eq-area,def-even"}
先理解极限，再学习定积分。
:::
````

::: remark {#rel-links depends-on="notes::def-limit" related-to="eq-area,def-even"}
先理解极限，再学习定积分。
:::

## 单条引文与页码 {#cite-single}

````markdown
实分析参考 [@rudin1976]，另见 [@rudin1976, p. 83]。
````

实分析参考 [@rudin1976]，另见 [@rudin1976, p. 83]。

## 多条引文、页码范围与章号 {#cite-group}

````markdown
综合阅读 [@rudin1976, pp. 83-90; @axler2015, ch. 2; @lang2002]。
````

综合阅读 [@rudin1976, pp. 83-90; @axler2015, ch. 2; @lang2002]。

## 不连续编号与相邻编号 {#cite-sparse}

````markdown
只引用第 1、3 条 [@rudin1976; @lang2002]。对照相邻两条 [@rudin1976; @axler2015]。
````

只引用第 1、3 条 [@rudin1976; @lang2002]。对照相邻两条 [@rudin1976; @axler2015]。

## 连续区间与单独编号 {#cite-mixed}

````markdown
再引入两本文献 [@abbott2015; @spivak2008]。

前三条和第五条 [@rudin1976; @axler2015; @lang2002; @spivak2008]。

第一条和后三条 [@rudin1976; @lang2002; @abbott2015; @spivak2008]。
````

再引入两本文献 [@abbott2015; @spivak2008]。

前三条和第五条 [@rudin1976; @axler2015; @lang2002; @spivak2008]。

第一条和后三条 [@rudin1976; @lang2002; @abbott2015; @spivak2008]。

## 倒序与同一文献的不同页 {#cite-order}

````markdown
倒序列出 [@lang2002; @rudin1976]。比较 [@rudin1976, p. 12] 与 [@rudin1976, p. 83]。
````

倒序列出 [@lang2002; @rudin1976]。比较 [@rudin1976, p. 12] 与 [@rudin1976, p. 83]。

## 指定文献表位置 {#cite-bibliography}

````markdown
::: bibliography
:::
````

::: bibliography
:::
