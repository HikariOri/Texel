---
id: ch-inline
title: 行内格式
---

# 行内格式

观察中文、拉丁字母、标点与不同字重的组合。

## 强调、加粗与嵌套 {#weights}

````markdown
*斜体* 与 _italic_，**粗体** 与 __bold__。

***粗斜体***，**外层加粗，内层 *强调*。**
````

*斜体* 与 _italic_，**粗体** 与 __bold__。

***粗斜体***，**外层加粗，内层 *强调*。**

## GFM 删除线 {#strike}

````markdown
~~旧结论~~ 改为 **新结论**。~~**废弃的假设**~~
````

~~旧结论~~ 改为 **新结论**。~~**废弃的假设**~~

## 行内代码与反引号 {#code-span}

````markdown
调用 `plot(x)`。包含反引号时用 ``a`b`` 包裹。

`@ref(no-id)` 和 `$x$` 都按代码显示。
````

调用 `plot(x)`。包含反引号时用 ``a`b`` 包裹。

`@ref(no-id)` 和 `$x$` 都按代码显示。

## 标点转义与实体 {#escape}

````markdown
\*字面星号\*、\#、\_、\\、\$20、\@unknown。

A &amp; B，&lt;x&gt;，&#960;，&#x03B8;。
````

\*字面星号\*、\#、\_、\\、\$20、\@unknown。

A &amp; B，&lt;x&gt;，&#960;，&#x03B8;。

## 行内 HTML 与手动换行 {#inline-html}

````markdown
使用 <mark>重点</mark> 与 <kbd>Tab</kbd>。<br>水是 H<sub>2</sub>O，面积用 m<sup>2</sup>，<u>下划线</u> 标示关键词。
````

使用 <mark>重点</mark> 与 <kbd>Tab</kbd>。<br>水是 H<sub>2</sub>O，面积用 m<sup>2</sup>，<u>下划线</u> 标示关键词。

## 折叠块与摘要 {#block-html}

````markdown
<details>
<summary>展开查看计算</summary>

半径为 $2$ 时，圆的面积是 $4\pi$。

</details>
````

<details>
<summary>展开查看计算</summary>

半径为 $2$ 时，圆的面积是 $4\pi$。

</details>

## 属性、转义与未允许的标签 {#unsafe-html}

````markdown
<mark class="demo">带属性的标记</mark> 与 &lt;kbd&gt;文本&lt;/kbd&gt;。

<div class="example">这里仍是纯文本。</div>

<script>window.untrustedExample = true</script>
````

<mark class="demo">带属性的标记</mark> 与 &lt;kbd&gt;文本&lt;/kbd&gt;。

<div class="example">这里仍是纯文本。</div>

<script>window.untrustedExample = true</script>
