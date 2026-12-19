---
id: ch-code
title: 代码与保护区
---

# 代码与保护区

围栏语言决定语法高亮。可复制两栏中的代码，对照原文与代码块的边界。

## 无语言围栏 {#plain-code}

````markdown
```
$E = mc^2$
@ref(absent)
```
````

```
$E = mc^2$
@ref(absent)
```

## 带语言的围栏与高亮 {#fenced-code}

````markdown
```python
def area(r: float) -> float:
    return 3.14159 * r**2
```
````

```python
def area(r: float) -> float:
    return 3.14159 * r**2
```

## 波浪线围栏 {#tilde-code}

````markdown
~~~rust
fn square(x: i32) -> i32 {
    x * x
}
~~~
````

~~~rust
fn square(x: i32) -> i32 {
    x * x
}
~~~

## 四空格缩进代码 {#indent-code}

````markdown
    let x = 2;
    console.log(x ** 2);
````

    let x = 2;
    console.log(x ** 2);

## 围栏内的 Texel 标记 {#protected}

````markdown
```text
::: theorem {#not-a-target}
@ref(ghost) 和 [@unknown]
:::
$$
x^2
$$
```
````

```text
::: theorem {#not-a-target}
@ref(ghost) 和 [@unknown]
:::
$$
x^2
$$
```
