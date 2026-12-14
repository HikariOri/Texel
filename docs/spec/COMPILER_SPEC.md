# Compiler
M6：init/check/build/trust/graph/watch/serve 支持多页 Markdown + Notebook（`.ipynb`）、`[numbering]`、`[bibliography]`、`[notebook]`、`[graph]`、`[environments]`、三线表、图片/图组、知识图谱与反链/对象搜索、增量解析缓存与按页 resolved hash 差异渲染、取消令牌与进度事件、`--renderer katex|mathjax` 与 `--execute` / `--no-cache`。未信任执行报 E0501，执行超时/错误报 E0502，输出超限报 E0505，显式 `depends_on` 依赖环报 W0601（不阻断发布）。build 失败不覆盖上次成功产物。
CLI: texel init [path]; build/check [--project PATH] [--execute] [--renderer katex|mathjax] [--math-mode dynamic|static] [--json]; serve/watch（M6）；graph（M5，导出 JSON）。exit 0 success，1 文档/执行错误，2 CLI/config error，130 cancellation。check 不发布 dist；仅 --execute 且信任后执行代码。命令不得修改 notes。
## Pipeline
| Phase | input → output | invariant |
|---|---|---|
| load | config→ordered project | 唯一结构 ID，有效路径 |
| prepare | source→prepared sources | Notebook MIME 及 assets 记录 |
| parse | source→AST | 原始 span |
| lower | AST→BookIR | 属性/布局和 schema 验证 |
| collect | IR→symbols | ID 唯一 |
| number | IR/symbols→numbers | 顺序确定 |
| resolve | symbols→refs/cites | 无未解析目标 |
| graph | refs/relations→Graph | endpoint 有效 |
| render | resolved→HTML/assets | 转义、相对链接、按数学模式限定资源来源 |
| emit | staging→manifest/dist | 成功才发布 |
可并行 prepare/parse/lower（不同 notebook 独立 kernel）；编号、引用顺序全局稳定。诊断聚合，但破坏 invariant 时跳过依赖阶段，不输出貌似成功的 HTML。所有 pass 可取消；进度包含 phase/current/total。
```rust
trait Pass { fn name(&self)-> &'static str; fn run(&self, ctx: &mut Context)-> Result<(), Fatal>; }
trait MathRenderer { fn assets(&self)-> Vec<Asset>; fn render_placeholder(&self, tex: &str, display: bool)-> Result<SafeHtml, Diagnostic>; }
trait OutputBackend { fn emit(&self, book: &ResolvedBook, staging: &Path)-> Result<Manifest, Fatal>; }
struct Diagnostic { code: String, severity: Severity, message: String, primary: Option<SourceSpan>, related: Vec<SourceSpan>, hint: Option<String> }
```
Math renderer 支持 `dynamic`（默认）与 `static` 双模式：`dynamic` 输出转义后的 `data-tex`，在浏览器端从锁定精确版本的 jsDelivr CDN 加载 KaTeX（`0.19.1`，含 `contrib/copy-tex`）或 MathJax（`4.1.3` + `mathjax-tex` 经典字体或 NewCM 字体 + `ui/menu`），不再将 KaTeX/MathJax 嵌入二进制；`static` 通过可选本地 Node worker（`workers/math/render_math.mjs`）+ `.texel/cache/math/` 内容哈希缓存在构建期预编译（`mathjax` 输出经 `sanitize_svg` 净化的纯内联 `<svg>`，公式无需 JS 或 CDN；`katex` 输出静态 HTML+MathML，通过 CDN 加载 `katex.min.css`、字体与 `copy-tex.min.js`，省略 `katex.min.js`；缺少 Node/worker 时报 `E0002` 不静默降级）。编号独立 HTML 元素；KaTeX `trust=false/maxExpand=1000`；MathJax 禁 `require`/外部扩展与 blob speech worker；不共享可变 macros；CSP 仅对需要在线数学资源的页面放行 `https://cdn.jsdelivr.net`。
## Manifest
schema_version, config_hash, files[{path,sha256}], page_ids, generation；持久 manifest 不含 wall-clock。发布前检查链接和资源存在，拒绝 dist 下 symlink 指向根外。Windows 无法原子替换非空目录，使用 staging/backup rename+rollback，遇占用报告错误，不删除旧版本。仅删除此前 manifest 管理的生成物，未知文件拒绝覆盖。
## 增量
M1–M5 全局语义重算 + notebook/parse cache；M6 diff 渲染。cache key = schema/compiler+source bytes+syntax/config hash；执行 cache 单独；编号/引用更新后比较每页 resolved hash（含引用标签、路径、TOC、文献、反链）；影响传播到依赖页面；构建依赖图不等同语义图。主题、资源、CSS、renderer 变化失效相应层级。缓存损坏丢弃重算。全量/增量输出字节相同（固定 outputs）。

