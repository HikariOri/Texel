# 11　CI 与 npm 发布

[发行决策](../adr/0066-npm-theme-release.md) · [分发规范](../spec/COMPILER_SPEC.md) · [主题包实现](../design/THEME_IMPLEMENTATION.md) · [GitHub 工作流](../../.github/workflows/release.yml)

## 运行方式

| 触发方式 | 执行内容 | 对外发布 |
| --- | --- | --- |
| main、master 推送，或拉取请求 | Windows 与 Linux 的 Rust、Node、Python、终端、浏览器、真实 npm 包测试 | CI 只上传测试产物。main 另有独立的官网部署工作流 |
| Actions → Release → Run workflow | 在选中版本运行 CI，构建五个平台引擎及所有 JS 包，验证完整集合 | 无。手动运行即使选择标签也不发布 |
| 推送匹配版本的 `v*` 标签 | 完成上面的验证，再检查 npm 已有版本并发布 | npm 全部成功后创建 GitHub Release 并附上包和摘要 |

[CI](../../.github/workflows/ci.yml) 在普通验证中打包当前平台的引擎、两个 CLI 与 17 个主题，合计 20 个包。上传的就是测试使用的归档。完整发行包含 24 个压缩包和 24 个同名 `.sha256` 文件。引擎目标为 Windows x64、macOS arm64 与 x64、Linux glibc x64 与 arm64。GitHub 的现行 [runner 标签](https://docs.github.com/en/actions/reference/runners/github-hosted-runners) 区分 macOS Intel 与 Apple Silicon。

## 本地验收

在仓库根目录使用项目指定的 Rust、Node 和 pnpm 版本，先安装锁定依赖。输出目录请选择空目录。校验器会拒绝多出的旧版本或无关文件。

```sh
pnpm install --frozen-lockfile
cargo build --release -p texel-engine --locked
pnpm --filter texel build
pnpm --filter create-texel build
pnpm --filter texel test:build
pnpm --filter texel test
node --test tests/m40/release.test.mjs
node scripts/package-npm.mjs --out-dir target/npm-ci-host
node tests/m40/test_npm_tarball_e2e.mjs target/npm-ci-host
```

最后一条命令在临时目录中解包，检查实际二进制、脚手架、许可证、Python worker、主题入口和随主包分发的 CSS。它先用 GitHub 默认布局构建，再从 `@texel/theme-gazette` 导入布局并重建。第三方 JS 依赖复用锁定的工作区安装。测试还使用归档副本验证缺包、摘要不符和单平台包集被误用作正式发行时会失败。

要在本地复核完整发行，从同一次 Release 演练下载 `release-engine-*` 和 `release-js-packages`，将归档及其校验文件放到同一空目录，执行以下命令。该命令不访问 npm。

```sh
node scripts/release-npm.mjs artifacts
```

## 版本与授权

1. 检查 `packages/texel/package.json`、`packages/create-texel/package.json`、五个引擎包和所有主题包的 npm 版本一致。同步主包的 `optionalDependencies` 与 `pnpm-lock.yaml`。仓库根测试包和 Rust crate 有各自的版本。
2. 核对每个包的 `repository.url` 与 `repository.directory`。公开仓库名称须与 GitHub 大小写一致，详见 [npm 来源证明](https://docs.npmjs.com/generating-provenance-statements/)。确认发布账号可以发布 `texel`、`create-texel` 及 `@texel` 作用域下的全部包。首次发布须具备创建新包的权限。
3. 在 GitHub Actions Secrets 配置可用于自动发布的 `NPM_TOKEN`，勿将其写入仓库、命令参数或产物。只有标签推送对应的 npm 步骤使用该凭据。发布任务使用 `id-token: write` 生成来源证明。凭据缺失时直接失败。
4. 使用 Release 的手动入口验证待发布提交。正式发行时标签必须与 npm 版本完全匹配，例如版本 `0.2.0-alpha.0` 对应 `v0.2.0-alpha.0`。带预发布后缀的版本使用 npm `next`，同时标记为 GitHub 预发布。正式版本使用 `latest`。见 [npm publish](https://docs.npmjs.com/cli/v11/commands/npm-publish/)。
5. 发布脚本先验证全部文件，再按平台包、`texel`、`create-texel`、主题的顺序发布。包名从工作区清单和目录核对，主题清单由自动测试与实际注册表比较。所有包使用 public 和 provenance，关闭 npm 生命周期脚本。

## 官网与 Playground

每次推送到 `main`，[Pages 工作流](../../.github/workflows/pages.yml)从同一提交构建[官网](https://hikariori.github.io/Texel/)与 [Playground](https://hikariori.github.io/Texel/playground/)。官网顶栏提供入口。GitHub 提供的站点地址包含项目路径，发布脚本据此设置两个项目各自的 `site.url` 与 `site.base`。任一项目检查或构建失败时，保留上一次部署。

本地安装依赖并构建引擎后，在仓库根目录执行以下命令。

```sh
pnpm pages:build
node packages/texel/dist/cli.js preview --dir target/pages
```

默认预览根地址为 `http://localhost:4173/`。验证项目子路径下的分享和订阅地址时，可在构建前设置环境变量 `TEXEL_PAGES_URL` 为完整官网地址。单独运行 `pnpm playground` 仍使用示例配置。

## 失败处理

- **缺包、额外文件或摘要不匹配**　核对同一次运行的构建产物。请勿合并来自不同标签的文件，也不要手动补写校验值。
- **标签错误或缺少权限**　检查标签与所有包版本、仓库名称、npm 凭据和作用域权限。修正配置后再运行失败的任务。
- **只发布了部分包**　npm 的多包发布无法原子回滚。优先保留原始构建产物，重跑失败的任务。脚本先查每个精确版本的公开注册表记录，完整性值相同则跳过。任一已存在版本的内容不同会中止整批发布。发生版本冲突时应核实原因，再决定是否统一升版。
- **官网仍显示旧版**　检查同一提交的 Pages 构建与部署，确认 `target/pages/index.html` 和 `target/pages/playground/index.html` 均已生成。npm 发布与官网部署相互独立。
