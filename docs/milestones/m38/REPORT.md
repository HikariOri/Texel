# M38 验收报告：`texel dev`（热更新）、`texel preview` 与 `create-texel` 脚手架

- **日期**：2026-12-17
- **关联 ADR**：[ADR 0050](../../adr/0050-v2-rust-engine-and-node-ssg.md)
- **关联任务清单**：[TASKS.md](TASKS.md)
- **退出门禁**：修改前端样式配置跳过 Rust 秒级热更新、修改正文触发增量重编、编译失败保留上次 `dist/` 并弹出实时错误浮层；`create-texel` 生成的项目零错误通过 `texel check` 与 `texel build`。

---

## 1. 核心变更摘要

1. **两阶段解耦与配置热加载（`packages/texel/src/ssg/build.ts`、`config.ts`）**
   - 从 `buildSite()` 拆出 `renderSiteFromIr()`，支持直接消费已有 `.texel/ir/` 重渲染静态页面，并增加 Windows `EBUSY`/`EPERM` 瞬态锁重试以保障高频热更新时原子目录替换稳定。
   - `loadConfig()` 关闭 `jiti` 的 `moduleCache` 与 `fsCache`，并注册 `texel` 模块别名至当前包入口，确保外部项目在 `texel.config.ts` 中使用 `import { defineConfig } from 'texel'` 时无论全局还是未安装依赖目录均能即时热加载。

2. **回环静态预览服务器 `texel preview`（`packages/texel/src/server/preview.ts`）**
   - 默认监听 `127.0.0.1:4173`（支持 `--host`、`--port`、`--dir`），严格限制文件解析在发布根内，拒绝 `..` 路径穿越与越界符号链接，附 `X-Content-Type-Options: nosniff`。
   - 实现完整 RFC 9110 单段 HTTP Byte Range（`Accept-Ranges: bytes`、`206 Partial Content`、`Content-Range`、后缀范围 `bytes=-N` 与 `416 Range Not Satisfiable`），支持本地视频拖动跳转。

3. **双轨增量开发服务器 `texel dev`（`packages/texel/src/server/dev.ts`）**
   - 跨平台递归目录监听（自动纳管新建子目录、忽略 `dist/` / `.texel/` / `node_modules/` / `.git/`）与防抖串行构建队列。
   - **样式快路径**：仅修改 `texel.config.ts` 且 `extractEngineConfig()` 序列值未变时（如修改 `theme.table.style`、`theme.tokens`、`i18n`、`site.*`、`math.renderer/mode/font`），直接跳过 `texel-engine` 调用 `renderSiteFromIr()` 毫秒级重渲染。
   - **内容/引擎全路径**：修改 Markdown、Frontmatter、资源或引擎配置时执行完整增量构建；任意构建失败保留上次可用 `dist/`，通过 `/__texel_hmr` SSE 推送错误浮层，修复后自动清除浮层并刷新页面。
   - 磁盘上的 `dist/*.html` 保持生产级严格 `connect-src 'none'` CSP，仅在 `texel dev` 内存响应中放宽为 `connect-src 'self'` 并注入 `/__texel_hmr_client.js`。

4. **脚手架 `packages/create-texel` 与 `texel init`（`packages/texel/src/init.ts`、`packages/create-texel/`）**
   - 新增零运行时依赖工作区包 `create-texel`（支持 `pnpm create texel [dir]` / `npm create texel [dir]`）并在主 CLI 接入 `texel init [dir]`、`texel dev`、`texel preview`。
   - 生成标准 `package.json` 脚本（`dev` / `build` / `preview` / `check` / `new:book` / `new:blog`）、`.gitignore`、`texel.config.ts`、示例书（默认扁平，支持 `--parts`）、跨作品引用示例博客与 `about/index.md`（支持 `--locale zh-CN|en|ja`、`--title`、`--dry-run`、`--force`）。

---

## 2. 验收测试命令与真实结果

| 验收项 | 执行命令 | 真实结果 |
| --- | --- | --- |
| Workspace 离线锁定 | `pnpm install --offline --no-frozen-lockfile` | **PASS**（3 个 workspace 项目已链接，耗时 383ms） |
| `packages/texel` & `packages/create-texel` 类型检查与编译 | `tsc -p packages\texel\tsconfig.json --noEmit`、`tsc -p packages\create-texel\tsconfig.json --noEmit` | **PASS**（0 错误） |
| 全量 Node 集成测试（M36 + M37 + M38） | `node --test packages\texel\dist-test\*.test.js` | **PASS**（10/10 通过，耗时 3.71s：含 `create-texel` / `texel init` 端到端 `check` + `build`、`preview` `206`/`416`/路径穿越防护、`dev` 样式改动跳过引擎 `engineRuns=1, styleOnlyRuns=1` vs 内容改动触发引擎 `engineRuns=2` 与 `E0105` 失败保留旧 `dist/`） |
| Playwright 浏览器 E2E（M37 + M38） | `node node_modules\@playwright\test\cli.js test tests/m37/browser.spec.js tests/m38/browser.spec.js --reporter=list` | **PASS**（4/4 通过，耗时 7.4s：零外部请求、零页面报错；实测 `create-texel` 新建项目启动真实 `texel dev`，修改 `texel.config.ts` 表格样式后浏览器自动刷新生效、触发 `E0105` 实时弹出 `#tx-dev-error-overlay` 并在修复后自动恢复） |

---

## 3. 已知限制与后续里程碑

- **当前限制**：
  - `texel dev` 当前采用整页 SSE 自动刷新（配合样式快路径跳过 Rust 引擎），未做 React 组件级 DOM Diff 局部替换；对于静态文档站已足够快速稳定。
  - v1 的 `crates/render-html`、`texel.toml` 解析路径以及 `examples/` / `site/` 仍保留未删，将在下一个里程碑 **M39** 统一退场并完成全仓迁移。
- **下一里程碑（M39）**：彻底退场 v1（删除 `crates/render-html`、`texel.toml` 与 `\include`），全量迁移 `examples/`（4 套示例）、`site/` 官网、三语用户手册与全量测试至 Texel v2。