## M7–M10 多作品出版

create PATH 必选 --project、--book、--blog 之一，--collection 仅配 --blog。add 支持 book/blog/part/chapter/section/appendix，创作支持 --dry-run。create --collection 与 --project 或 --book 同用时必须在写文件前报参数错误，退出码 2。仅 init、trust、check、build、graph、watch、serve 提供 --json。详见[命令参考](../manual/06-cli.md)。v2 build/check/watch/serve 接受 --book ID、可重复 --blog ID 或 --all-blogs，三者互斥。--output 指定根内相对目录。全量索引、选中执行与发布，汇总后做链接验证。

[使用示例](../manual/09-publication.md)

## M11　按章布局

每个 Markdown 文件只解析一次，命中解析缓存后仍按最新清单校验结构。章标题或节标题错误会阻断引用解析和发布，保留上次成功结果。全书和 Part 目录链接到章与节。章页开头给出本章目录，正文按节顺序输出。manifest 的正文页 ID 取作品限定的章 ID，节统计排除导言。页缓存以整章为单位，覆盖有序节内容、目录、编号、引用、书目和反链变化。章页的反链在正文之后汇总为一个区块，见 [ADR 0029](../adr/0029-chapter-backlinks.md)。

`add section` 为清单编排的章生成带 H2 的 Markdown，指定 `--notebook` 时生成空 Notebook。`add chapter` 与 `add section` 不得向已用 `source` 编排的父项写入子表。

解析缓存保留原始 `Include` 节点。每次编译根据最新的 Part、章和节声明展开，逐层解析相对路径并按声明顺序建树。结构错误阻断发布。引入的正文沿用独立源文件及其字节位置。只在内存中消费指令，不修改缓存 AST、清单或原文。

## M18　安装与分发

源码安装的 `texel` 可独立编译 Markdown 和 Notebook 已保存的输出。平台发行包保持同级 `bin/` 与 `workers/`，附带 `package.json`、`pnpm-lock.yaml`、`workers/python/requirements.lock`、示例和三语手册。用户单独准备外部运行环境。可用 `TEXEL_MATH_WORKER` 指向可信脚本，用 `TEXEL_WORKER_DIR` 指向含 `texel_worker/` 的可信目录。

发行包根目录保留第一方 LICENSE。THIRD-PARTY-LICENSES.md 列出锁定的 Rust 第三方包及声明许可，licenses/ 保存随附许可和通知。生成教材时继续输出 Hayagriva 通知。M28 的第一方图谱脚本沿用根目录 MIT 许可，已移除 Cytoscape 运行时和对应许可项。详见 [ADR 0033](../adr/0033-distribution.md)。

## M20　诊断明细

编译器诊断保留原有 `code`。未知配置键为 E0002（退出 2），增加 `reason = "unknown_field"`。清单与 Markdown 的标题文字不一致为 E0105（退出 1），增加 `reason = "title_mismatch"`。层级、ID 和类型错误不标为上述原因。JSON 的 `primary` 与 `related` 仍用原始 UTF-8 半开字节范围。`position`、可选的 `related_positions` 分别给出主位置、与关联范围同序的行列，从 1 开始按 Unicode 标量计数。未提供的新增字段省略。

纯文本显示已知的文件、行、列及 `hint`，缺少行列时保留字节范围。标题冲突提示明确 H1 或 H2 应使用的标题及对应的 TOML `title` 可选值，不改写输入。见 [ADR 0035](../adr/0035-actionable-diagnostics.md)。

## M21　诊断语言

首次使用时按 `LC_ALL`、`LC_MESSAGES`、`LANG` 顺序取第一个去除首尾空白后非空的值。取 `-`、`_`、`.` 或 `@` 之前的完整主语言标记，忽略 ASCII 大小写。`zh` 使用简体中文，`ja` 使用日文，`en` 使用英文。未知语言、`C` 和 `POSIX` 均回退到英文，不再尝试更低优先级的变量。无有效变量时，Windows 使用当前用户的界面语言，其他平台默认英文。运行中的 `watch` 和 `serve` 沿用同一选择。

