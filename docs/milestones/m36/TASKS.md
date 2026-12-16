# M36 任务清单：Node.js CLI（`packages/texel`）、`texel.config.ts` 与全前端 i18n

- 关联 ADR：[ADR 0050](../../adr/0050-v2-rust-engine-and-node-ssg.md)
- 关联规范：[CONFIG_SPEC](../../spec/CONFIG_SPEC.md) · [COMPILER_SPEC](../../spec/COMPILER_SPEC.md) · [IR_SPEC](../../spec/IR_SPEC.md)
- 对应待办：`V2-03`

## 任务项
- [x] 建立根 `pnpm-workspace.yaml` 与 `packages/texel/` TypeScript 包，锁定依赖（`commander`、`jiti`、`picocolors`、`typescript`、`@types/node`）。
- [x] 实现强类型 `texel.config.ts` / `.js` 加载器与 `defineConfig()`（`src/config.ts`），严格校验未知键（含近似键建议）、非法枚举、不安全链接与路径越界，并实现前端配置与引擎配置（`extractEngineConfig`）分离。
- [x] 实现全前端 i18n 模块（`src/i18n.ts`）：内置 `zh-CN` / `en` / `ja` 及自定义扩展词条，覆盖界面文案、数学/结构标签与 Rust 结构化诊断（`key + params`）终端彩色渲染（含源码行片段与关联位置）。
- [x] 实现 `texel-engine` 跨平台解析与子进程调用桥接（`src/engine.ts`）。
- [x] 实现对外 npm/pnpm 内容创作命令（`src/new.ts`）：`texel new book`（有/无 `--parts`）、`texel new part`、`texel new chapter`（`.md` / `--notebook` `.ipynb`）、`texel new blog`（支持 `--dry-run`、自动写入 Frontmatter 与一致 `#` 标题）。
- [x] 实现 `texel` CLI（`src/cli.ts`）：`new`、`check`、`graph`、`format`、`trust` 及 `--locale` / `--json`。
- [x] 编写端到端真实集成测试（调用真实编译出的 `texel-engine.exe`，覆盖无 `texel.toml` 建书/建博/校验/三语诊断翻译/图谱导出/排版格式化与错误阻断）。
- [x] 运行 `tsc --noEmit`、`tsc`、`node --test` 全部通过并产出 `REPORT.md`。
