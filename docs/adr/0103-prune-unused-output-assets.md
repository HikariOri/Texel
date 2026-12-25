# ADR 0103: 构建产物死资产裁剪与静态资源压缩

- **状态**：已接受（2026-12-25）
- **关联 ADR**：[ADR 0050](0050-v2-rust-engine-and-node-ssg.md)、[ADR 0099](0099-config-v2-cleanup-and-theme-ownership.md)、[ADR 0101](0101-site-favicon.md)

## 背景与决策

为确保 `dist/` 仅包含站点实际需要的最小文件集、不夹带未使用的静态资源或无意义的格式化体积，在 SSG 构建管线中引入全链路无用文件丢弃与资源压缩：

1. **跳过永久隐藏的品牌 DOM**：
   - 在固定单主题 GitHub 布局（`!switcher`）下：当站点包含公开文章时首页不渲染被 GitHub 永久隐藏的 `.tx-lead`（及其 `site.banner`）；当站点存在 GitHub 个人链接使顶栏显示 Octocat 标志时，不渲染被永久隐藏的 `.tx-logo`（`site.logo`）。
2. **发布前死资产可达性裁剪（`pruneUnusedAssets`）**：
   - 在全部 HTML、XML、`search-data.js`、`graph-data.js` 与 `graph.json` 写入暂存目录后、原子发布前，以 `assets/` 外的全部输出文件为根扫描引用的 `assets/...` 路径，并沿可达 CSS 文件的 `url(...)`（如 KaTeX 字体与自定义主题图片）及 JS 文件传递追踪。
   - 删除 `assets/` 下一切不可达文件（如未使用的品牌图片、未引用的自定义主题 `assets`、未启用的运行时资产、孤立文件等）并清理空目录。
3. **压缩主题 CSS、图谱画布脚本与 `graph.json`**：
   - 客户端打包期（`build-client.mjs`）使用 PostCSS 压缩 `presets.css` 与全部内置 `themes/*.css`（保留 `/*! ... */` 许可头与 `/* @texel-presets */` 占位），并使用 Vite 压缩 `graph-canvas.js`。
   - 自定义 Theme API v2 样式表在 `theme-runtime.ts` 中同样经过 PostCSS 压缩。
   - `graph.json`（仅在 `graph.enabled: true` 时产出）采用紧凑 JSON 输出，去除缩进空白。