语言只影响作者诊断的 `message`、`hint` 和关联位置说明。纯文本前缀、JSON 字段、`code`、`reason`、严重性、主位置与关联位置、退出码保持一致。编译器聚合诊断按源文件、起始字节和错误码稳定排序，同键保留产生顺序。解析缓存只读写无诊断结果。诊断语言不参与读者内容、编号、图谱或发布路径的生成。命令帮助、成功消息和外部错误详情可以保留原文。见 [ADR 0036](../adr/0036-diagnostic-language.md)。

## M22　正文代码复制

HTML 阅读器为正文中的代码块提供原生复制按钮，排除行内代码和 Notebook 输出。仅在用户点击或键盘激活时将代码节点的纯文本交给剪贴板。保留代码内容的缩进、制表符、空行和末尾换行，不包含语言标签、按钮文案和高亮标记。

按钮文案跟随 HTML 页面语言，支持中文、日文，其他语言显示英文。成功、接口不可用和写入被拒绝时均给出反馈，约两秒后复位。写入未完成时忽略同一按钮的重复激活。禁用脚本或打印时仍可阅读代码。见 [ADR 0037](../adr/0037-code-copy.md)。

## M23　图片灯箱

正文单图、图组子图和 Notebook 图片可点击打开，也可聚焦后按 Enter 或空格打开。行内图片与链接内的图片除外。原生模态对话框打开后聚焦关闭按钮，Tab 与 Shift+Tab 在工具栏内循环，跳过禁用的切图按钮。按钮至少为 40 × 40 CSS 像素。按钮名称和提示使用页面语言，中文、日文以外默认英文。

左右键循环切换同页图片。点击图片在放大和初始视图间切换。滚轮、加减按钮与加减键以 25 个百分点调整倍率，范围为 50% 至 400%。放大后可拖动查看溢出部分，调整视口时重新限制偏移量。点击百分比、按 `0` 或切图恢复 100% 并居中。Esc、关闭按钮或点击背景关闭灯箱，焦点返回打开灯箱的正文图片。见 [ADR 0038](../adr/0038-lightbox.md)。

## M25　Markdown 自动排版

`texel format <FILE> [--project PATH] [--check | --write]` 接受单个项目相对 POSIX 路径，后缀为 `.md`。根目录默认当前目录。禁止越界、符号链接和重解析点。不要求清单，存在根 `texel.toml` 时读取自定义环境定义。不会执行 Notebook、解析引入文件、重建站点或写缓存。

默认以 UTF-8 输出完整结果，不附加换行。`--check` 只检查，干净时返回 0，需要修改时返回 1 并在标准错误中提示文件。`--write` 显式请求写回，只替换内容有变化的文件。解析错误返回 1，参数、路径、配置或 I/O 错误返回 2。解析失败时不写回。

首版只插入 ASCII 空格，处理段落、列表、正文容器、脚注和表格文本。汉字与 ASCII 字母或数字之间、百分号或度数符号与后续汉字之间、汉字与行内代码、数学、引用和文献节点相接处补空格。紧随数字的单位限于 `KB MB GB TB KiB MiB GiB ms Hz kHz MHz GHz kg km cm mm`。保留“豆瓣FM”的连写。其他专名由作者核对。

跳过标题、块引用、链接、图片、引入指令、公式及代码内容和属性。原始文本与解码值不一致时跳过该文本节点，疑似 HTML、路径和转义内容保守跳过。完整[排版规范](TYPOGRAPHY.md)还包含人工编辑建议。见 [ADR 0040](../adr/0040-markdown-format.md)。

## M27　本地视频资源

编译器读取源文件相对路径下的视频，MP4 检查起始 ftyp 标记，WebM 检查 EBML 头与开头 4096 字节内的 webm 标记。检查不保证文件完整或编解码器兼容。构建将原始视频写入 `assets/<sha256>.<ext>`，复用同一内容与后缀的产物，发布前检查 src 和 poster。页面输出带 controls、playsinline 和 preload="metadata" 的 video。悬停预览仅保留文字。

`texel serve` 按扩展名返回 video/mp4 或 video/webm，支持单段 Range，包括开放结束和后缀区间。有效范围返回 206 和 Content-Range，越界返回 416；多段请求回退到完整响应。详见 [ADR 0041](../adr/0041-local-video.md)。
