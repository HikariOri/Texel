# M37 验收报告：React 19 SSG 静态站点渲染与本地公式/高亮管线

- **日期**：2026-12-16
- **关联 ADR**：[ADR 0050](../../adr/0050-v2-rust-engine-and-node-ssg.md)
- **关联任务清单**：[TASKS.md](TASKS.md)
- **退出门禁**：`texel build` 产出完整静态站点；全量 Node 集成测试与 Playwright 离线零外网浏览器 E2E 测试通过。

---

## 1. 核心变更摘要

1. **pnpm 现代化依赖引入与内聚资产**
   - `packages/texel/package.json` 锁定引入 `react@19.3.1`、`react-dom@19.3.1`、`shiki@3.23.0`、`katex@0.19.1`、`mathjax@4.1.3`、`@mathjax/mathjax-tex-font@4.1.3`（零外网 CDN 强制依赖），`tsconfig.json` 启用 `react-jsx`。
   - 更新 `web/src/lib/math.ts`（支持 `data-mathjax-src` 本地动态加载 MathJax，完全免除 jsDelivr 请求）与 `web/src/styles/content.css`（新增 Shiki 双主题 CSS 变量规则与 `.tx-small-caps`），重新编译 `web/` 并将前端静态资产同步至 `packages/texel/assets/`。

2. **构建期本地数学渲染与零 CDN 资产分发（`packages/texel/src/ssg/math.ts`）**
   - **`static` 模式**：进程内直接调用 `mathjax@4.1.3`（输出内联 SVG）或 `katex@0.19.1`（输出预渲染 HTML + 本地 `katex.min.css` & `.woff2` 字体），按 `(renderer, font, strict, macros, tex, display)` 内容哈希缓存至 `.texel/cache/math-v2/`。
   - **`dynamic` 模式**：KaTeX 复制本地 `katex.min.js`、`katex.min.css`、`copy-tex.min.js` 及 `.woff2` 字体；MathJax 优先复制内置全部 TeX SVG 字形的自包含单包 `@mathjax/mathjax-tex-font/tex-mml-svg-mathjax-tex.js` 至 `dist/assets/mathjax/tex-svg.js`，**全部 4 种 `(mathjax|katex) × (static|dynamic)` 组合均 100% 离线、零外部 CDN 请求**。
   - 在 `packages/texel/src/config.ts` 中统一规范化 `math.macros` 键名（兼容 `'RR'` 与 `'\\RR'` 两种写法）。

3. **Shiki 双主题代码高亮（`packages/texel/src/ssg/highlight.ts`）**
   - 构建期调用 `shiki@3.23.0`（支持 `theme.code.theme.{light,dark}`），输出内联 `--shiki-light` / `--shiki-dark` CSS 变量，零客户端语法高亮脚本；配合 `web/src/lib/dom.ts` 的 `initCodeCopy()` 自动挂载剪贴板复制按钮。

4. **React 19 SSG 路由、块组件与全部 12 类页面（`packages/texel/src/ssg/{router,blocks,pages,build}.ts(x)`）**
   - `SiteRouter` 独占全部逻辑 ID → 相对 `.html` 路由映射（Rust IR v3 保持零 `.html` 路径）。
   - `blocks.tsx` 将 IR v3 的全部块/行内节点、`StyledSpanV3[]` CSL 文献及反链渲染为语义 React 组件；全量表格样式由前端 `theme.table.style` 全局配置 + 单表 `meta.attrs.style` 覆写解析；全量数学环境/图/表/引文/导航标签由前端 i18n 驱动。
   - `pages.tsx` 输出严格 `'self'` CSP 的 12 类静态页面（首页、书架、书页、Part、单章含可折叠左侧树与宽屏右侧目录、参考文献、博客列表、纯单栏博客文章+内置可折叠目录、归档、标签、关于、知识图谱），并注入 `theme.tokens` 自定义 CSS 变量。
   - `build.ts` 实现两阶段编排（Stage 1 `texel-engine compile` → Stage 2 并行预编译数学与高亮 → React `renderToStaticMarkup` → 生成 `search-data.js` 含 `bib:` 预览与 `graph-data.js` → 原子 staging 目录替换），并在 `packages/texel/src/cli.ts` 接入 `texel build`。

5. **Windows 调试构建稳定性修复（`crates/engine/src/main.rs`）**
   - 将 `texel-engine` 主逻辑放入 16 MiB 栈大小的工作线程运行，彻底消除 Windows 1 MiB 默认主线程栈下 debug 构建解析大型 CSL 样式表时的栈溢出风险。

---

## 2. 验收测试命令与真实结果

| 验收项 | 执行命令 | 真实结果 |
| --- | --- | --- |
| `web/` 前端构建 | `node web\scripts\build.mjs` | **PASS**（`theme.css` / `theme.js` / `texel.js` / `graph.js` 全部生成，耗时 < 600ms） |
| `packages/texel` 类型检查与编译 | `packages\texel\node_modules\.bin\tsc.cmd -p packages\texel\tsconfig.json --noEmit` | **PASS**（0 错误） |
| `packages/texel` 集成测试（M36 + M37） | `node --test packages\texel\dist-test\*.test.js` | **PASS**（7/7 通过，含 static MathJax、static KaTeX、dynamic 本地 KaTeX/MathJax、零 CDN、严格 CSP、三线表/普通表覆写、Shiki 双主题、三语 i18n 与失败保留旧产物） |
| Playwright 离线零外网浏览器 E2E | `node node_modules\@playwright\test\cli.js test tests/m37/browser.spec.js --reporter=list` | **PASS**（3/3 通过，耗时 11.6s：拦截全部非 `127.0.0.1` 请求，0 外部请求、0 控制台/页面报错、0 数学报错；实测统一顶栏、纯单栏博客、静态与本地动态 MathJax/KaTeX、Shiki 与自动复制按钮、三线表 vs 普通表真实边框、HoverPreview、Radix SearchPalette、Lightbox、明暗主题切换与 Shiki 变色、书籍侧栏折叠与知识图谱交互） |
| Rust 格式 / Clippy / 回归测试 | `cargo fmt --all --check`、`cargo clippy -p texel-engine -p texel-render-html --all-targets --locked -- -D warnings`、`cargo test -p texel-engine -p texel-render-html --locked` | **PASS**（fmt 0 差异、clippy 0 警告、`texel-engine` 3/3 通过、`texel-render-html` 5/5 + 1 doctest 通过） |

---

## 3. 已知限制与后续里程碑

- **当前限制**：
  - 尚未接入热更新开发服务器（`texel dev`）、支持视频 Range 分段的本地预览服务器（`texel preview`）与脚手架包 `packages/create-texel`（`pnpm create texel`）。
  - 在 Windows AppContainer 受限沙箱内，debug 版 `texel-engine.exe` 解压内置 CSL 语言归档时仍偶现 M29 已知沙箱缺陷；在真实 Windows 主机或 Linux 环境运行完全稳定。
  - `crates/render-html`、`examples/` 与 `site/` 官网保留 v1 基线未动，待 M39 统一退场并迁移。
- **下一里程碑（M38）**：`texel dev`（监听 Markdown / Frontmatter / `texel.config.ts` 变更；仅修改前端样式配置跳过 Rust 秒级重渲染）、`texel preview`（支持本地视频 Range 请求）与 `packages/create-texel`（`pnpm create texel`）。
