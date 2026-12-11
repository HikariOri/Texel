# M3 三线表、图组布局、CSL 文献与双数学引擎阶段报告

日期：2026-12-10。结论：M3 垂直切片（具名三线表与表格编号、独立图片与 `figure-group` 网格布局、内容哈希资产与 `quick-xml` SVG 净化、BibTeX + Hayagriva/CSL 文献与 `book`/`chapter` 作用域、KaTeX + MathJax 4.1.3 离线双数学引擎）已在 Windows 与 WSL Linux 本机完成全套验收，T08–T12 与真实离线浏览器双引擎验证全部通过；CI 工作流已添加（`.github/workflows/ci.yml`（原阶段工作流已合并）），远端 CI 尚未运行。未新增任何外部依赖，未提前混入 M4–M6 功能。

## 变更概览

- **核心配置与 IR 契约**（`crates/core`）：放开 `[bibliography]`（`sources`/`style`/`scope`）与 `math.renderer = "mathjax"`；新增 `Block::Figure`、`BlockKind::{Figure, FigureGroup, Bibliography}`、`Table.caption`、`FigureLayout`/`GridLayout`/`FigureIr`、`ResolvedCitation`/`BibliographyOutput` 与 `uses_bundled_csl`。
- **解析扩展**（`crates/parser`）：放开 `table`/`figure-group`/`bibliography` 容器与对应属性验证；支持独立成行图片及连续多行图片尾随 `{...}` 属性解析；新增 `citations.rs` 结构化解析 `[@key, pp. 8-10; @key2]`（校验 `p.`/`pp.`/`ch.` locator）与 `parse_inline_fragment` 支持图表标题中的行内数学和交叉引用。
- **编译器资源、布局、编号与 CSL**（`crates/compiler`）：
  - `assets.rs` 实现相对源文件且限项目根内的图片解析、扩展名白名单、symlink/reparse 拒绝（`E0702`）、基于 `quick-xml 0.42.0` 的结构化 SVG 净化（拒绝 `DOCTYPE`/`ENTITY`，移除 `<script>`/`<foreignObject>`/`on*` 事件与外部/`javascript:` URL）以及内容 SHA-256 资产寻址（`assets/<sha256>.<ext>`）。
  - `lower.rs` 实现 `::: table` 严格单表检查（`E0103`）与 `::: figure-group` 网格校验（`columns`/`layout` 互斥、1–6 列、0–64px `gap`、`areas` 严格矩形、每图唯一且无未使用区域，违反报 `E0701`）。
  - `number.rs` & `resolve.rs` 实现表格/图片/图组与子图编号（`1.1` / `1.1(a)` Excel 小写字母，不消耗全局 `figure` 计数器，后续普通图 `1.2`）及图表与子图引用解析（`表 1.1`、`图 1.1(a)`）。
  - `bib.rs` 复用已锁定且含安全补丁的 `hayagriva = 0.10.1` + vendored `citationberg 0.7.0` 实现大小写敏感 BibTeX 重复 key 检测（`E0402`）、缺失 key 检测（`E0401`）、内置 GB/T numeric / APA / IEEE 及本地 `.csl` 样式、`book`/`chapter` 作用域、显式 `::: bibliography` 块（每作用域最多 1 处）及 `bib-<sha256前12位>` 锚点。
- **离线渲染与双数学引擎**（`crates/render-html`）：嵌入 MathJax 4.1.3 最小离线 SVG 运行时（含 `ams`/`newcommand`/`configmacros` 与 12 个核心数学动态字体分片，无 speech blob worker）及 `HAYAGRIVA-NOTICE`；支持三线表（标题在上、顶底 2px、表头 1px、无竖线）、响应式 `figure-group` CSS Grid（窄屏自动降级单列保持源序）、独立/行内参考文献及 `--renderer katex|mathjax` 统一定位锚点与编号元素。

## 验证命令与实际结果

所有测试均在离线锁依赖状态下运行，脱敏日志保存在 本地验收记录（原始 `.log` 文件已按 `.gitignore` 排除出仓库）：

| 检查项 | 平台 | 命令 | 结果 | 证据日志 |
|---|---|---|---|---|
| 失败基线（TDD 红灯） | Windows | `python -m pytest tests/m3 -q --tb=short`（实现前） | exit 1（预期失败） | `m3-red.log` |
| 格式检查 | Windows | `cargo +stable fmt --all --check` | exit 0 | `windows-fmt.log` |
| Clippy 静态检查 | Windows / Linux | `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | exit 0（双平台零告警） | `windows-clippy.log` / `linux-clippy.log` |
| Rust 单元/集成/黄金测试 | Windows / Linux | `cargo test --workspace --locked --offline` | exit 0（53 passed：core 4、parser 10、compiler 11 含 SVG 净化与 chapter/inline bib、render-html 2、M0 spikes 26） | `windows-rust.log` / `linux-rust.log` |
| 真实二进制 CLI 验收 | Windows / Linux | `python -m pytest tests/m1 tests/m2 tests/m3 -q --tb=short` | exit 0（14 passed：M1 3 项 + M2 6 项 + M3 T08–T12 共 5 项） | `windows-cli.log` / `linux-cli.log` |
| 真实离线浏览器验收 | Windows (Edge) | `pnpm test` | exit 0（8 passed：M0 3 + M1 2 + M2 1 + M3 KaTeX/MathJax 双引擎三线表/图组响应式/CSL 跳转/同锚点编号，零外部请求） | `windows-browser.log` |

## 依赖与许可证

- M3 未新增任何外部依赖；接入的 `hayagriva`、`quick-xml` 与内置 MathJax 4.1.3 / NewCM 字体 / Hayagriva CC BY-SA 3.0 署名处置详见 [M3 许可审查](LICENSES.md)。

## 已知限制

- MathJax 内置了 12 个核心数学动态 SVG 字体分片（覆盖常见 `\mathbb`/`\mathcal`/`\mathfrak`/`\mathscr`/箭头/运算符/符号等），未打包非数学文字脚本分片（如阿拉伯语/盲文/西里尔语等，以控制离线二进制体积）。
- 仅支持 BibTeX（`.bib`）文献源；CSL-JSON 与 BibLaTeX 扩展字段按规范留待后续。
- `.ipynb` 源与 `--execute` 留待 M4；交互式图谱、反链与注册扩展留待 M5；增量构建与 `watch`/`serve` 留待 M6。
- 远端 GitHub Actions CI 与 Linux 浏览器 E2E 尚未运行。

## 下一阶段（M4）

M4 交付 Notebook 源适配、受控外部 Python Worker、内容寻址缓存与显式信任授权（T13–T17）：
1. 实现 `.ipynb` 源适配器（解析 Markdown/Code cells、保留 cell id 与原始 byte span、解析 `#| echo/output/eval/warning/label` 指令与静态已有输出）。
2. 将 M0 验证的进程生命周期控制（Windows Job Object / Linux 后代进程组终止）升级为版本化 JSON worker 协议，支持超限截断（`E0505`）、超时/崩溃终止并保留旧产物（`E0502`、T15）。
3. 实现默认禁止自动执行未信任 Notebook（`E0501`、T13），显式 `--execute` + 信任授权后在真实 Python `ipykernel` 环境执行并缓存（T13–T14）。
4. 对 Notebook MIME 输出（Markdown 定理注册、PNG 资产、HTML/SVG 净化与路径越界拦截）进行真实集成验收（T16–T17）。
