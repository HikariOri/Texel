# 产品待办（Texel v2）

> 权威架构：[ADR 0050](../adr/0050-v2-rust-engine-and-node-ssg.md) · [实施路线图](ROADMAP.md)  
> 凡与 v2 架构冲突的旧 v1 待办（如基于 Rust `render-html` 与 `texel.toml` 的主题/CLI/mdBook 规划）已清理，统一收敛至下方 v2 待办池。

---

## 当前主线待办（M35–M46）

| 编号 | 事项 | 目标阶段 | 重要性 | 验收目标 |
| --- | --- | --- | --- | --- |
| V2-01 | 纯数据 Rust 引擎（`texel-engine`）与 IR v3 契约 | M35 | 高 | Rust 零 HTML 输出；产出确定性 `site-ir.json`、`graph.json`、`search.json`、`diagnostics.json` 与净化媒体资产；CSL 文献输出结构化 `StyledSpan[]`；表格 `style` 等作为 `meta.attrs` 透传 |
| V2-02 | Markdown + YAML Frontmatter 书博组织与标题校验 | M35 | 高 | 支持 `blogs/<slug>/index.md`、有/无 Part 的 `books/<slug>/index.md`、单文件原子章（`*.md`/`*.ipynb`）与 `about/index.md`；统一 `#` 章、`##` 节；强制校验博客及显式 `title` 与 `#` 一致（`E0105`） |
| V2-03 | `texel.config.ts`、对外 npm/pnpm CLI（含 `new book/blog`）与全前端 i18n | M36 | 高 | 取消 `texel.toml`/`texel.json`；对外暴露标准 npm/pnpm 命令（`texel new book/part/chapter/blog`、`check`、`graph`、`format`、`trust`）；前端统一管理 UI 文案、数学标签与 Rust 结构化诊断翻译 |
| V2-04 | React 19 SSG 静态渲染与 `pnpm` 本地公式/高亮管线 | M37 | 高 | 消费 IR v3 预渲染全部静态页面；集成 `shiki` 双主题高亮与 `pnpm` 本地 `katex`/`mathjax`（支持 `static` 预编译与 `dynamic` 本地打包，无强制 CDN） |
| V2-05 | `texel dev`（Vite HMR）、`create-texel` 与增量重编 | M38 | 高 | 改样式配置跳过 Rust 秒级热更新；改 Markdown 触发 Rust 增量编译与局部刷新；提供 `pnpm create texel` / `npm create texel` 生成 `package.json` 脚本与 v2 模板 |
| V2-06 | 移除 `crates/render-html`、TOML 与 `\include`，全量迁移示例与官网 | M39 | 高 | 删除全部 Rust HTML 代码与旧清单路径；迁移 4 个示例与 `site/` 官网、三语手册及全量测试 |
| V2-07 | npm 包（`create-texel` + `texel`）与 5 平台 Rust 二进制 `optionalDependencies` 发布 | M40 ✓ | 高 | GitHub Actions 自动编译 Win/macOS/Linux 二进制并打包发布；干净环境验证 `pnpm create texel`、`pnpm texel new book/blog` 与 `pnpm build` |
| V2-08 | 全前端三语适配（中/英/日）与作品级语言配置 | M41 ✓ | 高 | 前端完整适配中/英/日三语结构化标签（第一部分/第一章/附录/环境/图谱/交互岛）；支持全局配置与单本书/单篇博客单独配置 `lang`，但禁止一本书内配置多种语言（见 [ADR 0051](../adr/0051-v2-trilingual-i18n-and-work-locale.md) 与 [M41 报告](../milestones/m41/REPORT.md)） |
| V2-09 | Markdown 与 Notebook 并行编译管线（`--jobs` 确定性并发） | M42 ✓ | 中 | Rust 引擎并行解析/净化 `.md` 与 `.ipynb`，多份 `--execute` Notebook 受限并发执行（单本内 cells 仍严格串行），`--jobs 1` 与 `--jobs N` 产物 100% 字节级一致（见 [ADR 0052](../adr/0052-v2-parallel-deterministic-compilation.md) 与 [M42 报告](../milestones/m42/REPORT.md)） |
| V2-10 | 多标签页内容块（`tabs` / `tab` 容器与 `sync` 联动） | M43 ✓ | 高 | 支持 `:::: tabs` + `::: tab {title="..."}` 嵌套公式/代码/表格/引用；Rust 仅输出纯数据 `BlockIrV3::Tabs`，前端支持 WAI-ARIA 键盘切换、同组 `sync` 同步、跨 Tab 锚点自动切换与打印全展开（见 [ADR 0053](../adr/0053-v2-multi-tab-blocks.md) 与 [M43 报告](../milestones/m43/REPORT.md)） |
| V2-12 | [博客元数据、个人资料与内容导航](../milestones/m44/PLAN.md) | M44 ✓ | 高 | 分类、系列、摘要别名、封面与展示开关通过解析及页面验收，社交链接与二维码可用，旧站兼容 |
| V2-13 | [交互媒体嵌入](../adr/0055-provider-embeds.md) | M44-F | 高 | Sketchfab、Desmos 二维与三维、YouTube 按需加载，验证真实交互、CSP 和离线回退 |
| V2-14 | [Ink 终端浏览与反馈](../milestones/m45/REPORT.md) | M45 | 高 | Windows 和 Linux 真实终端验证清单、筛选、构建、退出与服务清理 |
| V2-15 | [阅读体验与公开发布](../milestones/m46/REPORT.md) | M46 | 中 | E08、E09 的阅读统计、导航、分享及订阅 |

