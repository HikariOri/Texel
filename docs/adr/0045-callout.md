# ADR 0045　Callout 语法、IR 与无障碍渲染

2026-12-15 · 采纳 · [待办 28](../design/BACKLOG.md)

## 决策

1. **双语法统一落至强类型 IR**：
   - **引用块语法**（兼容 Obsidian / GitHub 提示块写法）：`> [!type][+|-] [可选行内标题]`。其中 `+` 表示默认展开的可折叠块，`-` 表示默认收起的可折叠块，省略则不可折叠；省略标题时按文档语言自动显示本地化默认标题。支持行内公式与交叉引用、列表、代码与嵌套 Callout；转义写法 `> \[!note]` 保持为普通引用块。
   - **容器语法**：`::: callout {type="..." title="..." fold="none"|"open"|"closed" #id ...}`。`callout` 列入保留容器名（`CONTAINERS`），支持可选 `#id` 与关系属性，并可在块内嵌套 `::: theorem`、`::: table`、`::: figure-group` 等 Texel 自定义块。
   - 两种语法均在编译器降级为统一的 `BlockKind::Callout { callout_kind, title, fold, children }`，不以 HTML 字符串作为 AST，不使用全局正则替换。
2. **内置语义类型与严格诊断**：
   - 内置 11 种规范类型（大小写不敏感）：`note`、`tip`（别名 `hint`）、`info`、`important`、`warning`（别名 `caution`）、`danger`（别名 `error`）、`question`（别名 `faq`）、`abstract`（别名 `summary`）、`success`（别名 `check`）、`example`、`quote`。
   - 无论引用块语法还是容器语法，遇到未知类型、缺少 `type` 或非法 `fold` 值均返回阻断性诊断 `E0103`（附三语说明与合法类型提示），不静默降级。
   - Callout 默认不参与自动编号；容器写法附带 `#id` 时可被 `@ref` 引用并进入符号表与知识图谱，内部嵌套的公式、定理、图表照常编号与建图。
3. **零 JS 原生 HTML 渲染与明暗主题**：
   - 不可折叠渲染为 `<aside class="tx-callout tx-callout-<kind>">`，可折叠渲染为原生 `<details class="tx-callout tx-callout-<kind>" [open]>` + `<summary class="tx-callout-title">`，禁用 JavaScript 仍可完整阅读与键盘折叠（Enter/Space）。
   - 图标采用内置静态内联 SVG，配色通过 `--tx-callout-*` CSS 变量适配浅色与深色模式，零外部请求、不放宽 CSP。
