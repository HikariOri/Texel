# ADR 0009 — M3 三线表、图组布局、CSL 文献与双数学引擎

状态：采纳；日期：2026-12-10。

M3 在 M2 多页书籍树、确定性编号与全局引用基础上，交付学术出版完整富媒体与离线双数学引擎（T08–T12），不提前实现 M4（Notebook 执行）、M5（交互图谱/注册扩展）或 M6（增量构建/watch/serve）。

## 关键决策

1. **三线表与表格编号（T10）**：
   - `::: table {#tbl-id caption="..."}` 容器仅允许包含恰好一个 GFM 表格且不允许额外正文（否则 `E0103`）；标题渲染在表格上方，支持行内数学与交叉引用。
   - 普通 GFM 表格与具名表格均默认 `numbered=true`，共享 `table` 计数器（默认 chapter 作用域 `{chapter}.{n}`）。HTML/CSS 默认三线样式（顶底 2px、表头 1px、无竖线），单元格内数学继续从原始源 span 抽取 TeX（保留 `\|`）。

2. **图片、图组布局、哈希资产与 SVG 净化（T08、T09）**：
   - 独立成行的 `![alt](path){...}` 作为 `Figure`，支持 `id`/`width`（1%–100%）/`align`（left/center/right）/`caption`/`numbered`；正文内图片不编号但同样校验路径与资产安全。
   - `::: figure-group {...}` 支持 `columns`（或别名 `layout`，同时出现报 `E0701`）、`areas`（每行 `;` 分隔、列数一致、每个区域必须为严格矩形、每子图唯一且无未使用区域，违反报 `E0701`）、`gap`（0–64px）、`caption`、`numbered`。
   - 仅允许 `png`/`jpg`/`jpeg`/`webp`/`svg`/`gif`，路径相对当前源文件且限制在项目根内并拒绝 symlink/reparse，缺图或越界报 `E0702`。
   - SVG 使用 `quick-xml` 0.42.0 进行结构化 XML 令牌净化（拒绝 `<!ENTITY`/`<!DOCTYPE`，移除 `<script>`/`<foreignObject>`/`<iframe>`/`<object>`/`<embed>` 等危险元素、移除 `on*` 事件属性与外部/`javascript:` URL），净化后计算内容 SHA-256 输出到 `assets/<sha256>.<ext>`。
   - 图组占 1 个 `figure` 编号（如 `1.1`），子图继承组号加 Excel 小写字母 `a..z, aa..az`（如 `1.1(a)`）且不消耗全局 `figure` 计数器；后续普通图顺延为 `1.2`。

3. **BibTeX 与 Hayagriva/CSL 文献系统（T11）**：
   - 复用 M0 已锁定且完成 XML 安全补丁验证的 `hayagriva = 0.10.1` + vendored `citationberg = 0.7.0`（`quick-xml = 0.42.0`），不新增外部 Cargo 依赖。
   - `texel.toml` 放开 `[bibliography]`（`sources`、`style`、`scope = "book" | "chapter"`）。默认内置 `gb-t-7714-2015-numeric` 样式，另支持内置 `apa`/`ieee` 或项目内相对路径 `.csl` 文件。打包输出包含 `assets/HAYAGRIVA-NOTICE`（保留 CC BY-SA 3.0 署名与许可说明）。
   - BibTeX key 区分大小写，重复 key 报 `E0402`，引用缺失 key 报 `E0401`。`[@key, pp. 8-10; @key2]` 的 `p.`/`pp.`/`ch.` locator 原样映射为 Hayagriva `SpecificLocator`，不在 Rust 侧手工拼接格式。
   - `book` 作用域默认生成 `references.html`，`chapter` 作用域默认生成 `chapters/<ch-id>-references.html`；显式 `::: bibliography` 容器每作用域最多一处（超限 `E0103`）。书目锚点使用 `bib-<sha256前12位>`，避免与对象 ID 冲突。

4. **KaTeX + MathJax 4.1.3 离线双引擎（T12）**：
   - 放开 `math.renderer = "mathjax"` 与 CLI `--renderer mathjax`。
   - 将 MathJax 4.1.3 最小离线 SVG 运行时（`startup.js`、`core.js`、`loader.js`、`input/tex-base.js`、`input/tex/extensions/ams.js`、`output/svg.js`、`@mathjax/mathjax-newcm-font/svg.js` 及 `LICENSE`，不含违反 CSP 的 speech blob worker）嵌入 `texel-render-html` 二进制；运行时不要求 Node 或网络。
   - KaTeX 与 MathJax 共享完全一致的编译器 DOM 锚点（`#eq-...`）与独立 `.tx-equation-number` 元素，且均采用严格 CSP 与按公式隔离的 macros 拷贝。
