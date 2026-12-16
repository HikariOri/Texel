# Instructions for implementation agents
1. 先读 README、docs/design（PRD、ARCHITECTURE、ROADMAP、BACKLOG）与 docs/spec 中的权威规范，以及 [ADR 0050](docs/adr/0050-v2-rust-engine-and-node-ssg.md)；项目为纯 CLI 工具链（非桌面 GUI）。
2. Texel v2 架构边界：Rust 编译引擎（`texel-engine`）**不持有任何 HTML/CSS/前端 JS 或 UI i18n**，仅负责解析文档、编号、引用、CSL 文献、Notebook 安全净化与知识图谱，输出强类型确定性 JSON 数据；页面渲染（React 19 SSG + Vite 8 + Tailwind 4）、样式配置（`texel.config.ts`）、公式/高亮库（`pnpm` 引入 `katex`/`mathjax`/`shiki`）与全部 i18n 统一归 Node.js 前端层，最终以 npm 主包 + `optionalDependencies` 跨平台 Rust 二进制子包分发。
3. 内容组织与配置约束：v2 废除 `texel.toml`/`book.toml`/`blog.toml` 与 `\include`；使用 `texel.config.ts`；博客为 `blogs/<slug>/index.md`（Frontmatter `title` 须与 `#` 一致）；书籍为 `books/<slug>/index.md`（有 Part 声明 `parts`，无 Part 直接声明 `chapters`，互斥）；单章为最小单文件（`*.md`/`*.ipynb`，图片放 `assets/`，`#` 恒为章标题、`##` 恒为节标题，章 Frontmatter `title` 可选但写了须与 `#` 一致）。
4. 每次只实现当前 milestone（M35–M40）的垂直切片；在实际仓库创建 ADR、任务清单与验收测试；代码与文档同 PR。遇冲突，以 `docs/spec` 各权威规范与 ADR 0050 为准；不猜未规定行为，记录 ADR 后再修改规范和 fixture。
5. Rust 核心使用强类型、`Result`、原始 UTF-8 字节 span，不可 panic 于用户输入，不使用全局 regex 替换 Markdown。不修改用户源（除显式 `texel format --write`），不自动执行未信任 Notebook，不将 Python 权限称为沙箱；保护项目根、拒绝符号链接/越界、净化 HTML/SVG、遵守严格 CSP；禁止把 token 或绝对私有路径写入日志或产物。
6. 开发时可按需联网查阅资料、核实信息与通过 `pnpm` 获取锁定的现代依赖；版本与依赖须锁定并审查许可；只依据真实集成测试宣布验证通过，不创建空壳 crate/包，不用 mock 代替真实 Notebook 或浏览器验收。
7. 每次实现先加 failing fixture，再通过 unit/integration/golden 与 Windows/Linux CI；保留失败输出，稳定排序，字节级确定性；不盲改 golden。完成后列出变更、测试命令、真实结果、限制与下一 milestone。
8. 建议验证命令：`cargo fmt --all --check`；`cargo clippy --workspace --all-targets --locked -- -D warnings`；`cargo test --workspace --locked`；`pytest`；`pnpm typecheck`；`pnpm build`；`pnpm test`（仅对已存在模块运行，不伪造成功）。规范位于 `docs/spec`，手册位于 `docs/manual`；修改行为时同步更新规范、手册与 ADR。
