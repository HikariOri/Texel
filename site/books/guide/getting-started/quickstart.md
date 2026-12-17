---
id: ch-quickstart
---

# 安装与快速上手

简体中文 · @ref(guide-en::ch-quickstart, text="English") · @ref(guide-ja::ch-quickstart, text="日本語")

本章介绍如何通过 npm / pnpm 安装 Texel、在 3 分钟内创建并构建第一本数学笔记，以及如何接入 GitHub Pages 实现推送即自动发布。

## 安装 Texel {#sec-install}

### 方式一：通过 pnpm / npm 安装（推荐） {#sec-install-npm}

Texel v2 通过 npm 分发（需要 Node.js 22+ 与 pnpm 10+），跨平台 Rust 编译引擎（`texel-engine`）通过 `optionalDependencies` 自动按操作系统与架构安装：

```bash
# 直接创建新项目
pnpm create texel my-notes

# 或在已有项目中安装
pnpm add -D texel
```

### 方式二：从源码编译 {#sec-install-source}

若需要本地开发或从源码构建，准备与 `rust-toolchain.toml` 一致的 Rust 工具链以及 Node.js 22+ / pnpm 10+：

```bash
git clone https://github.com/HikariOri/Texel.git
cd Texel

# 1. 编译 Rust 编译引擎（纯数据编译器，无 HTML/CSS）
cargo build --release --locked -p texel-engine

# 2. 安装前端依赖并构建 CLI 与客户端资源
pnpm install --frozen-lockfile
pnpm build
```

- **Markdown、公式、高亮与 Notebook 已保存输出**：只需 `pnpm install` 即可开箱使用——KaTeX、MathJax 4 与 Shiki 均已通过 pnpm 锁定并内置于构建管线，公式在浏览器动态排版，零运行时 CDN 依赖。
- **执行 Notebook（`--execute`）**：另需本机 Python、`workers/python/requirements.lock` 中的依赖与 Jupyter 内核（Texel 不自动安装 Python 依赖）；可将 `TEXEL_WORKER_DIR` 指向可信的 `workers/python` 目录。

## 创建并构建第一个项目 {#sec-first-project}

使用 `pnpm create texel` 创建新项目（目标目录必须为空或不存在，绝不覆盖已有内容），再用 `texel new` 添加新书、章节或博客文章：

```bash
pnpm create texel my-notes
cd my-notes
pnpm install

# 新增一本书、一章与一篇博客
pnpm exec texel new book analysis --title "数学分析"
pnpm exec texel new chapter limits --book analysis --title "极限"
pnpm exec texel new blog welcome --title "第一篇笔记"
```

生成的项目结构如下：

```
my-notes/
├── package.json
├── texel.config.ts           # 全站统一配置（站点信息、主题、表格样式、数学与 i18n）
├── books/
│   └── analysis/
│       ├── index.md          # 书籍元数据与章节目录（YAML Frontmatter）
│       └── limits.md         # 单章文件（# 为章标题，## 为节标题）
└── blogs/
    └── welcome/
        └── index.md          # 博客文章（Frontmatter title 须与 # 一致）
```

接着执行静态检查与站点构建：

```bash
# 仅执行解析、编号、引用与安全校验，不写入输出目录
pnpm exec texel check

# 编译多页静态 HTML 站点到 dist/
pnpm exec texel build
```

构建完成后，直接用浏览器打开 `dist/index.html`，或启动本地开发服务器预览。更多目录与配置选项详见 @ch-config。

## 本地开发与实时预览 {#sec-local-preview}

写作期间可以使用内置的本地开发服务器（默认仅绑定回环地址 `127.0.0.1`），支持保存自动重建与浏览器热刷新：

```bash
pnpm exec texel dev
```

出于安全考虑，`texel dev` 仅允许绑定回环地址（`127.0.0.1`、`localhost`、`::1`），不会将本地工作区暴露到公网。

## 编译仓库内置示例与本站文档 {#sec-build-examples}

仓库中同时提供了独立示例项目（`examples/minimal-book`、`examples/minimal-blog`、`examples/site`、`examples/textbook`）与当前在线文档项目 `site`：

```bash
# 编译独立教材示例项目
pnpm exec texel build --project examples/textbook

# 编译本站文档与示例书（可按需切换数学渲染器）
pnpm exec texel build --project site
pnpm exec texel build --project site --renderer mathjax

# 只导出其中一本书
pnpm exec texel build --project site --book guide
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
      - uses: pnpm/action-setup@v4
      - uses: actions/setup-node@v4
        with:
          node-version: 22
          cache: pnpm
      - run: pnpm install --frozen-lockfile
      - run: pnpm exec texel check --project site
      - run: pnpm exec texel build --project site
      - run: touch site/dist/.nojekyll
      - uses: actions/configure-pages@v5
      - uses: actions/upload-pages-artifact@v3
        with:
          path: site/dist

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
