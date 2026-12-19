---
id: ch-links
title: 链接与脚注
---

# 链接与脚注

比较直接链接、引用式链接和脚注。Texel 对象引用与 CSL 引文另见 @ref(ref-short)。

## 行内链接与标题 {#links-inline}

````markdown
[CommonMark](https://commonmark.org/ "Markdown 规范") 与 [页内跳转](#footnotes)。
````

[CommonMark](https://commonmark.org/ "Markdown 规范") 与 [页内跳转](#footnotes)。

## 完整、折叠和快捷引用式链接 {#links-ref}

````markdown
[规范][spec]、[CommonMark][]、[GFM]。

[spec]: https://spec.commonmark.org/ "规范"
[CommonMark]: https://commonmark.org/
[GFM]: https://github.github.com/gfm/
````

[规范][spec]、[CommonMark][]、[GFM]。

[spec]: https://spec.commonmark.org/ "规范"
[CommonMark]: https://commonmark.org/
[GFM]: https://github.github.com/gfm/

## 自动链接与邮箱 {#autolink}

````markdown
<https://example.org/plot?q=2> 和 <notes@example.org>。

普通邮箱 notes@example.org 不触发对象引用。
````

<https://example.org/plot?q=2> 和 <notes@example.org>。

普通邮箱 notes@example.org 不触发对象引用。

## 行内图片与图片链接 {#inline-figure}

````markdown
单位圆 ![圆](assets/circle.svg)、缩放 ![矩形](assets/scale.svg) 和 [![旋转](assets/rotate.svg)](https://example.org/)。
````

单位圆 ![圆](assets/circle.svg)、缩放 ![矩形](assets/scale.svg) 和 [![旋转](assets/rotate.svg)](https://example.org/)。

## 引用式图片 {#image-ref}

````markdown
![单位圆][circle]

[circle]: assets/circle.svg
````

![单位圆][circle]

[circle]: assets/circle.svg

## 脚注、复用与多段脚注 {#footnotes}

````markdown
这里使用弧度制[^rad]，下文沿用[^rad]。另一个约定见注释[^units]。

[^rad]: 一周等于 $2\pi$ 弧度。

    直角等于 $\pi/2$ 弧度。

[^units]: 长度单位为厘米。
````

这里使用弧度制[^rad]，下文沿用[^rad]。另一个约定见注释[^units]。

[^rad]: 一周等于 $2\pi$ 弧度。

    直角等于 $\pi/2$ 弧度。

[^units]: 长度单位为厘米。
