# Testing & Acceptance（Texel v2）

> 权威架构：[ADR 0050](../adr/0050-v2-rust-engine-and-node-ssg.md) · [实施路线图](ROADMAP.md)

## 1. 测试总原则

- **四层真实集成验证**（禁止用 mock 代替真实核心链路）：
  1. **Rust 引擎层（`cargo test --workspace --locked`）**：单元测试、解析/编号/引用/CSL/Frontmatter/结构校验集成测试、**JSON IR / Graph / Search / Diagnostics 黄金快照（golden）**、安全路径与符号链接测试。
  2. **Node.js CLI 与 SSG 层（`pnpm test:unit` / `vitest`）**：`texel.config.ts` 加载与错误提示、前端 i18n（界面文案 + 诊断翻译）、`shiki` 高亮与 `katex`/`mathjax` 静态预编译缓存、React SSG 路由映射与链接完整性检查。
  3. **Python Notebook 层（`pytest`）**：真实 `ipykernel` + `nbclient` 授权执行、未信任阻断、超时终止、MIME HTML/SVG 净化。
  4. **浏览器 E2E 层（Playwright，Windows Edge + Linux Chromium）**：全站 SSG 输出在离线/零外网拦截下验收布局统一、明暗主题、字体切换、公式渲染、三线表/普通表、灯箱、搜索命令面板、悬浮预览、反链、本地视频 Range 播放与千级节点知识图谱。
- **确定性与安全门禁**：
  - 固定随机种子与 locale；禁止依赖公网 CDN；
  - 每次修改先补 failing fixture；黄金快照更新须人工评审；
  - CI 全量执行：`cargo fmt --all --check`、`cargo clippy --workspace --all-targets --locked -- -D warnings`、`RUSTDOCFLAGS="-D warnings -D missing_docs" cargo doc --workspace --no-deps --locked`、`cargo test --workspace --locked`、`pnpm typecheck`、`pnpm build`、`pnpm test`、`pytest`。

---

## 2. 核心回归矩阵（v2 通用用例）

| Case | 输入与场景 | 预期结果 |
| --- | --- | --- |
| T01 | 普通 Markdown + code 内 `:::` / `@id` | 保持字面量，GFM 正常解析 |
| T02 | 4 冒号嵌套 3 冒号、中文、CRLF | 正确 AST/IR 树与精确 UTF-8 span |
| T03 | 未闭合块 / 重复属性 / 非法属性 | 报 `E0101`/`E0102`/`E0103`，阻断发布 |
| T04 | 博客 `blogs/<slug>/index.md` 标题与 `#` 一致/冲突 | 一致通过；冲突或缺失 `#` 报 `E0105` 并定位 Frontmatter 与正文两处行列 |
| T05 | 有 Part 书籍 / 无 Part 书籍 / 同时声明 `parts` 与 `chapters` | 两种合法形态产出正确结构 IR；互斥冲突或空列表报 `E0002` |
| T06 | 单文件原子章（可选 Frontmatter `title`、`#` 章、`##` 节） | 省略 `title` 取 `#`；冲突报 `E0105`；跨章前向引用、重排自动更新编号不改 ID |
| T07 | 重复 ID、缺失引用、`numbered=false` 配 `format="number"` | 分别报 `E0202`/`E0201`/`E0205`，保留上次成功输出 |
| T08 | 图组非法 `areas` / 缺图 / 本地视频非法头或越界路径 | 报 `E0701`/`E0702`，阻断发布 |
| T09 | 表格全局 `theme.table.style`（前端配置）+ 单表 `style="normal"` 覆写 | Rust 仅透传 `meta.attrs.style`；前端渲染对应三线表或普通边框表并适配明暗主题 |
| T10 | BibTeX 重复/缺失、locator、CSL（GB/T 7714 / APA / IEEE） | 报 `E0402`/`E0401`；IR 输出确定性结构化 `StyledSpan[]`（零 HTML） |
| T11 | `pnpm` 本地 KaTeX / MathJax（`static` 与 `dynamic`） | **零外部网络请求**完成渲染；同公式编号与锚点一致；`static` 禁用 JS 仍可读 |
| T12 | Notebook 授权执行、未信任阻断、超时、`echo`/`output` 开关、恶意 HTML/SVG | 未授权报 `E0501`；超时报 `E0502` 终止并保留旧产物；恶意脚本被净化 |
| T13 | `graph.json` 依赖环（`W0601`）、引用环、跨作品反链与前端 Canvas 交互 | Rust 仅输出排序稳定的 `graph.json`；前端支持默认连通焦点、拖动物理模拟与 1,000+ 节点缩放 |
| T14 | 全前端 i18n（UI 文案、数学标签、Rust 结构化诊断翻译） | 切换 `zh-CN` / `en` / `ja` 及自定义语言词条，页面标签与 CLI 诊断同步切换，不改动 Rust 代码 |
| T15 | 增量构建确定性（改样式配置 vs 改单章 Markdown） | 仅改样式配置复用 `.texel/ir/`；全量与增量产出文件哈希完全一致 |
| T16 | Windows Unicode 路径、大小写碰撞、符号链接/重解析点拒绝 | Unicode 路径正常；大小写冲突与 symlink 拒绝且不覆盖源/旧产物 |
| T17 | npm 多平台分发冒烟测试（M40） | 打包 `create-texel`、主包与平台子包 tarball，在无源码干净目录实测 `pnpm create texel`、`pnpm texel new book/blog` 与 `pnpm build` 通过 |

---

## 3. 性能基线目标（实测追踪，非硬承诺）

参考硬件：i5 / Ryzen 5 级 CPU、16 GB RAM、SSD（测试报告须附实际 CPU / OS / 版本）：
- 1,000 节规模（每节 ~2 KiB、10k 符号、不执行 Notebook）：Rust 引擎 release clean build 目标 ≤ 3 s，全链路含 React SSG 构建 ≤ 8 s，峰值 RAM ≤ 512 MiB；
- 仅修改 `texel.config.ts` 纯样式配置或单章 Markdown：`texel dev` 增量重编与浏览器刷新目标 ≤ 1 s；
- 局部图 300 节点 / 全局图 1,000+ 节点交互帧率流畅（≥ 30 fps）。

---

## 4. 历史 v1 验收记录索引

M0–M34 各阶段的详细测试方法与真实验收报告保留在 `docs/milestones/m0/` 至 `docs/milestones/m34/` 的 `REPORT.md` 中，在 M39 彻底移除 v1 代码前，现有 Rust / Python / Playwright 回归套件继续作为保护网运行。
