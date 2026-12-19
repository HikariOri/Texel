# 09 书籍、博客与多作品出版

**简体中文** · [English](en/09-publication.md) · [日本語](ja/09-publication.md)

Texel v2 用统一的项目根目录即可自由组合任意数量的**书籍**、**博客文章**与**关于页**，无需切换项目模式，也无需任何 TOML 清单文件。

## 推荐目录组织

```text
my-site/
  texel.config.ts                # 站点、主题、表格、公式、文献与 i18n 全局配置
  books/
    analysis/                    # 有 Part 的书籍
      index.md                   # Frontmatter 声明 parts: [foundations, ...]
      foundations/
        index.md                 # Frontmatter 声明 chapters: [ch01-limits.md, ...]
        ch01-limits.md           # 单文件原子章（# 章标题，## 节标题）
        assets/                  # 本 Part 图表资源
    linear-algebra/              # 无 Part 的扁平书籍
      index.md                   # Frontmatter 直接声明 chapters: [ch01.md, ...]
      ch01.md
      appendix-glossary.md       # 可选附录（在 appendices 列出）
  blogs/
    hello-texel/
      index.md                   # 博客文章（Frontmatter title 须与 # 一致）
  about/index.md                 # 或项目根 about.md（二选一）
```

## 快速创建命令

```bash
pnpm create texel my-site                         # 初始化完整项目
pnpm texel new book analysis --parts              # 创建带 Part 的书籍
pnpm texel new part analysis/calculus             # 追加新 Part
pnpm texel new chapter analysis/calculus/ch01     # 创建单文件 Markdown 章
pnpm texel new chapter analysis/calculus/lab --notebook  # 创建 Notebook 章
pnpm texel new blog hello-texel                   # 创建博客文章
```

## 跨作品引用与反链

- 同一作品内直接用 `@id` 或 `@ref(id)` 引用。
- 跨作品使用 `@ref(<work-id>::<id>)`，例如 `@ref(geometry::def-rotation)`。作品 ID 默认取目录名，显式声明时使用 Frontmatter 中的 id。
- 所有跨作品引用均自动生成双向反链、悬停富文本预览卡片与全站知识图谱连边。

## 完整示例参考

仓库内自带 4 套纯 v2 示例与官网项目，可直接参考或构建验证：
- [examples/minimal-book](../../examples/minimal-book)（最小扁平书籍）
- [examples/minimal-blog](../../examples/minimal-blog)（最小单篇博客）
- [examples/textbook](../../examples/textbook)（多 Part 完整教材 + Notebook + BibTeX CSL）
- [examples/site](../../examples/site)（个人多作品站点：书籍 + 博客 + 关于页 + 跨作品引用）
- [site/](../../site)（Texel 三语官方文档与示例站）

## 分类、系列与个人主页

从 Hexo 迁移时，把日期转成 YYYY-MM-DD，删除空占位项，并为正文补上与 title 一致的 H1。categories 是从父级到子级的单条路径，tags 用于交叉归类。系列按 seriesOrder 升序阅读，未编号文章排在后面。pinned 只改变博客列表顺序。description 是 summary 的别名。toc 只影响目录显示，comments 仅保存偏好，不会启用评论服务。

在 texel.config.ts 中使用 site.profile。原有 links 可以继续使用，social 中的每项选择 url 或本地二维码 qrcode。仅填写希望公开的信息。stats 开启后展示文章、书籍、分类与标签计数。

~~~markdown
---
title: Rotation
date: 2026-04-10
categories: [Math, Geometry]
tags: [Matrices]
series: Linear Algebra
seriesOrder: 1
description: Rotating a unit vector
cover: assets/orbit.svg
pinned: true
toc: false
comments: false
---
# Rotation
~~~

~~~ts
export default {
  site: {
    url: 'https://example.org',
    description: 'Notes on geometry',
    profile: {
      name: 'Lin',
      location: 'Shanghai',
      avatar: 'assets/avatar.svg',
      avatarShape: 'rounded',
      stats: true,
      social: [
        { name: 'Email', icon: 'mail', url: 'mailto:lin@example.org' },
        { name: 'QR', icon: 'qrcode', qrcode: 'assets/project.png' },
      ],
    },
  },
};
~~~

## 发布订阅与分享链接

在 `texel.config.ts` 的 `site` 中设置 `url: 'https://example.org'` 和 `base: '/notes/'`。公开博客的复制链接、canonical 和 Open Graph 会使用该地址。复制失败时可手动复制选中的网址。若希望为所有公开博文声明许可，可显式设置 `license: 'CC-BY-4.0'`。

至少一篇非草稿文章填写 `date` 后，读者可从博客侧栏订阅 `/notes/rss.xml` 和 `/notes/atom.xml`。无日期文章仍可阅读。侧栏汇总博客字数和阅读时间，首页开启 `profile.stats` 可查看全站合计。文末的前后篇按日期排列，相关文章依据共同标签和分类推荐。
