# PRD（Texel v2）

> 权威决策：[ADR 0050](../adr/0050-v2-rust-engine-and-node-ssg.md)

## 1. 产品目标与定位

Texel 是一个**本地优先的学术笔记、电子书与个人博客静态站点编译器**：
- **核心价值**：用户直接以纯文本 Markdown（含 YAML Frontmatter）、Jupyter Notebook（`.ipynb`）与 BibTeX 持有全部知识资产，获得学术级自动编号、跨文件/跨作品交叉引用、CSL 参考文献、交互式知识图谱与现代极简静态网站。
- **交付形态**：通过 npm / pnpm 安装的纯 CLI 工具链（`texel` npm 主包 + 跨平台内置 Rust 编译引擎二进制），输出完全静态的 SSG HTML 站点与本地 HMR 开发预览服务。
- **明确非目标**：桌面 GUI 客户端、形式化证明验证器、云端托管与多人实时协作、任意 LaTeX 文档完整兼容。

## 2. 核心功能需求与规范追踪

| ID | 需求 | 权威规范 |
| --- | --- | --- |
| R01 | CommonMark/GFM 与可扩展数学语义环境（定理/定义/证明等 18 种内置 + 声明式自定义）及 Callout | [LANGUAGE_SPEC](../spec/LANGUAGE_SPEC.md) |
| R02 | Jupyter Notebook（`.ipynb`）单章适配、可选受信任执行、MIME 净化与代码/输出开关 | [NOTEBOOK_SPEC](../spec/NOTEBOOK_SPEC.md) |
| R03 | Markdown + YAML Frontmatter 组织博客（`blogs/<slug>/index.md`）、有/无 Part 书籍（`books/<slug>/`）与关于页；单文件原子章，统一 `#` 为章、`##` 为节 | [CONFIG_SPEC](../spec/CONFIG_SPEC.md) |
| R04 | 跨文件、跨作品公式/图表/环境/章节自动编号与前向交叉引用 | [NUMBERING_SPEC](../spec/NUMBERING_SPEC.md) · [REFERENCE_SPEC](../spec/REFERENCE_SPEC.md) |
| R05 | BibTeX 与 CSL 参考文献（GB/T 7714 / APA / IEEE 及自定义 `.csl`） | [REFERENCE_SPEC](../spec/REFERENCE_SPEC.md) |
| R06 | 表格默认三线表与普通表格双样式（前端全局配置 + 单表元数据覆写） | [CONFIG_SPEC](../spec/CONFIG_SPEC.md) · [LANGUAGE_SPEC](../spec/LANGUAGE_SPEC.md) |
| R07 | 单图、多图图组（子图引用、网格布局）与本地视频嵌入 | [LANGUAGE_SPEC](../spec/LANGUAGE_SPEC.md) |
| R08 | 对象级知识图谱数据（Rust 输出 `graph.json`）与前端交互式力导向视图、反链、悬停预览、模糊搜索 | [GRAPH_SPEC](../spec/GRAPH_SPEC.md) |
| R09 | 全前端样式配置（`texel.config.ts`）、明暗主题、字体切换、全前端 i18n（界面、排版标签与结构化诊断） | [CONFIG_SPEC](../spec/CONFIG_SPEC.md) · [IR_SPEC](../spec/IR_SPEC.md) |
| R10 | KaTeX / MathJax 双公式引擎（通过 `pnpm` 本地引入，浏览器动态排版并可复制 LaTeX，无强制 CDN 依赖） | [TECH_STACK](TECH_STACK.md) · [COMPILER_SPEC](../spec/COMPILER_SPEC.md) |
| R11 | Rust 纯数据引擎（零 HTML）+ React 19 SSG 构建、`texel dev` HMR、增量缓存、自动排版 `texel format` 与 npm 多平台分发 | [COMPILER_SPEC](../spec/COMPILER_SPEC.md) · [ARCHITECTURE](ARCHITECTURE.md) |

## 3. 核心作者工作流（全量 npm / pnpm 命令）

1. 初始化项目：`pnpm create texel my-site`（或 `npm create texel my-site`），生成自带 `package.json` 脚本与 `texel.config.ts` 的项目。
2. 创建与编写内容：通过 `pnpm texel new book <slug>`、`pnpm texel new part <book>/<part>`、`pnpm texel new chapter ...`、`pnpm texel new blog <slug>`（或手工）创建书籍与文章，在任意编辑器或 Jupyter 中写作（YAML Frontmatter 声明目录顺序与元信息，正文 `#` 为章、`##` 为节），并在 `texel.config.ts` 中调整主题、配色、表格样式与语言。
3. 实时预览：运行 `pnpm dev`（即 `texel dev`），修改 Markdown 或样式配置后增量重编并热更新浏览器；报错给出精确文件、行列与本地化修复建议。
4. 发布：运行 `pnpm build`（即 `texel build`）产出纯静态 SSG 站点（`dist/`），可直接部署至任意静态托管平台或本地离线打开。

## 4. 质量与安全要求

- **跨平台**：支持 Windows（x64）、macOS（arm64 / x64）、Linux（x64 / arm64）；UTF-8 中文/英文/日文完整支持。
- **零破坏与安全**：所有源文件只读（除显式 `texel format --write`）；拒绝路径越界与符号链接；Notebook 默认不执行且强制净化输出；构建失败保留旧产物。
- **确定性与无障碍**：同输入下 JSON IR 与静态构建输出字节级确定；完整键盘导航、无障碍对话框与图谱键盘列表。

## 5. 博客与个人资料（M44）

作者可以用分类组织主题、用系列指定阅读顺序，并在站点资料卡公开选择展示的社交方式。读者可以从文章进入分类或连续阅读系列。已有博客无需补填新字段。范围与验收见 [M44 计划](../milestones/m44/PLAN.md) 和 [ADR 0054](../adr/0054-blog-metadata-and-profile.md)。

## 6. 博客阅读与公开发布（M46）

读者可以查看作者资料与阅读用时，按日期或主题继续阅读，并复制公开地址或订阅更新。作者通过站点配置选择是否提供公开分享链接和许可声明。无发布日期的文章保留在站内，草稿不进入订阅。见 [ADR 0060](../adr/0060-blog-publication.md)。
