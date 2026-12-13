# 01 快速开始

**简体中文** · [English](en/01-quickstart.md) · [日本語](ja/01-quickstart.md)

## 安装

**发行包**：从 Releases 下载 `texel-<版本>-<平台>.zip|tar.gz`，解压后把 `bin/` 加入 `PATH`。包内含：

```
bin/texel            可执行文件（内置模板、主题和 Cytoscape）
workers/math/        静态公式脚本，需另备 Node.js 和数学依赖
workers/python/      Notebook 执行 worker（仅 --execute 时需要）
examples/            四个示例项目
docs/manual/         本手册
```

**源码构建**（需要 `rust-toolchain.toml` 指定的 Rust）：

```
# 初次缺少依赖时，手动联网填充 Cargo 缓存
cargo fetch --locked --config net.offline=false
cargo build --release --locked --offline --bin texel
python scripts/package.py          # 生成 dist/texel-<版本>-<平台>.(zip|tar.gz)
```

**只安装 CLI**。在完整源码仓库根目录备齐上述依赖后，可运行 `cargo install --path crates/cli --locked --offline`。将 Cargo 安装目录下的 `bin/` 加入 `PATH`。本项目暂不提供 crates.io 安装。源码安装只复制可执行文件，示例和 worker 仍在源码目录。

- 编译 Markdown 或读取 Notebook 已保存的输出只需 CLI。默认公式在阅读时从 CDN 加载。
- 静态公式需要 Node.js 和数学包。发行包根目录附有 `package.json` 和 `pnpm-lock.yaml`。见[数学渲染依赖](07-output-themes.md#数学渲染)。
- 执行 Notebook 需要 Python、`workers/python/requirements.lock` 中的依赖和 Jupyter 内核。独立安装时可将 `TEXEL_WORKER_DIR` 指向可信的 `workers/python` 目录。先[审阅代码并授权](04-notebooks.md)，再用 `--execute`。

Texel 不自动下载依赖。发行包中的 `THIRD-PARTY-LICENSES.md` 和 `licenses/` 列出第三方声明与随附许可。

## 创建 v1 笔记

创建 v2 独立书、博客或站点，请从[出版手册](09-publication.md)开始。

```
texel init my-notes
```

`init` 只接受新目录或空目录，不会覆盖已有内容，生成：

```
my-notes/
  texel.toml     项目配置
  book.toml      目录结构（Part / Chapter / Section）
  notes/intro.md
```

## 检查与构建

```
texel check --project my-notes     # 只校验，不写输出
texel build --project my-notes     # 输出到 my-notes/dist/html
```

打开 `my-notes/dist/html/index.html` 即可阅读。导航栏提供图谱、搜索、主题切换。

## 预览与监听

```
texel watch --project my-notes            # 文件变化时增量重新构建
texel serve --project my-notes --watch    # 本机预览服务器（仅回环地址）
```

## 试试示例

```
texel build --project examples/minimal-book
texel build --project examples/textbook
```

`examples/minimal-book` 只有三个文件。`examples/textbook` 演示 v2 书籍的章节编排、Notebook、图谱和语法全览。各示例的用途和命令见[示例目录](../../examples/README.md)。

**v2**　[项目、书籍与博客的创建、选择性发布、跨作品引用与迁移](09-publication.md)
