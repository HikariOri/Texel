# M40 任务清单：npm 多平台二进制打包与发布流水线

- 关联 ADR：[ADR 0050](../../adr/0050-v2-rust-engine-and-node-ssg.md)
- 关联规范：[COMPILER_SPEC](../../spec/COMPILER_SPEC.md)
- 对应待办：`V2-07`

## 任务项

### 主题分发补充 · [ADR 0066](../../adr/0066-npm-theme-release.md)

- [x] 覆盖所有包清单、标签、预发布渠道及失败重试的校验。
- [x] 在隔离环境验证真实主题包、主包内置样式和按包名导入构建。
- [x] 复用 CI，区分手动演练和标签发布，记录验证结果。
- [x] 在远端完成[五平台演练](https://github.com/HikariOri/Texel/actions/runs/50591117988)，校验 24 个包并确认外部发布步骤跳过。
- [ ] 正式发行前核实 npm 权限，按发布计划推送版本标签。

### 原始交付
- [x] 创建 5 个平台原生引擎 npm 子包（`packages/engine-{win32-x64,darwin-arm64,darwin-x64,linux-x64-gnu,linux-arm64-gnu}`），严格声明 `os`、`cpu`、`libc`（Linux `glibc`）、`files` 与 MIT 许可，并在 `packages/texel/package.json` 的 `optionalDependencies` 中锁定版本引用；同步配置 `workers/python` 随 `texel` 主包打包并自动解析默认 `TEXEL_WORKER_DIR`。
- [x] 升级打包脚本 `scripts/package-npm.mjs`：按目标平台将编译好的 `texel-engine(.exe)`、MIT `LICENSE` 与自动生成的 `THIRD-PARTY-LICENSES.md` 装入对应 `@texel/engine-*` 子包，生成可发布的 `.tgz` tarball 与 `.sha256` 校验文件（替代旧 v1 `scripts/package.py`）。
- [x] 更新 `.github/workflows/`：`ci.yml`（Windows + Linux 全量 Rust / Node / Python / Playwright v2 验收）、`pages.yml`（用 Texel v2 构建 `site/` 发布至 GitHub Pages）与 `release.yml`（5 平台交叉/原生编译 `texel-engine`、打包并按顺序发布 `@texel/engine-*` → `texel` → `create-texel` 至 npm 与 GitHub Releases）。
- [x] 新增干净环境本地 tarball 端到端验收测试（`tests/m40/test_npm_tarball_e2e.mjs`）：打包真实 `@texel/engine-win32-x64`、`texel`、`create-texel` 的 `.tgz` tarball，在完全脱离仓库根目录的干净临时目录中安装，不设置 `TEXEL_ENGINE_BIN`，真实执行 `create-texel`、`texel new book/blog`、`texel check`、`texel build` 并校验零外网静态输出、退出码与许可证文件完整性。
- [x] 补齐 M40 验收报告 `REPORT.md`，更新 `ROADMAP.md`（M35–M40 全量收官）与 `CHANGELOG.md`。
