<p align="center">
  <img src="docs/assets/texel-logo.svg" alt="Texel" height="72">
</p>

<p align="center">
  <b>将结构化数学笔记、书籍与博客（Markdown + YAML Frontmatter + Jupyter）编译为全离线静态站点——纯数据 Rust 引擎 + React 19 SSG。</b>
</p>

<p align="center">
  <a href="README.md">English</a> · <b>简体中文</b> · <a href="README.ja.md">日本語</a>
</p>

---

## 核心架构（Texel v2）

Texel v2 严格分离「文档编译」与「静态渲染」（[ADR 0050](docs/adr/0050-v2-rust-engine-and-node-ssg.md)）：

- **纯数据 Rust 编译引擎（`crates/engine` → `texel-engine`）**：发现 `blogs/<slug>/index.md`、有/无 Part 的 `books/<slug>/index.md`、单文件原子章（`*.md`/`*.ipynb`）与 `about/index.md`，校验标题一致性（`E0105`）与结构，完成编号、跨作品引用与反链、Hayagriva CSL 结构化文献、Notebook 安全净化与知识图谱构建，输出确定性 JSON IR v3。**Rust 侧零 HTML、CSS、前端 JS 与 UI i18n。**
- **Node.js + React 19 SSG 前端（`packages/texel` & `packages/create-texel`）**：加载强类型 `texel.config.ts`（彻底废除 `texel.toml` 与 `\include`），接入 Shiki 双主题代码高亮与 `pnpm` 本地 `katex` / `mathjax`（静/动态全组合 100% 离线零 CDN），统一承载全部样式配置（含三线表/普通表全局与单表覆写、配色 Token）与三语/自定义 i18n，并提供 `texel dev`（改样式跳过 Rust 秒级热更新）与 `texel preview`（支持视频 Range 分段）。

## 快速开始

运行 `pnpm texel tui --locale zh-CN` 打开[常驻终端菜单](docs/manual/06-cli.md)，可连续建书、添加章节、构建和预览。

```bash
# 一键创建 Texel v2 项目
pnpm create texel my-notes
cd my-notes
pnpm install
pnpm dev

# 创作新书、Part、单章或博客文章
pnpm texel new book analysis --parts
pnpm texel new chapter analysis/part-1/ch01-limits
pnpm texel new blog hello-math

# 校验、构建与本地预览
pnpm check
pnpm build
pnpm preview
```

## 示例与官网构建

打开[在线 Playground](https://hikariori.github.io/Texel/playground/) 切换主题，或直接查看[语法对照](https://hikariori.github.io/Texel/playground/books/syntax/)。

在已构建引擎的仓库根目录执行 `pnpm playground`，打开[阅读主题实验站](examples/playground/README.md)。用顶栏调色板在同一页切换 17 套版式。只生成静态文件可执行 `pnpm playground:build`。

所有站点默认使用 GitHub 版式。设置 `theme: { switcher: true }` 可开启选择器。参见[主题参考](docs/manual/10-theme-reference.md)、[自定义主题规范](docs/spec/THEME_SPEC.md)、[实现与打包](docs/design/THEME_IMPLEMENTATION.md)和[潮汐手记示例](examples/custom-theme/README.md)。

```bash
node packages/texel/dist/cli.js build --project examples/minimal-book
node packages/texel/dist/cli.js build --project examples/minimal-blog
node packages/texel/dist/cli.js build --project examples/site
node packages/texel/dist/cli.js build --project examples/textbook
node packages/texel/dist/cli.js build --project site
```

## 文档导航

| | |
|---|---|
| 📖 [用户手册](docs/manual/README.md) | 安装、`texel.config.ts`、Markdown/Frontmatter 结构、Notebook、图谱与 CLI 参考 |
| 🧪 [示例集合](examples/README.md) | 最小书籍、最小博客、完整教材与多作品个人站点 |
| 📐 [权威规范](docs/spec) | 语言 / 配置 / IR v3 / 编译器 / 图谱 / Notebook / 编号 / 引用 |
| 🏗 [设计文档](docs/design) | PRD、架构、技术栈、路线图与测试策略 |
| 🧾 [ADR](docs/adr) & [里程碑报告](docs/milestones) | 架构决策与验收记录 |

## 开发验证

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build --release -p texel-engine --locked
pnpm --filter texel build && pnpm --filter create-texel build
pnpm --filter texel test
python -m unittest discover -s tests/m39 -v
node node_modules/@playwright/test/cli.js test --reporter=list
```

## 许可

第一方代码与文档采用 [MIT License](LICENSE)。
