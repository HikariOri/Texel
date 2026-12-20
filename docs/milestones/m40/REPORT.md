# M40 验收报告：npm 多平台二进制打包与发布流水线（Texel v2 收官）

- **日期**：2026-12-17
- **关联 ADR**：[ADR 0050](../../adr/0050-v2-rust-engine-and-node-ssg.md)
- **关联任务清单**：[TASKS.md](TASKS.md)
- **退出门禁**：5 平台 `@texel/engine-*` 子包 + `texel` + `create-texel` 打包、跨平台二进制自动解析、Notebook Worker 随包定位、退出码、许可证声明与干净环境本地 tarball E2E 全部通过。

---

## 1. 核心变更摘要

1. **5 平台原生二进制 npm 子包与 `optionalDependencies`（`packages/engine-*`、`packages/texel`）**
   - 新建 5 个平台子包，精确声明 `os`、`cpu`（及 Linux `libc: ["glibc"]`）与 `files` 白名单：
     - `@texel/engine-win32-x64`（`packages/engine-win32-x64`）
     - `@texel/engine-darwin-arm64`（`packages/engine-darwin-arm64`）
     - `@texel/engine-darwin-x64`（`packages/engine-darwin-x64`）
     - `@texel/engine-linux-x64-gnu`（`packages/engine-linux-x64-gnu`）
     - `@texel/engine-linux-arm64-gnu`（`packages/engine-linux-arm64-gnu`）
   - 在 `packages/texel/package.json` 的 `optionalDependencies` 中以 `workspace:0.2.0-alpha.0` 引用全部 5 个子包（`pnpm pack` / `pnpm publish` 时自动重写为精确版本 `0.2.0-alpha.0`，避免任何 `workspace:` 协议泄漏）；同时将 `workers/python` 与 `LICENSE` 纳入打包清单。
   - 在 `packages/texel/src/engine.ts` 新增 `resolveWorkerDir()`，自动解析随 `texel` 安装的 `workers/python` 目录为默认 `TEXEL_WORKER_DIR`。

2. **多平台打包与第三方许可生成脚本（`scripts/package-npm.mjs`）**
   - 替代旧 v1 `scripts/package.py`，支持 `--target`、`--binary`、`--out-dir`、`--engine-only`、`--js-only`。
   - 从锁定 `Cargo.lock` 自动生成 `THIRD-PARTY-LICENSES.md`，连同 MIT `LICENSE` 与编译好的 `texel-engine(.exe)` 装入平台子包，通过 `pnpm pack` 生成 `.tgz` 与 `.sha256` 校验文件。

3. **GitHub Actions CI、Pages 与 5 平台 npm 发布流水线（`.github/workflows/`）**
   - `ci.yml`：Windows + Ubuntu 双平台全量执行 Rust（`fmt` / `clippy` / `doc` / `test` / `release`）、`web/` 交互岛构建、`packages/texel` & `create-texel` 类型检查与单测、Python v2 迁移校验、`sync_site_demo.py --check`、本地 tarball 干净环境 E2E 与 Playwright 离线浏览器 E2E。
   - `pages.yml`：切换至 Texel v2 构建 `site/` 官方文档站点并部署至 GitHub Pages。
   - `release.yml`：`v*` Tag 触发 5 平台矩阵编译 `texel-engine`、打包并校验全部 7 个 `.tgz` 与 `.sha256` 上传 GitHub Releases，并按顺序（先 5 个 `@texel/engine-*`，再 `texel` 与 `create-texel`）支持 `--provenance` 自动发布至 npm。

