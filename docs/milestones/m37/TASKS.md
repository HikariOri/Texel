# M37 任务清单：React 19 SSG 静态站点渲染与本地公式/高亮管线

- 关联 ADR：[ADR 0050](../../adr/0050-v2-rust-engine-and-node-ssg.md)
- 关联规范：[CONFIG_SPEC](../../spec/CONFIG_SPEC.md) · [IR_SPEC](../../spec/IR_SPEC.md) · [COMPILER_SPEC](../../spec/COMPILER_SPEC.md) · [GRAPH_SPEC](../../spec/GRAPH_SPEC.md)
- 对应待办：`V2-04`

## 任务项
- [x] 在 `packages/texel` 引入 `react@19.3.1`、`react-dom@19.3.1`、`shiki`、`katex`、`mathjax`、`@mathjax/mathjax-tex-font` 与 JSX 编译支持，并将前端静态样式/交互岛资产内聚至 `packages/texel/assets/`。
- [x] 实现构建期本地数学渲染管线（`src/ssg/math.ts`）：支持 `mathjax` / `katex` × `static`（带 `.texel/cache/math-v2/` 内容哈希缓存）与 `dynamic`（直接复制本地 `katex` / `mathjax/tex-svg.js` 资产，**全组合零外部 CDN**）。
- [x] 实现 Shiki 双主题代码高亮管线（`src/ssg/highlight.ts`），输出 CSS 变量自适应浅/深色主题且零客户端高亮脚本。
- [x] 实现 React 19 SSG 路由映射、IR v3 块/行内组件与全部 12 类页面模板（首页、书架、书页、Part、单章含侧栏与右侧目录、参考文献、博客列表、纯单栏博客文章、归档、标签、关于、知识图谱），全部样式（含 `theme.table.style` 全局 + 单表 `meta.attrs.style` 覆写与 `theme.tokens`）与全部 i18n 标签完全由前端渲染。
- [x] 接入 `texel build` 命令与原子 staging 发布（含站内资产完整性校验与失败保留旧产物）。
- [x] 新增端到端 Node 集成测试与 **Playwright 离线零外网浏览器 E2E 测试**（拦截一切外部网络请求，实测三线表/普通表、静态与本地动态 MathJax/KaTeX、Shiki 双主题高亮、跨作品反链、Radix 搜索、悬停预览、灯箱、知识图谱与极简单栏布局）。
- [x] 全量验收并产出 `REPORT.md`。