---

## v2 完成后按需排期的增强项（M41+）

| 编号 | 事项 | 重要性 | 前置 | 验收目标 |
| --- | --- | --- | --- | --- |
| E01 | 主题扩展与自定义 React 组件覆盖规范 | 中 | M39 | 已实现[主题 API v1](../spec/THEME_SPEC.md) 与[可构建示例](../../examples/custom-theme/README.md) |
| E02 | 多套官方预设主题包（`@texel/theme-*`） | 中 | E01 | 已实现[17 个布局包、固定与切换模式](THEME_IMPLEMENTATION.md)，已接入[发布流程](../manual/11-release.md)，实际发布待执行 |
| E03 | 丰富知识图谱节点与交互（含 Juggl 特性评估） | 中 | M39 | 评估前端图谱的节点富预览（公式/缩略图）、多布局切换、嵌入局部图与上下文菜单 |
| E04 | 引擎常驻进程 / `napi-rs` 加速评估 | 中 | M40 | 在万级符号大规模站点基准上评估子进程与常驻 JSON-RPC / `napi-rs` 的热更新延迟收益 |
| E05 | 编辑器 LSP 与大纲/引用补全 | 低 | M35 | 复用 `texel-engine` 的解析与符号表提供 `@ref` 跳转、悬停与实时诊断 |
| E06 | PDF 导出（Chromium Print / Typst 后端评估） | 低 | M39 | 基于静态 HTML 打印或独立 IR → Typst 映射评估学术排版导出 |
| E07 | 确定项目最终 Logo 与视觉品牌统一 | 低 | — | 评审 `docs/assets/` 素材并在 README、官网与 npm 页面统一应用 |
| V2-11 | 页面内文章与书籍选择导出（PDF 打印 / 单文件 HTML / 可选 Markdown） | 低 | M43 | 阅读器页面直接提供「导出」弹窗，支持按文章、单章、勾选多章或整书导出学术打印 PDF（含 `print.html`）、自包含离线 HTML 或显式开启的公开 Markdown，全程纯静态且适配三语（见 [导出方案](../milestones/deferred-export/PLAN.md)） |
| E08 ✓ M46 | NexT 阅读体验与资料侧栏 | 中 | M44 | 验证跨语言阅读统计、全博客前后篇与相关文章 |
| E09 ✓ M46 | 许可、分享与订阅 | 中 | M44 | 校验 CC、Open Graph 及 RSS / Atom 的公开链接和草稿过滤 |
| E10 | 可选评论、打赏与访问统计 | 低 | M44 | 显式启用，逐项验证隐私与 CSP |
| E11 | 逐套审查与打磨主题（[计划](../milestones/theme-review/PLAN.md) · [清单](../milestones/theme-review/TODO.md)） | 待定 | E02 | 维护者逐套决定去留，可独立重做布局与交互，记录破坏性变更并验证迁移 |
| E12 | 清理旧文档与代码，审查全部 Markdown 扩展（[计划](../milestones/cleanup-syntax/PLAN.md) · [清单](../milestones/cleanup-syntax/TODO.md)） | 待定 | — | 清理冗余实现与文档，逐项评估扩展，可对接口和语法做破坏性变更并提供迁移示例 |
| E13 | 第三方主题包注册到切换器 | 暂缓 | E01 | [注册方案](../milestones/deferred-features/PLAN.md)覆盖第三方主题的加载、选择与回退 |
| E14 | 主题视觉回归测试 | 暂缓 | E02 | [截图矩阵](../milestones/deferred-features/PLAN.md)覆盖每套主题的明暗模式、桌面及移动端 |

E13、E14、V2-11（导出）与 E03（知识图谱）均[暂缓实施](../milestones/deferred-features/TODO.md)。

## TUI 后续工作

参见[执行计划](../milestones/tui/PLAN.md)与[任务清单](../milestones/tui/TODO.md)。M45 已覆盖项目文件树、诊断面板和构建仪表盘。配置向导留在 P2，需先明确配置写回边界。
