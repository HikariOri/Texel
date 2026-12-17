# M38 任务清单：`texel dev`（热更新）、`texel preview` 与 `create-texel` 脚手架

- 关联 ADR：[ADR 0050](../../adr/0050-v2-rust-engine-and-node-ssg.md)
- 关联规范：[COMPILER_SPEC](../../spec/COMPILER_SPEC.md) · [CONFIG_SPEC](../../spec/CONFIG_SPEC.md)
- 对应待办：`V2-05`

## 任务项
- [x] 重构 `packages/texel/src/ssg/build.ts` 拆分两阶段渲染（`renderSiteFromIr`），并确保 `loadConfig` 禁用 `jiti` 模块缓存以支持热重载 `texel.config.ts`。
- [x] 实现本地静态预览服务器 `texel preview`（`packages/texel/src/server/preview.ts`）：默认回环 `127.0.0.1`、严格路径安全校验与完整 HTTP Byte Range（`Accept-Ranges: bytes` / `206 Partial Content` / `416`）视频分段支持。
- [x] 实现开发服务器 `texel dev`（`packages/texel/src/server/dev.ts`）：防抖监听 `texel.config.ts` 与 Markdown/资产变更；仅改前端样式配置（如 `theme.table.style`、`theme.tokens`、`i18n`）直接跳过 Rust 引擎秒级重渲染；改内容或引擎配置触发增量全量构建；SSE 实时刷新与编译报错浮层（失败保留上次 `dist/`）。
- [x] 实现 `texel init [dir]` 与独立脚手架包 `packages/create-texel`（支持 `pnpm create texel` / `npm create texel`），生成标准 `package.json` 脚本、`texel.config.ts`、示例书/博客与 `about/index.md`（零 `texel.toml`）。
- [x] 新增 Node 集成测试（`preview` Range 请求、`dev` 样式热更新跳过引擎 vs 内容改动触发引擎、错误恢复与 `create-texel` → `texel check` → `texel build` 端到端）与 Playwright 实时热更新浏览器 E2E 测试（`tests/m38/browser.spec.js`）。
- [x] 全量验收并更新 `REPORT.md`、`ROADMAP.md`、`CHANGELOG.md`。
