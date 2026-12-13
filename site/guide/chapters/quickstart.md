# 安装与快速上手

简体中文 · @ref(guide-en::ch-quickstart, text="English") · @ref(guide-ja::ch-quickstart, text="日本語")

本章介绍如何获取 `texel` 可执行文件、在 3 分钟内创建并构建第一本数学笔记，以及如何接入 GitHub Pages 实现推送即自动发布。

## 安装 Texel {#sec-install}

### 方式一：下载预编译发行包 {#sec-install-release}

从仓库的 GitHub Releases 页面下载对应平台的压缩包 `texel-<版本>-<平台>.zip`（Windows）或 `.tar.gz`（Linux / macOS），解压后将 `bin/` 目录加入系统 `PATH`。发行包包含：

```
bin/texel            主可执行文件（已内置模板、语法高亮器、内置主题与 Cytoscape）
workers/math/        静态数学脚本（另需 Node.js 与数学依赖）
workers/python/      Notebook 执行 worker（仅在启用 --execute 时需要）
examples/            四个独立示例项目
docs/manual/         离线 Markdown 使用手册
```

### 方式二：从源码编译 {#sec-install-source}

若本机已安装与仓库 `rust-toolchain.toml` 一致的 Rust 工具链，可直接从源码编译：

```bash
git clone https://github.com/HikariOri/Texel.git
cd Texel

# 仓库默认开启 Cargo 离线模式，首次拉取锁定依赖需显式允许联网
cargo fetch --locked --config net.offline=false

# 编译发布版二进制文件（产物位于 target/release/texel）
cargo build --release --locked --offline --bin texel
```

编译完成后，可将 `target/release/` 加入 `PATH`，或运行 `python scripts/package.py` 生成完整发行包。从完整源码仓库根目录运行 `cargo install --path crates/cli --locked --offline` 也可只安装 CLI。本项目暂不提供 crates.io 安装。

编译 Markdown 和读取 Notebook 已保存的输出只需 CLI。默认公式在阅读时使用 CDN。Texel 不自动安装外部依赖。

- 静态公式需要 Node.js 和数学包。发行包根目录附有 `package.json` 和 `pnpm-lock.yaml`。备齐缓存后可运行 `pnpm install --offline --frozen-lockfile --ignore-scripts`。单独安装 CLI 时可将 `TEXEL_MATH_WORKER` 指向可信的 `workers/math/render_math.mjs`。
- 执行 Notebook 需要 Python、`workers/python/requirements.lock` 中的依赖和 Jupyter 内核。可将 `TEXEL_WORKER_DIR` 指向可信的 `workers/python` 目录。请先审阅代码并授权，再使用 `--execute`。

## 创建并构建第一个项目 {#sec-first-project}

使用 `texel create` 创建一本 v2 书（目标目录必须不存在或为空，绝不覆盖已有内容），再用 `texel add` 添加第一章和第一节：

```bash
texel create my-notes --book --title "数学笔记"
texel add chapter limits --project my-notes --title "极限"
texel add section sequence --project my-notes --chapter limits --title "数列极限"
```

生成的项目结构如下：

```
my-notes/
├── texel.toml       # 项目配置：kind = "book"、标题、语言、数学渲染器与主题
├── book.toml        # 书籍结构：章、节与源文件映射
└── chapters/
    └── sequence.md  # 节文件，以 H2“## 数列极限”开头
```

接着执行静态检查与站点构建：

```bash
# 仅执行解析、编号、引用与安全校验，不写入输出目录
texel check --project my-notes

# 构建多页静态 HTML 站点到 my-notes/dist/html
texel build --project my-notes
```

构建完成后，直接用浏览器打开 `my-notes/dist/html/index.html`，从目录进入 `chapters/limits.html`。默认动态模式通过 CDN 加载公式资源。要把多本书和博客合成一个站点，改用 `texel create library --project`，详见 @ch-config。

## 本地监听与实时预览 {#sec-local-preview}

写作期间可以使用内置的监听重建或本机回环预览服务器：

```bash
# 监听源文件变更并自动增量重建
texel watch --project my-notes

# 启动仅绑定回环地址（127.0.0.1）的本机预览服务器，并在保存时自动重建
texel serve --project my-notes --watch
```

出于安全考虑，`texel serve` 只允许绑定回环地址（`127.0.0.1`、`localhost`、`::1`），不会将本地工作区暴露到公网。

## 编译仓库内置示例与本站文档 {#sec-build-examples}

仓库中同时提供了独立示例项目 `examples/textbook` 与当前在线文档项目 `site`。`site` 是 `kind = "project"` 站点，登记了三语指南 `guide`、`guide-en`、`guide-ja` 和教材 `notes`。其他示例见仓库的 `examples/README.md`：

```bash
# 编译独立示例项目
texel build --project examples/textbook

# 编译本站文档与示例书（切换不同主题或数学渲染模式）
texel build --project site
texel build --project site --theme github
texel build --project site --renderer mathjax --math-mode static

# 只导出使用说明，输出到 site/dist/books/guide
texel build --project site --book guide
```

## 自动部署到 GitHub Pages {#sec-deploy-pages}

Texel 生成的全部站内链接与资源路径均使用相对路径（无根路径硬编码），天然兼容 GitHub Pages 的子路径部署（例如 `https://<user>.github.io/<repo>/`）。在仓库中添加 `.github/workflows/pages.yml` 后，每次推送到 `main` 分支即可自动编译并发布：

```yaml
name: Deploy Docs to GitHub Pages
on:
  push:
    branches: [main]
  workflow_dispatch:

permissions:
  contents: read
  pages: write
  id-token: write

jobs:
  build:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@v4
      - run: rustup toolchain install 1.100.1 --profile minimal
      - run: cargo fetch --locked --config net.offline=false
      - run: cargo build --release --bin texel --locked --offline
      - run: ./target/release/texel check --project site
      - run: ./target/release/texel build --project site
      - run: touch site/dist/html/.nojekyll
      - uses: actions/configure-pages@v5
      - uses: actions/upload-pages-artifact@v3
        with:
          path: site/dist/html

  deploy:
    needs: build
    runs-on: ubuntu-24.04
    environment:
      name: github-pages
      url: ${{ steps.deployment.outputs.page_url }}
    steps:
      - id: deployment
        uses: actions/deploy-pages@v4
```

::: remark
首次启用 GitHub Pages 自动发布时，需要在 GitHub 仓库的 **Settings → Pages → Build and deployment → Source** 中将部署来源设置为 **GitHub Actions**，之后推送代码即会自动触发更新。
:::
