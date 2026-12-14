# Testing & acceptance
Rust unit/integration + golden snapshots；Python pytest/真实 ipykernel；离线 Playwright E2E；Windows/Linux CI。固定随机种子、locale、fixture outputs；禁止依赖公网。每阶段必须新增回归 fixture，CI cargo fmt/check/clippy/test、Python pytest、pnpm test。黄金文件更新需人工 review，不得自动掩盖回归。
| Case | 输入 | 预期 |
|---|---|---|
| T01 | 普通 Markdown + code 内 :::/@id | 保持字面，GFM 正常 |
| T02 | 4 冒号外层、3 内层、中文 CRLF | 正确树 + span |
| T03 | 未闭合块/重复属性 | E0101/E0102，无发布 |
| T04 | 两文件定义与前向引用 | label 正确，href 可点 |
| T05 | 重复 ID、缺引用 | E0202/E0201 两处位置 |
| T06 | 插匿名 theorem，重排 section | 更新后号，不改 ID |
| T07 | numbered=false | 不占 counter，format=number 报 E0205 |
| T08 | 图组 areas 非矩形/缺图 | E0701/E0702 |
| T09 | 图组+子图+普通图 | 1.1/1.1(a)/1.2 |
| T10 | 表含公式 | 三线，无竖线，标题在上 |
| T11 | BibTeX 重复/缺失、locator | E0402/E0401；CSL golden |
| T12 | KaTeX / MathJax | 本地资源，锚点编号相同 |
| T13 | 2 cells x=2 / print(x+1) | 3，未授权不执行 |
| T14 | echo=false、output=false | 不显示相应项，隐藏对象不注册 |
| T15 | 超时 / kernel crash | E0502，终止，旧产物保留 |
| T16 | MIME Markdown 定理 / PNG | 正常符号与资产 |
| T17 | Notebook script/evil SVG/path traversal | 无脚本，拒越界 |
| T18 | graph 引用环/依赖环 | 前者合法，后者 W0601 |
| T19 | full vs incremental | deterministic manifest files hashes 相同 |
| T20 | 源/输出文件冲突 | 失败且不覆盖 |
| T21 | 自定义环境 | 无须改 parser，编号与图谱正确 |
| T22 | 目录跨 Part | global 与局部一致 |
| T23 | Windows Unicode 路径 | 读取成功，大小写冲突拒绝 |
诊断其余：E0104 unsupported nesting、E0105 heading mismatch、E0301 counter、E0501 untrusted、E0505 size、E0701 layout、E0702 asset；error 阻断发布，warning 不阻断，--json 有稳定 code/span。
## 性能目标（待测，不是承诺）
参考 i5/Ryzen 5 级 CPU、16GB RAM、SSD，记录 CPU/OS/版本。1000 sections、每页 2KiB、10k symbols，禁 notebook 执行：release clean build 目标 5s 内，峰值 RAM 512MiB 内；单页编辑后 1s 内（M6），graph local 300 nodes 交互 30fps；超标先 profile 不盲目优化。测试 100k symbols stress 不崩溃。离线 E2E 拦截网络请求；检查所有 href；截图仅辅助，DOM 断言优先。

## M7–M10 多作品出版

cargo test -p texel-cli --test publication 覆盖创建、导出、引用隔离和增量更新。pnpm test tests/browser/publication.spec.js 验收主题一致性、NewCM、跨作品反链、表格对齐和锚点高亮清除。pytest tests/m4 继续用真实内核验收。沿用 Windows/Linux Rust 与 Python 矩阵及 Windows 浏览器作业。

[使用示例](../manual/09-publication.md)

## M11　按章编排

`cargo test -p texel-cli --test chapter_layout --locked` 覆盖单文件与分节输入、真实命令创作、清单冲突双位置、重复 ID、错误不发布、按章复用与全量一致性。浏览器用 `pnpm test tests/browser/publication.spec.js` 点击[示例书](../../tests/m11/fixtures/chapters)的全书、Part 和章内目录，核对同页及跨章引用和反链。

## M12　书籍分层引入

解析器测试 `include` 校验字节位置和字面量。CLI 测试 `chapter_layout` 追加两级引入、相对路径、重排和失败保护。浏览器核对[分层示例](../../tests/m12/fixtures/include)的跨章往返，并对比两种编排方式的同章截图。真实内核测试 `test_v2_notebook_in_chapter` 验证授权、输出和标题错误定位。

## M13　配置与命令参考

`python -m pytest tests/m13 -q` 将 CLI 手册的 `text` 用法块与帮助中的子命令、长选项逐项对照。修改命令时同步编辑[命令参考](../manual/06-cli.md)和[官网速查](../../site/guide/chapters/cli-diagnostics.md)。测试读取[配置参考](../manual/02-project.md)中的最小示例、按节重置与自定义格式片段，实际运行 CLI 校验结果。`pnpm test` 通过本地锁定资源拦截器记录四种数学组合请求的 URL，检查章页公式编号和未编号公式。

