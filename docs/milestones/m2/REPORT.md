# M2 多页书籍、编号与全局引用阶段报告

日期：2026-12-10。结论：M2 垂直切片（多页 `book.toml`、全局/Part/Chapter TOC 与页面 outline、确定性编号、全书单命名空间符号表、跨文件/跨 Part 前向引用解析、Windows Unicode 与大小写碰撞防护）已在 Windows 与 WSL Linux 本机完成全套验收，T04–T07、T22、T23 及真实离线浏览器多页点击跳转全部通过；CI 工作流已添加（`.github/workflows/ci.yml`（原阶段工作流已合并）），远端 CI 尚未运行。未引入任何新外部依赖，也未提前混入 M3–M6 功能。

## 变更概览

- **多页配置与编号契约**（`crates/core`）：`book.toml` 支持任意多 Part / Chapter / Markdown Section，拒绝重复或大小写碰撞的 `section.source`（T23）；`texel.toml` 放开 `[numbering]`（`part = "roman"|"arabic"`、`chapter = "global"`、`[numbering.counters.<name>]` 逐 counter 覆盖默认），校验占位符、作用域上下文与成员唯一性（`E0301`）；新增 `ResolvedBook` / `Symbol` / `ResolvedRef` / `ResolvedRefItem` / `RefFormat` 与统一环境展示名映射。
- **结构化交叉引用解析**（`crates/parser`）：新增 `refs.rs` 解析 `@id`、`@ref(id, format="number" | text="...")`、`@refs(id1, id2, ...)`，校验 `format`/`text` 互斥（`E0103`）、非法 ID（`E0206`）与未闭合显式引用（`E0101`）。
- **确定性编号、符号表与引用解析**（`crates/compiler`）：
  - `number.rs` 按 `book.toml` 与块深度优先前序遍历生成 Part（罗马/阿拉伯）、全书连续 Chapter、Section（`{chapter}.{section}`）、H2–H6 子节以及各 counter 编号；`numbered=false` 不占位；匿名编号对象参与计数并获得 `auto-<section>-<ordinal>` 锚点；证明内公式正常编号；未注册 counter 启用 `numbered=true` 或标签碰撞报 `E0301`。
  - `resolve.rs` 两遍收集全书结构与对象符号再统一解析所有前向/后向/跨 Part 引用与关系：`E0201` 缺目标（`hint` 提供最多 3 个编辑距离候选）、`E0202` 跨文件重复 ID（双 span 位置）、`E0204` `proof.of` 指向非定理类、`E0205` 对无编号对象请求 `format="number"`、`W0203` 常规前缀与类型不匹配告警。
  - `fs_safe.rs` 在读取前校验磁盘实际文件名大小写与配置精确一致（T23），防止 Windows 掩盖大小写不一致。
  - 构建输出 `ir.json`、`resolved.json`、`symbols.json`（仅存站点根相对 `href`）与 `manifest.json`（含全部 `page_ids`）；正式退役 M1 的 `W0001` 占位告警。
- **多页离线 HTML 渲染**（`crates/render-html`）：生成 `index.html`（全书 TOC）、`parts/<id>.html`（所属章节 TOC）、`chapters/<id>.html`（所属小节 TOC）与 `pages/<id>.html`（面包屑、H2–H6 页面 outline、上下页导航、独立 `.tx-equation-number`/`.tx-env-num` 编号元素、按当前页面计算的相对 `href` 链接）；按 ADR 0008 人工复核更新 `t02_nested.html.golden`。

## 验证命令与实际结果

所有测试均在离线锁依赖状态下执行，无新增外部依赖，脱敏日志保存在 本地验收记录（原始 `.log` 文件已按 `.gitignore` 排除出仓库）：

| 检查项 | 平台 | 命令 | 结果 | 证据日志 |
|---|---|---|---|---|
| 失败基线（TDD 红灯） | Windows | `python -m pytest tests/m2 -q --tb=short`（实现前） | exit 1（预期失败） | `m2-red.log` |
| 格式检查 | Windows | `cargo +stable fmt --all --check` | exit 0 | `windows-fmt.log` |
| Clippy 静态检查 | Windows / Linux | `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | exit 0（双平台零告警） | `windows-clippy.log` / `linux-clippy.log` |
| Rust 单元/集成/黄金测试 | Windows / Linux | `cargo test --workspace --locked --offline` | exit 0（50 passed：core 4、parser 9、compiler 9、render-html 2、M0 spikes 26） | `windows-rust.log` / `linux-rust.log` |
| 真实二进制 CLI 验收 | Windows / Linux | `python -m pytest tests/m1 tests/m2 -q --tb=short` | exit 0（9 passed：M1 3 项 + M2 T04–T07、T22、T23 共 6 项） | `windows-cli.log` / `linux-cli.log` |
| 真实离线浏览器验收 | Windows (Edge) | `pnpm test` | exit 0（6 passed：M0 3 项 + M1 2 项 + M2 多页 TOC/前向引用跳转/outline/上下页/KaTeX 零外部请求） | `windows-browser.log` |

## 依赖与许可证

- M2 未新增任何 Cargo / npm / Python 外部依赖，`Cargo.lock` 与 `pnpm-lock.yaml` 保持与 M1 完全一致；许可证与第三方资产清单见 [M0 许可审查](../m0/LICENSES.md) 与 [M1 许可审查](../m1/LICENSES.md)。

## 已知限制

- 文献引用（`[@cite]`、`[bibliography]`、CSL）、图片与图组（`figure-group`）、具名三线表（`::: table`）与 MathJax 仍按阶段合同返回 `E0001`（留待 M3）；普通 GFM 表格暂不自动编号。
- `.ipynb` 源与 `--execute` 留待 M4；引用悬浮预览、反链与交互式图谱（`graph.json`、`W0601` 依赖环）留待 M5；增量构建与 `watch`/`serve` 留待 M6。
- 远端 GitHub Actions CI 与 Linux 浏览器 E2E 尚未运行。

## 下一阶段（M3）

M3 聚焦学术出版富媒体与双数学引擎（T08–T12）：
1. 具名三线表（`::: table`）与普通 GFM 表格自动编号、无竖线样式与公式兼容（T10）。
2. 图片与 `figure-group` 网格布局（`columns`/`areas`/`gap`/`width`/`align`、非矩形/缺图 `E0701`/`E0702`、内容哈希资产 `assets/<hash>.<ext>`、SVG 净化、组图与子图 `1.1`/`1.1(a)` 编号，T08–T09）。
3. BibTeX 读取、Hayagriva + vendored citationberg CSL 格式化、书目 scope（`book`/`chapter`）、`E0401`/`E0402` 与中文/英文 golden（T11）。
4. MathJax 4.1.3 本地离线资产接入与 `--renderer mathjax` 切换，验证 KaTeX/MathJax 双引擎下锚点与编号完全一致（T12）。
