# M36 验收报告：Node.js CLI（`packages/texel`）、`texel.config.ts` 与全前端 i18n

- 完成日期：2026-12-16
- 关联 ADR：[ADR 0050](../../adr/0050-v2-rust-engine-and-node-ssg.md)
- 任务清单：[TASKS.md](TASKS.md)

## 交付内容

1. **pnpm Monorepo 与 `packages/texel` 主包**
   - 新增根 [pnpm-workspace.yaml](../../../pnpm-workspace.yaml) 与 [packages/texel/package.json](../../../packages/texel/package.json)（`pnpm-lock.yaml` 锁定 `commander@14`、`jiti@2.6`、`picocolors@1.1`、`typescript@7.0`、`@types/node@22`）。
2. **`texel.config.ts` 强类型加载与职责隔离（`packages/texel/src/config.ts`）**
   - 提供 `defineConfig()` 与 `loadConfig()`（通过 `jiti` 原生加载 `.ts`/`.mts`/`.js`/`.mjs`，支持无配置文件回退默认值）。
   - 严格校验未知顶级字段（附编辑距离近似键建议）、非法枚举值、不安全链接协议（拒绝 `javascript:`/`data:`）及路径越界。
   - `extractEngineConfig()` 彻底剥离纯前端字段（`site`、`theme`、`i18n`、`math.renderer`/`mode`/`font`），仅将编译器所需 JSON 传给 `texel-engine --config-stdin`。
3. **全前端 i18n 与彩色诊断渲染（`packages/texel/src/i18n.ts`）**
   - 内置 `zh-CN`、`en`、`ja` 三语完整字典并支持在 `texel.config.ts` 中覆盖或新增任意语言（如法语），统一覆盖 UI 界面、18 种数学环境、11 种 Callout、交叉引用标签与全部 Rust 结构化诊断 `key + params`。
   - `formatDiagnosticTerminal()` 结合 `file:line:col` 输出源码行片段、`^` 位置指示与关联位置注释。
4. **`texel-engine` 跨平台调用桥接（`packages/texel/src/engine.ts`）**
   - 按规范依次解析 `TEXEL_ENGINE_BIN` → 平台包 `@texel/engine-<os>-<arch>` → 仓库开发构建 `target/{release,debug}/texel-engine(.exe)`，通过子进程 stdin/stdout 完成结构化 JSON 通信。
5. **对外 npm/pnpm 创作与校验命令（`packages/texel/src/new.ts` & `src/cli.ts`）**
   - `texel new book <slug> [--parts]`、`texel new part <book>/<part>`、`texel new chapter <target> [--notebook]`、`texel new blog <slug>`（均支持 `--title`、`--dry-run`、安全 slug 校验与 Frontmatter 自动追加）。
   - `texel check [--json] [--locale <loc>]`、`texel graph [--focus <id>] [--depth <n>]`、`texel format <file> [--check | --write]`、`texel trust <notebook>`。

## 验收命令与真实结果

- `packages/texel/node_modules/.bin/tsc.cmd -p packages/texel/tsconfig.json --noEmit`：0 errors 通过
- `packages/texel/node_modules/.bin/tsc.cmd -p packages/texel/tsconfig.json` & `tsconfig.test.json`：编译通过
- `node --test packages/texel/dist-test/cli.test.js`：4 / 4 全部通过（1.38s，真实调用 `texel-engine.exe`，零 `texel.toml`，验证有/无 Part 书、Notebook 单章、博客、`graph.json` 零 `.html`、`format --check/--write` 与 `zh-CN`/`en`/`ja`/`fr` 前端诊断与标签 i18n）

## 限制与下一步

- 当前 M36 已完成配置、内容创作、校验、图谱与格式化 CLI；静态站点渲染（`texel build`）与开发热更新（`texel dev`）将在 **M37**（React 19 SSG + Shiki + `pnpm` 本地 KaTeX/MathJax）与 **M38**（Vite HMR + `create-texel`）落地。
