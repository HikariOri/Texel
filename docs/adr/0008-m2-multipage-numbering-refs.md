# ADR 0008 — M2 多页书籍树、确定性编号与全局引用解析

状态：采纳；日期：2026-12-10。

M1 实现了单页 `BookIr` 垂直切片并保留 `numbered` 意图（以 `W0001` 提示未编号）。M2 在同一套 crate 架构（`core`/`parser`/`compiler`/`render-html`/`cli`）上接通多页 `book.toml`、全局/局部 TOC、全书符号表、确定性编号与跨文件引用解析，不引入新外部依赖，也不提前混入 M3（三线表/图片/图组/BibTeX/CSL/MathJax）、M4（Notebook）、M5（交互图谱/注册扩展）或 M6（增量构建/watch/serve）。

## 关键决策

1. **多页配置与跨平台路径碰撞（T22、T23）**：
   - `book.toml` 放开多 Part / 多 Chapter / 多 Section，所有结构 ID 在全书命名空间唯一，每个 `section.source` 仅属于一个 section。
   - 新增跨平台大小写碰撞检测：所有 `section.source` 经 Unicode/ASCII 小写归一化后不得重复，读取磁盘文件时校验实际目录项名称与配置大小写完全一致，防止 Windows 大小写不敏感文件系统掩盖 Linux 构建冲突。
   - `texel.toml` 放开 `[numbering]`（`part = "roman"|"arabic"`、`chapter = "global"`、`[numbering.counters.<name>]` 逐 counter 覆盖默认）；`[bibliography]`/`[notebook]`/`[graph]`/`[environments]` 及 `.ipynb` 仍报 `E0001`。

2. **确定性编号与 `ResolvedBook`（T06、T07）**：
   - 按 `book.toml` 顺序与块深度优先前序遍历分配编号：Part 按配置罗马/阿拉伯数字，Chapter 全书跨 Part 连续（global），Section 为 `{chapter}.{section}`，H2–H6 逐级递增且不重置 theorem 计数器。
   - 默认计数器遵循 `NUMBERING_SPEC`（theorem/example/exercise 为 section 作用域，equation/algorithm/figure/table 为 chapter 作用域）。普通 GFM 表格暂不自动编号，具名三线表与表格编号留待 M3。
   - `numbered = false` 不消耗计数器；无 ID 但 `numbered = true` 的对象参与计数并分配保留锚点 `auto-<section>-<ordinal>`。配置非法占位符、作用域缺少对应格式上下文、成员重复或为默认无编号环境启用 `numbered = true` 且未注册 counter 时报 `E0301`。
   - M2 输出 `ir.json`（`BookIr`）、`resolved.json`（`ResolvedBook`：`book`/`symbols`/`numbers`/`refs`）与 `symbols.json`（根相对 `href`），正式退役 M1 的 `W0001` 占位告警。

3. **单命名空间符号表与跨文件引用（T04、T05）**：
   - 先收集所有结构节点（part/chapter/section）与显式 ID 块节点，再统一解析所有 `@id`、`@ref(...)`、`@refs(...)` 及关系属性（`of`/`depends-on` 等），支持前向引用与跨 Part 引用。
   - 诊断契约：`E0201` 缺目标（`hint` 最多给出 3 个编辑距离候选）、`E0202` 重复 ID（`primary` 与 `related` 给出两处位置）、`E0204` `proof` 的 `of` 指向非定理类、`E0205` 对无编号对象请求 `format="number"`、`E0206` 非法 ID、`W0203` 常规前缀与类型不匹配（不阻断发布）。
   - `ResolvedBook` 仅存站点根相对 `href`（如 `pages/sec-integral.html#thm-ftc`），HTML 渲染阶段按当前页面位置计算相对路径（如 `sec-integral.html#thm-ftc` 或 `#thm-local`），绝不将编号拼入 `href`。

4. **多页离线 HTML 与 Golden 演进**：
   - 输出 `index.html`（全书 TOC）、`parts/<part-id>.html`（所属章节 TOC）、`chapters/<chapter-id>.html`（所属小节 TOC）与 `pages/<section-id>.html`（面包屑、H2–H6 页面 outline、上下页导航、独立编号元素与可点击引用）。
   - M1 黄金快照 `t02_nested.html.golden` 经人工复核更新为携带真实编号 `1.1.1` 与导航结构，不静默放宽断言。