## M14　示例重建

`python -m pytest tests/m14 -q` 读取[示例目录](../../examples/README.md)，确认四个示例均已登记，在临时副本中逐条运行 `sh` 代码块里的 `texel` 命令，并检查编号、Part 引入顺序、Notebook 输出、文献、附录、跨作品链接与外观资源。执行 Notebook 的命令使用测试本地内核，同时覆盖相对 `--project` 路径。静态数学命令仅在 Node.js 能从 `workers/math` 解析锁定的 `mathjax` 与 `katex` 包时运行，否则跳过；CI 的 Rust 与 CLI 作业未安装 Node 依赖，静态渲染由浏览器作业覆盖。测试还扫描 README、手册、站点说明、脚本、测试与 Rust 源码，禁止引用不存在的 `examples/名称`。`pnpm test` 中的出版与 M5 浏览器用例改用 `examples/site` 和 `examples/textbook`。

## M15　官网

`python -m pytest tests/m15 -q` 确认 [site](../../site/texel.toml) 是登记 `guide` 与 `notes` 两本书的 v2 站点，`site/textbook` 与 `examples/textbook` 逐文件一致，且站点根包含示例书所需的宏、环境和文献。测试在临时副本中运行 `check` 与 `build`，要求无警告，检查两本书的章页、跨作品链接，并逐一解析全部 HTML 中的相对链接、锚点与资源。另核对 Pages 工作流仍发布 `site/dist/html`。修改 `examples/textbook` 后运行 `python scripts/sync_site_demo.py` 同步官网副本，测试还在临时目录中验证该脚本的新增、更新、删除与 `--check`。

## M16　作品元数据

`python -m pytest tests/m16 -q` 在临时目录构建含两本书和一个博客的站点，检查首页分组名、副标题、作者、`<time>` 日期与更新日期、标签、简介和站长信息，确认页脚只出现一次且位于全部 v2 页面的正文之后。另验证英文界面标签、独立书的日期与页脚，以及非法日期、早于首版的更新日期、不安全链接协议、空字段、未知字段、缺失头像和独立书的 `[profile]` 均被拒绝且不写产物。M14 用例同时检查 `examples/site` 的新字段。

## M17　三语文档

维护中文、英文和日文的同名手册页，保留标题与语言导航之间的空行。更新译文后运行 `python scripts/sync_site_guides.py`，将正文同步到网站。英文和日文的 overview 单独维护。同步脚本按固定章 ID 组合正文，不修改手册、中文指南或示例书。运行 `python scripts/sync_site_guides.py --check` 可只检查差异。

`python -m pytest tests/m15 tests/m17 -q` 核对所有官网指南的章 ID、各章互链、网址锚点和资源、教材引用、手册导航、CLI 用法、诊断码与示例命令，实际构建两种译文中的最小书籍和编号配置。`pnpm test` 在浏览器中从中文配置章切换到英语、日语再回到中文。

## M18　分发与安装

先备齐 Cargo 锁定源码并构建 CLI，运行 `python -m pytest tests/m18 -q`。Windows 走 ZIP，Linux 走 tar.gz。同一可执行文件打包两次，比较字节，校验 SHA-256、worker、锁文件、Cargo 依赖和许可链接。将解压出的 CLI 与教材复制到 worker 目录外，清空 PATH，构建含已保存输出和文献的教材。现有两平台 CI 的 pytest 步骤自动收集此用例。

发行包用 `python scripts/package.py` 生成。即使指定 `--skip-build`，也需要 Cargo 获取锁定的依赖源码来收集许可材料。变更清单和补丁时，按 [M18 报告](../milestones/m18/REPORT.md) 重新检查每个 crate 的包装、依赖树与安装结果。

## M19 Rustdoc

在仓库根目录运行以下命令。它们与 CI 的文档检查等价，最后一行仅运行示例。完整的 `cargo test --workspace --locked` 也会运行它们。

```sh
RUSTDOCFLAGS="-D warnings -D missing_docs" cargo doc --workspace --no-deps --locked
cargo test --workspace --doc --locked
```

在 PowerShell 中可临时设置环境变量，并在生成文档后恢复。

```powershell
$previous = $env:RUSTDOCFLAGS
try {
    $env:RUSTDOCFLAGS = "-D warnings -D missing_docs"
    cargo doc --workspace --no-deps --locked
} finally {
    $env:RUSTDOCFLAGS = $previous
}
cargo test --workspace --doc --locked
```

