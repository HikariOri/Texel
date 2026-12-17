# 01 快速开始

**简体中文** · [English](en/01-quickstart.md) · [日本語](ja/01-quickstart.md)

## 创建项目

使用 `pnpm` 或 `npm` 官方脚手架一键初始化 Texel v2 项目：

```bash
pnpm create texel my-notes
cd my-notes
pnpm install
pnpm dev
```

或在已有空目录中运行 `texel init`。初始化后生成如下纯 v2 目录结构（无 `texel.toml`）：

```text
my-notes/
  package.json              # 内置 dev / build / preview / check / new:book / new:blog 脚本
  texel.config.ts           # 强类型站点、主题、表格、公式与 i18n 配置
  books/notes/
    index.md                # 书入口（YAML Frontmatter 声明 chapters 或 parts）
    ch01-intro.md           # 单文件原子章（# 章标题，## 节标题）
  blogs/hello-texel/
    index.md                # 博客文章（Frontmatter title 与 # 一级标题一致）
  about/index.md            # 关于页
```

## 创作、构建与预览

```bash
pnpm texel new book analysis --parts
pnpm texel new chapter analysis/part-1/ch01-limits
pnpm texel new blog hello-math

pnpm check                  # 仅校验配置、Frontmatter、引用与文献
pnpm build                  # 编译 IR v3 + React 19 SSG，输出全离线静态站点到 dist/
pnpm preview                # 回环静态预览（支持视频 Byte Range 分段）
```

> 全部公式（`katex` / `mathjax` 静态预编译与本地动态模式）与 Shiki 双主题高亮均由 `pnpm` 本地依赖提供，**100% 离线零外部 CDN**。
