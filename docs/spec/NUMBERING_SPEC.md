# 编号规范（Texel v2）

> 权威依据：[ADR 0050](../adr/0050-v2-rust-engine-and-node-ssg.md) · [配置与组织](CONFIG_SPEC.md)

## 1. 编号遍历与重置规则

- 编号是编译器派生的展示属性，不充当持久化对象 ID。
- 编号由 Rust 编译引擎按 **Markdown Frontmatter 声明顺序**（书籍 `parts` → Part `chapters` → 单章内顶层 `##` 节顺序，以及块深度优先前序遍历）确定性分配。
- 默认规则：
  - 每部作品独立计数；无 Part 时章从 `1` 连续编号；附录按 `A…Z`、`AA…` 编号（内部计数如 `A.1`）。
  - 博客文章各计数器从 `1` 开始，无合成章节前缀。
  - Part 默认罗马数字（`I`、`II`…，可在 `texel.config.ts` 配置为 `arabic` 或 `none`）；章全书连续（`global`）或按 Part 重置（`part`）；单章内顶层 `##` 节为 `{chapter}.{section}`，`###`–`######` 逐级附加数字。
  - 切换章时重置节计数器与章级计数器；切换节时重置节级计数器；子节（`###` 及以下）不重置定理计数器。
  - 章导言（`#` 之后、首个 `##` 之前）本身无节号，导言内按节计数的对象使用节上下文 `0`，章级计数器跨导言与各节连续。

## 2. 默认计数器表

| counter | scope | format | members |
| --- | --- | --- | --- |
| `theorem` | `section` | `{chapter}.{section}.{n}` | `definition` `theorem` `lemma` `corollary` `proposition` `axiom` `conjecture` `property` `identity` |
| `equation` | `chapter` | `{chapter}.{n}` | display math |
| `figure` | `chapter` | `{chapter}.{n}` | `figure` / `figure-group` / Desmos 二维与三维图 |
| `model` | `chapter` | `{chapter}.{n}` | Sketchfab 模型 |
| `video` | `chapter` | `{chapter}.{n}` | 本地视频与 YouTube |
| `table` | `chapter` | `{chapter}.{n}` | `table` |
| `example` | `section` | `{chapter}.{section}.{n}` | `example` `counterexample` |
| `exercise` | `section` | `{chapter}.{section}.{n}` | `exercise` |
| `algorithm` | `chapter` | `{chapter}.{n}` | `algorithm` |

- `proof`、`solution`、`remark`、`assumption`、`notation`、`callout` 默认不编号；用户如需编号必须在 `texel.config.ts` 的 `numbering.counters` 中注册。
- 所有 `numbered=false` 对象不消耗计数；未编号图组及其子图均不消耗全局 `figure` 计数器。
- 图组子图序号采用小写字母 `a..z`、`aa..az` 继承组号（如 `2.3(a)`），不独立递增 `figure`。

## 3. 配置校验与前后端分工

- 在 `texel.config.ts` 的 `numbering.counters` 中配置 `scope`（`book | part | chapter | section`）与 `format`（占位符仅限 `{n}`、`{part}`、`{chapter}`、`{section}`，且必填 `{n}`；`part`/`chapter` 须含对应占位符，`section` 须同时含 `{chapter}` 与 `{section}`）。遗漏、未知占位符或重复成员报 `E0301`。
- **前后端分工**：Rust 编译引擎仅输出纯编号字符串（如公式输出 `"1.1"`，定理输出 `"1.2.1"`），公式外层括号 `(1.1)` 以及语言化前缀（`定理` / `Theorem` / `表` / `Table`）由前端 React 组件按 i18n 规则格式化。
- 并行解析多章时，编号归并结果必须与严格串行遍历完全一致。
