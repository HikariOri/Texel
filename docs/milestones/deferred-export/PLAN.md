# 后续增强方案：页面内文章与书籍选择导出（In-Page Export）

- **状态**：低优先级，按需排期，暂未指定里程碑。
- **关联 ADR**：[ADR 0050](../../adr/0050-v2-rust-engine-and-node-ssg.md)（实施时补充导出产物与安全边界 ADR）
- **关联规范**：[CONFIG_SPEC](../../spec/CONFIG_SPEC.md) · [IR_SPEC](../../spec/IR_SPEC.md) · [COMPILER_SPEC](../../spec/COMPILER_SPEC.md)

---

## 1. 目标与核心体验

在静态站点阅读页面上直接提供**交互式导出入口**，让读者无需接触命令行即可在浏览器中选择并导出**单篇博客文章、单章内容或整本书籍**：

1. **页面内导出选择器（Export Modal / Dropdown 交互岛）**
   - **博客文章页**：顶栏/文章头提供「导出 / Export / エクスポート」按钮，支持导出当前文章。
   - **书籍首页与章节阅读页**：提供「导出」入口，允许读者在弹窗中勾选：
     - **导出范围**：仅当前章 / 勾选指定 Part 与章节 / 整本书（含附录与参考文献）；
     - **导出格式**：
       1. **打印 / 导出 PDF**：生成干净的学术打印视图（自动隐藏顶栏、侧栏、搜索与交互控件，展开折叠的 Callout 与多 Tab，保留 KaTeX / MathJax 离线数学公式、Shiki 代码高亮与三线表样式），一键唤起浏览器原生打印/另存为 PDF；整书或多章导出通过预生成的汇总打印页（`books/<slug>/print.html`）或动态勾选过滤渲染完成。
       2. **导出单文件离线 HTML**：将所选文章或书籍章节打包为自包含静态 HTML 供本地离线存档阅读（仅使用当前站点已公开且经净化的内容）。
       3. **导出 Markdown（可选开关）**：在 `texel.config.ts` 显式开启 `export.markdown: true` 时，随站点输出干净的公开 Markdown 副本供读者一键下载（单章 `.md` 或多章合并 `.md`）。

2. **配置可控与安全边界**
   - 在 `texel.config.ts` 中提供统一前端导出配置（默认启用打印 PDF，Markdown 源导出默认关闭以免意外暴露作者原始手稿）：
     ```ts
     export: {
       enabled: true,         // 是否在页面显示导出入口（默认 true）
       pdf: true,             // 打印 / 导出 PDF（默认 true）
       html: true,            // 单文件 HTML 导出（默认 true）
       markdown: false,       // 公开 Markdown 下载（默认 false，需显式开启）
     }
     ```
   - **严格安全与离线约束**：
     - 100% 纯静态前端 + 构建期产物实现，不依赖任何后端服务器或外网 CDN；
     - 严格遵守 CSP（不引入 `eval` 或未授权外链脚本），导出下载使用浏览器 `Blob` + `URL.createObjectURL`；
     - 绝不泄露草稿（`draft: true`）或未发布文件，也不写入任何绝对宿主机路径；
     - 完整适配中 / 英 / 日三语（`zh-CN` / `en` / `ja`）界面文案，并遵循当前书籍或文章的作品级 `lang`。

---

## 2. 分层实施清单

1. **配置与类型扩展（`packages/texel/src/types.ts`、`config.ts`）**：
   - 在 `TexelUserConfig` 与 `ResolvedTexelConfig` 中新增 `export` 配置块（纯前端配置，不进入 Rust `EngineConfig`）。
2. **打印样式与书籍汇总打印页（`packages/texel/src/ssg/pages.tsx`、`client/src/styles/`）**：
   - 新增精细 `@media print` 学术排版样式（分页断行控制 `break-inside: avoid` 保护定理/公式/表格/图片、展开 `<details>` Callout 与全部 Tab、统一页边距与黑白友好对比度）。
   - 为每本书构建可选汇总打印页 `books/<slug>/print.html`（按目录顺序拼接封面、Part、全部章节、附录与参考文献，支持 URL 查询参数或页面勾选过滤指定章节后打印）。
3. **客户端 `<ExportDialog />` 交互岛（`packages/texel/client/src/components/ExportDialog.tsx`）**：
   - 在文章页与书籍页挂载导出触发按钮与 Radix Dialog 选择弹窗；
   - 支持勾选范围（当前章 / 自定义勾选多章 / 全书）与格式（PDF 打印 / 单文件 HTML / Markdown），带三语 i18n 与键盘无障碍操作。
4. **验证与浏览器验收**：
   - Node SSG 测试：验证 `export` 配置开关（关闭时不生成多余按钮与公开 Markdown 副本）、`print.html` 确定性字节输出。
   - Playwright 真实浏览器 E2E 测试：在文章页与书籍页打开导出弹窗、切换章节勾选、验证三语标签、校验单文件 HTML / Markdown 下载内容完整性与 `@media print` 布局（0 外部请求、0 控制台错误）。
