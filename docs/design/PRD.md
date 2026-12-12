# PRD
## 目标
本地优先的数学知识库与独立科学文档编译器；用户直接持有 Markdown、ipynb、BibTeX 和资源文件。CLI 与离线静态 HTML 阅读产物为交付形态。非目标：桌面 GUI 应用、形式化证明验证器、云同步、多人编辑、任意 LaTeX 文档兼容。
## 需求与追踪
| ID | 必需功能 | 验收阶段 | 权威规范 |
|---|---|---|---|
| R01 | CommonMark/GFM 与可扩展数学语义 | M1 | LANGUAGE_SPEC |
| R02 | 执行 ipynb、MIME 输出、代码显示开关 | M4 | NOTEBOOK_SPEC |
| R03 | Part/Chapter/Section、全局及 Part TOC | M2 | CONFIG_SPEC |
| R04 | 定义定理证明引理等 | M1 | LANGUAGE_SPEC |
| R05 | 跨文件公式图表环境引用 | M2 | REFERENCE_SPEC |
| R06 | BibTeX、CSL 引用 | M3 | REFERENCE_SPEC |
| R07 | 全部结构及语义对象编号 | M2 | NUMBERING_SPEC |
| R08 | 默认三线表 | M3 | LANGUAGE_SPEC |
| R09 | 对象级图谱与反链 | M5 | GRAPH_SPEC |
| R10 | KaTeX/MathJax 可选 | M3 | TECH_STACK |
| R11 | 独立 CLI、稳定 IR、增量构建、watch/serve 与诊断 | M1–M6 | COMPILER_SPEC |
| R12 | 多图、子图引用、自定义布局 | M3 | LANGUAGE_SPEC |
## 工作流
创建项目→在用户偏好的编辑器或 Jupyter 中编写 Markdown/ipynb→使用 CLI 编译（或 `watch`/`serve` 增量预览）→修复诊断→在浏览器阅读、悬停引用、检索和探索图谱。移动文件只更新书籍配置，不修改对象 ID；重排章节自动更新引用显示。外部笔记默认不执行。
## 质量要求
Windows 11 与 Linux CLI 双平台验证；静态 MathJax 支持离线阅读公式。动态模式及静态 KaTeX 允许访问锁定版本的数学 CDN。UTF-8 中文可用；所有源文件只读构建；错误包含文件/单元/位置；构建输出可复现（Notebook 非确定性除外，锁定执行缓存）；键盘可操作及图谱替代列表。性能目标见 TESTING。
## 优先级
M1–M3 文档出版 MVP；M4–M5 满足全部语义与离线阅读功能；M6 完成增量构建与 `watch`/`serve`；M7+ LSP、PDF、第三方 WASM、跨语言内核、全文搜索优化等。无商业账户或云服务依赖。

## 主题（ADR 0013）
输出 HTML 同时支持 light 与 dark：默认跟随 prefers-color-scheme，导航栏提供切换按钮，选择存入 localStorage（键 texel-theme）；无脚本时回退到媒体查询。公式、代码、图谱均随主题变化。

## M7–M10 多作品出版

R13 多作品与独立书稿、文章根。R14 按清单选择发布并保留限定引用预览。R15 学术排版及 NewCM。验收覆盖作者创建、读者导航、错误诊断与未收录正文隔离。

[使用示例](../manual/09-publication.md)
