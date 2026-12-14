# 技术选型与可行性
## 决策
Rust stable + Cargo workspace；serde/toml；标准库优先实现 `watch`/`serve`/增量缓存与 CLI；Python nbformat/nbclient/jupyter_client；静态站点使用 KaTeX、MathJax 与第一方 Canvas 图谱脚本。pnpm 锁定本地预排版和浏览器验收依赖。优先使用标准库，不为每一功能添加依赖。
| 模块 | 选择 | 替代与风险 |
|---|---|---|
| Markdown | pulldown-cmark 0.13 系列候选 | offset event 易保留位置；comrak AST 亦可，扩展块须自研；markdown-rs 备选 |
| 参考文献 | Hayagriva | CSL processor；先确认 BibTeX 导入、页码 locator、中文 GB/T 格式，必要时 citeproc 独立进程 |
| 数学 | 浏览器 KaTeX/MathJax 适配器 | 动态模式浏览器加载 CDN 资源，静态模式通过 Node 预编译。离线公式使用静态 MathJax |
| 图谱 | 第一方 Canvas 2D | 客户端有限轮力导向布局，局部图默认上限 300；见 ADR 0042 |
| 搜索 | 初期 JSON 索引+前端过滤 | 大规模再用 Tantivy，中文分词需评估 |
| PDF | 延后 Chromium print | Typst backend 会涉及独立布局语义映射，非直接转换 |
## 文档级验证（2026-12-10）
以下为官方接口证据，不是实际集成测试。版本号在 M0 spike 后锁定，禁止声称已运行。
- https://docs.rs/pulldown-cmark/latest/pulldown_cmark/struct.OffsetIter.html ：event 与源范围配对；测试嵌套、数学、UTF-8 下 offset 精度。
- https://docs.rs/comrak/latest/comrak/fn.parse_document.html ：支持树解析，备选。
- https://nbclient.readthedocs.io/en/latest/client.html ：Notebook 执行、kernel_name、每 cell timeout；不能代替进程级超时和隔离。
- https://docs.rs/hayagriva/latest/hayagriva/ ：CSL 格式化及数据库模型；具体格式兼容待测。
- https://katex.org/docs/api ：render/renderToString；https://katex.org/docs/options.html ：trust、strict；https://katex.org/docs/security ：限制宏扩展。
- https://docs.mathjax.org/en/stable/web/typeset.html ：异步 typesetPromise；动态预览要等待排版，字体须本地化。
## M0 门禁（需要执行的实验）
M0 实验记录见 `docs/milestones/m0/REPORT.md`，选型以 ADR 中的实际结果为准。Hayagriva 原始传递依赖存在 XML 安全公告；使用前必须完成 ADR 0005 所述补丁验证，不能直接采纳原始锁文件。
| Spike | 成功阈值 | 失败处理 |
|---|---|---|
| parser | 20 个 fixture，UTF-8、嵌套 div、代码遮蔽、表格 math 无错位 | 试 comrak；仍失败则修明确语法 |
| nbclient | 2 cells 共享变量、PNG、Markdown MIME、超时可终止进程 | 修 worker；不执行替代模式继续可用 |
| CSL | 中文 numeric 与英文 author-date golden、重复引用、locator | 切 citeproc；记录 ADR |
| render | 两种 renderer 在断网下运行，20 个公式、同锚点编号 | 限制兼容子集，报告 unsupported |
| graph | 1000 nodes/3000 edges 局部过滤与点击可用 | 虚拟化/局部查询 |
M0 输出 ADR、锁文件和测试日志。不要硬编码未经验证的最新版本；CI 固定 toolchain 与依赖，审查许可证及安全公告。

## M0 实测选型（2026-12-10）
pulldown-cmark 0.13.6；Hayagriva 0.10.1 + 本地 citationberg 0.7.0 补丁（quick-xml 0.42.0）；KaTeX 0.19.1；MathJax 4.1.3 + 同版 newcm 本地字体；nbclient 0.11.0 / nbformat 5.11.1 / ipykernel 7.4.0 / jupyter_client 8.10.0。精确传递依赖见锁文件。相关验证记录见 `docs/milestones/m0/REPORT.md`。

## M7–M10 多作品出版

清单编辑使用 toml_edit 0.25.21（MIT OR Apache-2.0）。静态与动态 MathJax 新增 @mathjax/mathjax-newcm-font 4.1.3（Apache-2.0），沿用已有 pnpm 锁及 CDN 边界。

[使用示例](../manual/09-publication.md)

M28 已移除 Cytoscape.js；图谱脚本沿用第一方 MIT 许可，没有新增 Node 依赖。历史 spike 记录保留原结果。
