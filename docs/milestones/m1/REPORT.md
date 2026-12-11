# M1 单页编译器阶段报告

日期：2026-12-10。结论：M1 单页垂直切片（`core` / `parser` / `compiler` / `render-html` / `cli`）已在 Windows 与 WSL Linux 本机完成全套验收，包括 T01–T03、黄金快照、真实二进制 CLI 测试与真实离线浏览器 KaTeX 渲染验证；CI 工作流已添加（`.github/workflows/ci.yml`（原阶段工作流已合并）），远端 CI 尚未运行。未提前实现 M2–M6 的多页目录、编号、引用解析、三线表/图组、Notebook 执行或 GUI。

## 变更概览

- **配置与数据模型**（`crates/core`）：`SourceSpan` / `SourceFile` 原始 UTF-8 字节范围与 1-based Unicode 行列定位；强类型 `Diagnostic`、`AstNode`/`Block`/`Inline`、`BookIr`/`BlockIr`/`Meta`/`Relation`、`Manifest`；单 Part/Chapter/Markdown Section 的 `texel.toml` 与 `book.toml` 校验（未知键 E0002，未来配置节/多页/`.ipynb`/MathJax E0001）；相对 POSIX 路径与 Windows 保留设备名校验。
- **栈式解析与 Markdown AST**（`crates/parser`）：保护区（代码块/行内代码/行内数学）识别、栈式 `:::` 嵌套容器（深度上限 128，E0106）、属性块解析与校验（重复 E0102、未知/类型错 E0103、非法 ID E0206）、列表/引用内禁用自定义块（E0104）、错误恢复构造 `Block::Invalid`；原始 span 抽取表格/行内/行间 TeX（保留 `\|x\|`），静态拒绝 TeX `\label`/`\tag`/`\ref` 与自动编号环境（E0103）；识别并定位 `@id` / `@ref(...)` / `[@cite]` 以便 M1 明确阻断（E0001），同时保护邮箱、URL、`\@` 与 `\$`；raw HTML 严格降级为纯文本。
- **语义 lowering 与安全发布**（`crates/compiler`）：AST → `schema_version=1` `BookIr`，保留 `numbered` 意图与关系而不生成假编号（有编号对象时报告 `W0001` 告警）；H1 与 `section.title` 一致性及 H2–H6 跳级检查（E0105）；跨文档与 `book.toml` 重复 ID 检查（E0202 + `related` span）；逐段 symlink 与 Windows NTFS reparse point 拒绝（E0003）；源/输出重叠拒绝（E0002）；发布前内部相对链接与静态资源存在性检查；staging/backup 切换与回滚，拒绝覆盖含未知文件或被外部修改的 `dist/html`，构建失败时字节级保留上次成功产物。
- **离线安全 HTML 渲染**（`crates/render-html`）：结构化转义 `HtmlWriter`、危险 URL scheme（`javascript:`/`data:`/`vbscript:`）拦截、严格 CSP（`script-src 'self'`、`connect-src 'none'`）；将 KaTeX 0.19.1（`katex.min.js`、`katex.min.css`、60 个字体文件与 `LICENSE`）通过 `include_bytes!` 嵌入 Rust 二进制，运行时无需 Node.js 或网络；前端 `texel.js` 独立克隆 macros，渲染失败时用安全 DOM 文本显示错误、原始 TeX 与源文件位置。
- **CLI 与测试**（`crates/cli`、`tests/m1/`、`.github/workflows/ci.yml`（原阶段工作流已合并））：`texel init` / `check` / `build`（`--project`、`--renderer`、`--execute`、`--json`），明确退出码（0 成功、1 文档/IO 错误、2 CLI/配置错误），JSON 输出稳定且不含绝对宿主路径或时间戳。

## 验证命令与实际结果

所有测试均在离线锁依赖状态下运行（未访问公网、未修改用户源文件），日志均已脱敏保存在 本地验收记录（原始 `.log` 文件已按 `.gitignore` 排除出仓库）：

| 检查项 | 平台 | 命令 | 结果 | 证据日志 |
|---|---|---|---|---|
| 失败基线（TDD 红灯） | Windows | `python -m pytest tests/m1/test_cli.py`（实现前） | exit 1（预期失败） | `cli-red.log` |
| 格式检查 | Windows | `cargo +stable fmt --all --check` | exit 0 | `windows-fmt.log` |
| Clippy 静态检查 | Windows / Linux | `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | exit 0（双平台零告警） | `windows-clippy.log` / `linux-clippy.log` |
| Rust 单元/集成/黄金测试 | Windows / Linux | `cargo test --workspace --locked --offline` | exit 0（45 passed：core 4、parser 8、compiler 6 含 T02 IR/HTML golden 与 symlink/junction 防护、render-html 1、M0 spikes 26） | `windows-rust.log` / `linux-rust.log` |
| 真实二进制 CLI 验收 | Windows / Linux | `python -m pytest tests/m1 -q --tb=short` | exit 0（3 passed：init/check/build 确定性、T01–T03、失败保留 dist、输出冲突防护、E0001/E0002 门禁） | `windows-cli.log` / `linux-cli.log` |
| 真实离线浏览器验收 | Windows (Edge) | `pnpm test` | exit 0（5 passed：M0 3 项 + M1 离线 KaTeX/宏/导航与零外部请求 + TeX 渲染报错定位与 XSS 中和） | `windows-browser.log` |

## 依赖与许可证

- 仅从本机缓存离线锁定 17 个新增 Rust crate（全部为 `MIT` 或 `MIT OR Apache-2.0`），并内置 KaTeX 0.19.1（MIT）及其 `LICENSE`，详见 [M1 依赖许可审查](LICENSES.md)。

## 已知限制

- 仅支持单 Part / 单 Chapter / 单 Markdown Section；多页配置、交叉引用（`@id`/`@ref`）、文献引用（`[@cite]`）、图片/图组、具名三线表、Notebook（`.ipynb`/`--execute`）、MathJax、自定义计数器与 `serve`/`watch`/`graph` 均按阶段合同返回 `E0001`。
- M1 不生成假编号，文档存在 `numbered=true` 的环境或公式时输出 `W0001` 告警；完整编号与引用留待 M2。
- 完整 LaTeX 语法排版校验仍在浏览器端由 KaTeX 完成，静态 `check` 通过不代表所有自定义/未知 TeX 宏均可排版（渲染错误会在页面显式展示源码和位置）。
- 浏览器 E2E 测试本次在 Windows Edge 实测通过；Linux 浏览器与 GitHub Actions 远端 CI 尚未运行。17 个新增 crate 已核对本地许可，尚未执行联网 OSV 查询。

## 下一阶段（M2）

M2 在现有 `core`/`parser`/`compiler`/`render-html`/`cli` 基础上扩展多页书籍与全局语义层：
1. 放开 `book.toml` 多 Part/Chapter/Section 支持、全局/Part/Chapter TOC 与页面 outline（T22、T23 含 Windows 大小写碰撞检测）。
2. 实现全书 symbol table、确定性编号（Part/Chapter/Section/环境/公式，T06、T07）与 `ResolvedBook` IR。
3. 实现跨文件 `@id` / `@ref(...)` / `@refs(...)` 前向/后向引用解析与诊断（T04、T05：E0201 缺引用、E0202 重复 ID、E0205 非编号对象 `format="number"`）。
4. 先补充 T04–T07、T22、T23 失败 fixture 与黄金测试，保持 Windows/Linux 双平台离线验证通过。