从 `target/doc/texel_compiler/index.html` 进入 `Compiler::run`，查看从检查到发布的示例。配置与数据模型、解析和渲染各自位于同级目录 `texel_core`、`texel_parser` 和 `texel_render_html`。修改公开接口时同步更新说明，尤其要说明可选结果何时缺失、失败如何报告、调用会写入哪些文件。示例应断言可观察的结果。

## M20　配置键与标题冲突

运行 `cargo test -p texel-cli --test chapter_layout --locked` 检查章、节和 Part 的标题冲突，以及拼写提示。用 `cargo build --bin texel --locked` 构建后运行 `python -m pytest tests/m20 -q`，对同一批临时文件比较 `check` 的纯文本和 `build --json`。检查 CRLF、中文列号、带引号的键、嵌套清单、同名标题、并列候选、原文件与旧产物保护。

添加配置键时同时检查 [ManifestKind 的候选表](../../crates/compiler/src/diagnostics.rs)和对应的拼写错误用例。清单加载器仍决定是否接受配置。改动诊断文档后同步三语指南，命令见 M17。

## M21　三语诊断

运行 `cargo test -p texel-cli --test chapter_layout --locked` 验证不同语言下的标题冲突与回退。构建 CLI 后运行 `python -m pytest tests/m21 -q`，对同一临时项目连续使用三种语言。对照纯文本和 JSON，比较错误码、退出码、位置、顺序和构建产物。用 `python -m pytest tests/m4 -q` 在已有的本地内核环境下检查真实异常的日文提示和原始异常内容。

仅检查特定译文的子进程用例应显式设置语言。其他测试核对结构化字段、文件名、候选键或建议 ID。新增诊断同时填写中文、英文和日文模板。

## M22　复制代码

运行 `cargo build --bin texel --locked`，再运行 `pnpm test -g "copy code"`。浏览器打开由 [M22 示例](../../tests/m22/fixture)生成的章页，捕获剪贴板接口收到的文本，核对高亮、缩进、空行、转义和末尾换行。覆盖键盘与点击、拒绝授权、缺少接口、状态复位和打印。完整 `pnpm test` 还检查 Notebook 输出没有复制控件。

## M23　图片灯箱

运行 `cargo build --bin texel --locked` 和 `pnpm test -g lightbox`。浏览器从教材的线性代数章加载真实 SVG，在 320 像素视口检查按钮尺寸、拖动、切图、复位与焦点返回。官网概览页用于单图触摸操作和横竖屏切换。测试服务器应以 `image/svg+xml` 提供 SVG，先验证图片解码再测缩放。

## M24　排版示例

运行 `cargo build --bin texel --locked` 后执行 `python -m pytest tests/m24 -q -rs`。测试直接从[排版规范](../spec/TYPOGRAPHY.md)的“修改前”和“修改后”提取两个四反引号 Markdown 代码块。在同一临时项目依次编译，检查编号、引用、链接、代码和源文件字节。动态模式检查输出的 TeX 节点，静态模式调用本地 KaTeX 与 MathJax。缺少本地运行时或相应依赖时，记录对应跳过项。另以非法的行内定界符验证语法错误。

## M25　自动排版

运行 `cargo build --bin texel --locked` 和 `python -m pytest tests/m25 tests/m13 -q`。使用临时文件和真实教材副本，核对预览不写入、检查退出码、显式写回、CRLF、无末尾换行、重复执行、越界拒绝、错误输入和自定义环境。排版前后编译同一章，比较公式编号和引用目标。用 `cargo test --workspace --locked` 运行公开接口的示例。

## M27　本地视频

运行 `cargo build --bin texel --locked` 和 `python -m pytest tests/m27 -q` 验证视频、封面、哈希、去重、失败时保留旧产物及预览服务器的字节范围。运行 `pnpm test -g "local video"` 在浏览器中通过实际 CLI 播放并跳转。测试使用[本地行波样例](../../tests/m27/fixture)，无需下载媒体或安装转码器。

## M28　原生图谱

构建 CLI 后运行 `python -m pytest tests/m28 tests/m5 tests/m18 -q` 和 `pnpm test tests/m28/browser.spec.js tests/m5/browser.spec.js`。真实编译 [fixture](../../tests/m28/fixture) 生成 310 个节点（两个章），含 301 条星形关系、19 条局部密集关系及三个孤立对象。对照 300 节点截断局部图、全局分组、筛选与空图，验证节点拖动、空白平移、缩放锚点、窄屏适应、主题、像素淡化、键盘和原文跳转。比较两次无缓存完整输出的全部字节，确保不修改源文件。连续 90 帧缩放记录帧间隔均值和 P95，并附 CPU、OS、浏览器版本；这是本机交互测量，不替代目标硬件验收。浏览器 CI 扩展到 Windows Edge 和 Linux Chromium。
