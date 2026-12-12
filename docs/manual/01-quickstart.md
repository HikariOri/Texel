# 01 快速开始

## 安装

**发行包**：从 Releases 下载 `texel-<版本>-<平台>.zip|tar.gz`，解压后把 `bin/` 加入 `PATH`。包内含：

```
bin/texel            可执行文件（HTML 模板、KaTeX、MathJax、Cytoscape 已内置）
workers/python/      Notebook 执行 worker（仅 --execute 时需要）
examples/demo/       完整示例项目
docs/manual/         本手册
```

**源码构建**（需要 `rust-toolchain.toml` 指定的 Rust）：

```
cargo build --release --locked --bin texel
python scripts/package.py          # 生成 dist/texel-<版本>-<平台>.(zip|tar.gz)
```

Texel 不会联网，也不会自动下载依赖。

## 创建项目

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

## 试试 demo

```
texel build --project examples/demo
```

`examples/demo` 展示了全部功能，对照表见其 [README](../../examples/demo/README.md)。

**v2**　[项目、书籍与博客的创建、选择性发布、跨作品引用与迁移](09-publication.md)
