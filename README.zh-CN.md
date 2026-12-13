<p align="center">
  <img src="docs/assets/texel-logo.svg" alt="Texel" height="72">
</p>

<p align="center">
  <b>把结构化的数学笔记编译成静态 HTML —— 带编号、交叉引用、文献与可交互的知识图谱。</b>
</p>

<p align="center">
  <a href="README.md">English</a> · <b>简体中文</b> · <a href="README.ja.md">日本語</a>
</p>

---

## 特性

- **纯 CLI**：`texel create / add / init / check / build / graph / watch / serve / trust`
- **Markdown 与 `.ipynb`**：CommonMark + GFM，加上定理 / 定义 / 证明等 18 种环境（可声明式自定义）、公式、三线表、图片与图组。
- **自动编号与引用**：编号、`@thm-xxx` 交叉引用、BibTeX/CSL 文献都由编译器产生，支持前向与跨页引用。
- **交互式知识图谱**：像 Obsidian 一样的力导向图，拖拽 / 缩放 / 悬停高亮邻居 / 点击预览 / 双击跳转，另有反向链接、悬停预览与对象搜索。
- **light / dark 主题**：跟随系统，可手动切换并记住选择；公式、代码与图谱同步换色。
- 动态公式和静态 KaTeX 都需要 CDN。离线阅读公式时，先备好 Node.js 与锁定依赖，再运行 `texel build --renderer mathjax --math-mode static`。Cytoscape 随站点发布。详见[渲染依赖](docs/manual/07-output-themes.md#数学渲染)与[公式编号](docs/manual/02-project.md#公式编号实测)。
- **安全**：不改源文件，拒绝符号链接与越界路径，HTML/SVG 净化，Notebook 默认不执行（`--execute` 需显式信任）。

## 多作品出版

创建网站、独立书或博客。用 @ref(algebra::thm-spectral) 跨作品引用。未收录目标保留预览并禁用跳转。 [出版手册](docs/manual/09-publication.md)

```sh
texel create library --project
texel add book algebra --project library
texel add blog svd --project library
texel create textbook --book
texel create posts --blog --collection
texel build --project examples/site
texel build --project examples/site --blog svd
```

## 快速开始

[安装指南](docs/manual/01-quickstart.md) · 备齐依赖后，在完整源码仓库根目录运行 `cargo install --path crates/cli --locked --offline` 可只安装 CLI。

```bash
# 构建（或从 Releases 下载发行包）
cargo build --release --locked --bin texel

# 新建并构建一个项目
texel init my-notes
texel build --project my-notes          # 输出 my-notes/dist/html
texel serve --project my-notes --watch  # 本机预览

# 编译完整示例书（Markdown、Notebook、分层引入、图表）
texel build --project examples/textbook
```

## 文档

| | |
|---|---|
| 🌐 [在线文档与完整 Demo](https://hikariori.github.io/Texel/) | 由 Texel 自身编译并自动发布至 GitHub Pages 的项目介绍、使用说明与交互式 Demo（`site/`） |
| 📖 [使用手册](docs/manual/README.md) | 安装、配置、语法、Notebook、图谱、命令参考、诊断码 |
| 🧪 [示例](examples/README.md) | 最小书籍与博客、完整教材、多作品站点，附可复现的命令 |
| 📐 [规范](docs/spec) | 语言 / 配置 / IR / 图谱 / Notebook / 编号 / 引用 / 扩展 |
| 🏗 [设计](docs/design) | PRD、架构、技术栈、路线图、测试 |
| 🧾 [ADR](docs/adr) 与 [里程碑报告](docs/milestones) | 决策与验收证据 |
| 🎨 [Logo](docs/assets) | `texel-logo.svg`、`texel-mark.svg` |

## 仓库结构

```
crates/        Rust 工作区：core · parser · compiler · render-html · cli
workers/python Notebook 执行 worker（外部进程）
examples/      四个 v2 示例，目录见 examples/README.md
site/          在线文档与综合 Demo 站点（由 Texel 编译并发布到 GitHub Pages）
tests/         pytest、Playwright 与 fixtures
docs/          手册、规范、设计、ADR、里程碑报告
scripts/       package.py（打包发行）、audit.py（依赖审计）
vendor/        打补丁的第三方依赖
```

## 开发

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
cargo test --workspace --locked --offline
python -m pytest tests -q          # 需先 cargo build，并安装 workers/python/requirements.lock
pnpm install --frozen-lockfile && pnpm test          # 离线浏览器验收（Playwright）
python scripts/package.py          # 生成 dist/texel-<版本>-<平台> 发行包
```

依赖已锁定且默认离线（`.cargo/config.toml`），首次需 `cargo fetch --locked --config net.offline=false`。贡献前请阅读 [AGENTS.md](AGENTS.md) 与 [测试规范](docs/design/TESTING.md)。CI 见 [`.github/workflows`](.github/workflows)；推送 `v*` 标签会自动构建 Windows / Linux / macOS 发行包。

## 许可证

项目代码与文档采用 [MIT 许可证](LICENSE)。第三方依赖与 vendor 内容保留各自许可证，见 [依赖许可清单](docs/milestones/m0/LICENSES.md)。
