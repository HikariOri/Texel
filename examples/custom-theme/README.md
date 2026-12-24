# 潮汐手记 · Soundings

这个完整的书籍站演示 [Theme API v2](../../docs/spec/THEME_API_V2.md) 自定义布局主题（`kind: 'layout'`）。在已配置好 Rust 引擎的仓库根目录运行下面的命令。

```sh
pnpm --filter texel build
node packages/texel/dist/cli.js build --project examples/custom-theme
node packages/texel/dist/cli.js preview --project examples/custom-theme --port 4174
```

- [配置](texel.config.ts) 导入独立的 [theme.ts](theme.ts) 与 [theme.css](theme.css)，通过 `texel/theme` 的 `defineTheme` 定义 `soundings` 布局，配置浅色/深色变量与本地样式表。
- 首页插槽用静态 SVG 画出潮线和落日，保留书架。章节插槽调整标题。第一章的提示与表格由类型化块组件包裹，数学公式沿用本地 KaTeX。
- 书籍清单见 [books/tides/index.md](books/tides/index.md)。首页按钮指向 `ch-shore`，改章 ID 时一并更新链接。
- 观测数据为示例。示例本身固定主题，比较不同布局请打开 [Playground](../playground/README.md)。

[参考手册](../../docs/manual/10-theme-reference.md) · [Theme API v2](../../docs/spec/THEME_API_V2.md) · [实现文档](../../docs/design/THEME_IMPLEMENTATION.md)