4. **干净环境本地 Tarball E2E 验收（`tests/m40/test_npm_tarball_e2e.mjs`）**
   - 真实打包 `@texel/engine-win32-x64`（3,390 KiB）、`texel`（318 KiB）、`create-texel`（5 KiB）与 `.sha256` 校验文件；在完全脱离仓库目录的临时目录中解包安装，**清空 `TEXEL_ENGINE_BIN` 与 `TEXEL_WORKER_DIR`**，验证：
     - `optionalDependencies` 中零 `workspace:` 泄漏、`LICENSE` / `THIRD-PARTY-LICENSES.md` / `workers/python` 完整随包；
     - `resolveEngineBinary()` 命中 `@texel/engine-win32-x64/bin/texel-engine.exe`，`resolveWorkerDir()` 命中 `texel/workers/python`；
     - 完整执行 `create-texel` → `texel new book algebra --parts` → `texel new blog ship-v2` → `texel check --json` → `texel build --json`（产出 14 页零 CDN 静态站点），并验证 `E0105` 内容错误退出码为 `1`。

---

## 2. 验收测试命令与真实结果

| 验收项 | 执行命令 | 真实结果 |
| --- | --- | --- |
| Workspace 链接（8 个包） | `pnpm install --offline --no-frozen-lockfile` | **PASS**（472ms，8 个 workspace 项目全部锁定） |
| 干净环境本地 Tarball E2E | `node tests\m40\test_npm_tarball_e2e.mjs` | **PASS**（3 个 `.tgz` + `.sha256` 打包校验通过，零 `TEXEL_ENGINE_BIN` 覆盖，产出 14 页静态站点，退出码验证通过） |
| Rust 全量检查与测试 | `cargo fmt --all --check`、`cargo clippy --workspace --all-targets --locked -- -D warnings`、`cargo test --workspace --locked` | **PASS**（0 差异，0 警告，46/46 通过） |
| Node 全量集成测试（M36–M38） | `node --test packages\texel\dist-test\*.test.js` | **PASS**（10/10 通过） |
| Python v2 验收套件（M39） | `python -m unittest discover -s tests/m39 -v`、`python scripts\sync_site_demo.py --check` | **PASS**（5/5 通过 + 同步检查通过） |
| Playwright 离线浏览器 E2E（M37–M39） | `node node_modules\@playwright\test\cli.js test --reporter=list` | **PASS**（6/6 通过，0 外部请求、0 报错） |

---

## 3. 主题包与发布流程补充

见 [ADR 0066](../../adr/0066-npm-theme-release.md) 与[发布手册](../../manual/11-release.md)。最初四项发布测试均失败，CLI 与主题包缺少仓库元数据，旧工作流只会发布平台包和两个 CLI。补全后 `node --test tests/m40/release.test.mjs` 通过四项，发布计划包含 24 包。手动演练不上传至注册表，版本标签使用显式发布渠道。

本地 Windows x64 使用 `cargo build --release -p texel-engine --locked` 的真实引擎、CLI 和全部 17 个布局打包。`node tests/m40/test_npm_tarball_e2e.mjs target/npm-ci-host` 通过，验证 20 个包、14 页脚手架站点、默认 GitHub 与独立 Gazette 布局。测试确认缺包、损坏归档与不完整平台集合会被拒绝。

提交 `fe70491` 的 [Windows 与 Linux CI](https://github.com/HikariOri/Texel/actions/runs/50590075952) 四项通过。[Release 手动演练](https://github.com/HikariOri/Texel/actions/runs/50591117988) 的 11 项任务全部通过。Windows x64、macOS arm64 和 x64、Linux glibc arm64 和 x64 分别构建引擎。合并后[验证任务](https://github.com/HikariOri/Texel/actions/runs/50591117988/job/156106838668)确认 24 个包的清单、版本与摘要一致，含 5 个引擎、2 个 CLI 和 17 个主题，版本 `0.2.0-alpha.0`，渠道 `next`。npm 和 GitHub Release 发布步骤均已跳过。

## 4. 限制与后续规划

- **验收边界**　五平台已完成构建和打包。主机归档安装与浏览器测试覆盖 Windows 和 Linux。手动演练未验证 npm 写入权限或实际发布。
- **Texel v2 主线收官**：M35–M40 全部 6 个里程碑均已交付验收；后续可按 [BACKLOG.md](../../design/BACKLOG.md) 的 `E01–E07` 按需开展主题插件扩展、LSP 或 PDF 导出等增强特性。
