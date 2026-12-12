# Architecture
## 边界
Rust 编译器不依赖 GUI、Python 或 Node 的内部实现；通过协议调用可替换 worker。CLI 调用统一 compiler service，产出静态 HTML 与 JSON 索引。静态 MathJax 内嵌 SVG，动态数学与静态 KaTeX 的浏览器依赖见[渲染表](../manual/07-output-themes.md#数学渲染)。源数据与派生缓存分离，缓存可删除重建。
```mermaid
flowchart TD
 A[Markdown 和 Notebook] --> B[源适配器]
 B --> C[AST 和语义 IR]
 C --> D[符号与编号]
 D --> E[解析引用]
 E --> F[Resolved IR]
 F --> G[HTML 输出]
 F --> H[图谱与索引]
 G[HTML 输出] --> I[CLI 与静态阅读器]
 H[图谱与索引] --> I
```
## Workspace 初始拆分
`crates/core`（配置、span、AST、IR、诊断）；`crates/parser`；`crates/compiler`（符号、编号、引用、图谱、增量缓存、`watch`/`serve`）；`crates/render-html`；`crates/cli`；`workers/python`。进一步拆 crate 以依赖边界与规模为依据，禁止空壳式过度拆分。
依赖方向 cli→compiler→parser→core；render-html→core；compiler 向 renderer 注入 trait，不循环依赖。Python 与 JS worker 不访问内部 Rust 对象，只用版本化 JSON。
## 存储
源：texel.toml、book.toml、notes、assets、references.bib。生成物：.texel/cache、.texel/index.sqlite、dist/html。输出页面路径由 section ID 生成（pages/sec-x.html），锚点使用对象 ID；主页 index.html，Part TOC parts/part-x.html，Chapter TOC chapters/ch-x.html。静态 JSON graph.json/symbols.json 使用相对链接。路径缓存键采用项目相对 POSIX path，文件系统操作通过 canonicalize 防止越界；Windows 大小写碰撞报错。
## 服务接口
BuildRequest {project_root, mode: Check|Build, execute: bool, renderer_override?, cancellation}; BuildReport {status, diagnostics, manifest?, stats}; Compiler::build(request, progress_sink) 不直接写 stdout。CLI、人机界面通过不同 sink 订阅。构建一次只允许一个发布者；并行解析但按书籍顺序分配编号。每次构建的 snapshot 绑定 generation，旧预览事件不得覆盖新版本。临时目录构建成功后发布，失败保留上次成功输出。
## 安全及部署
用户输入、Notebook HTML、SVG、链接和扩展属性都是不可信数据。禁 raw HTML 默认；转义文本与属性、限制 URL scheme、净化 MIME HTML/SVG，外部链接明确标注；CSP 禁任意脚本（`connect-src 'none'`）。`serve` 预览服务仅绑定本机回环并严格限制在发布目录内。Notebook 执行授权不等于沙箱。分发时打包字体、渲染 JS、主题；Python 作为用户配置的外部环境。依赖许可证和 SBOM 在发行时审计。

## M7–M10 多作品出版

v2 根清单 → 有序作品与选择集 → 按作品复用 prepare → 编号和限定符号表 → 解析、建立反链与预览依赖 → 选择发布 → 统一验证和原子切换。仅选中作品接收 execute。v1 沿用单书入口。

[使用示例](../manual/09-publication.md)

## M11　章布局

[ADR 0025](../adr/0025-chapter-layout.md) 在 v2 书籍中增加可选章布局。将一份已解析的 Markdown 按顶层 H2 分为借用原文位置的块序列，复用节级降低、编号和引用解析。编译器决定页路径与锚点，HTML 后端按章合并正文和缓存依赖。

## M12　书籍分层引入

[ADR 0026](../adr/0026-book-includes.md) 将 v2 书籍正文统一为一章一页。解析器保留带源位置的引入节点。编译器遍历 Part、章、节，在父文件所在目录解析子路径，按声明顺序构造章节树。编排时读过的 AST 直接交给后续阶段，按原文件解析图片与诊断位置。HTML 后端只消费展开后的章节结构。
