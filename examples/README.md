# 示例（Texel v2）

**简体中文** · [English](README.en.md) · [日本語](README.ja.md)

全部 6 个示例均采用 Texel v2 目录结构与 `texel.config.ts`（无 `texel.toml` 与 `\include`），内置本地 `katex` 动态排版。参见[媒体示例](site/blogs/rendering-pipeline/index.md)，外部模型、图表与视频在点击后联网加载。

| 示例 | 用途 | 适用场景 |
|---|---|---|
| [playground](playground/README.md) | 17 套主题与语法对照 | 对比排版与动效 |
| [custom-theme](custom-theme/README.md) | 潮汐手记，主题 API v1 完整书籍站 | 自定义插槽和块组件 |
| [`minimal-book`](minimal-book) | 最小扁平书籍（无 Part，单文件原子章） | 第一次试用 |
| [`minimal-blog`](minimal-blog) | 最小单篇博客（`blogs/<slug>/index.md`） | 只写一篇文章 |
| [`textbook`](textbook) | 完整多 Part 教材：含 Notebook、附录、BibTeX CSL 文献、图组、自定义环境与语法全览 | 写一本书 |
| [`site`](site) | 个人多作品站点：书籍 + 博客 + 关于页 + 品牌外观与跨作品引用 | 建个人网站 |

## 快速构建与预览

```bash
# 从仓库根目录构建全部示例
node packages/texel/dist/cli.js build --project examples/minimal-book
node packages/texel/dist/cli.js build --project examples/minimal-blog
node packages/texel/dist/cli.js build --project examples/site
node packages/texel/dist/cli.js build --project examples/textbook

# 本地实时开发预览（修改 texel.config.ts 样式配置跳过 Rust 秒级热更新）
node packages/texel/dist/cli.js dev --project examples/site

# 本地静态预览（支持视频 Byte Range）
node packages/texel/dist/cli.js preview --project examples/site
```

官网的《数学笔记》（`site/books/notes`）与 `examples/textbook/books/notes` 保持同步，修改后可运行 `python scripts/sync_site_demo.py` 校验或同步。

在 [个人站点](site/texel.config.ts) 中，点主页的项目二维码或分类计数，打开置顶文章[矩阵的几何意义](site/blogs/geometry/index.md)，右键公式选择 Copy to Clipboard → TeX Commands。页尾可进入同系列的下一篇文章。
