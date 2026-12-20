# M37 阅读主题补充验收

[决策及清单](../../adr/0061-reader-theme-playground.md) · [实验站](../../../examples/playground/README.md) · [浏览器验收](../../../tests/m37/presets.spec.js)

## 默认 GitHub 布局（[ADR 0067](../../adr/0067-github-default-theme.md)）

本地构建核对官网 53 页、Playground 59 页，所有 HTML 根节点均为 `data-preset="github"`。两个项目执行 `texel check` 均为零警告。29 项 Node 测试和 37 项 Edge 浏览器测试通过。上述结果来自 Windows 本地工作区。

空配置最初返回未定义的布局。切换为 GitHub 后去掉了旧首页的渲染分支和专用样式。主站、两个脚手架与 Playground 默认使用 GitHub。固定布局只带一套布局样式，选择器仍有 17 项。自定义站点的显式布局继续生效。

Edge 测试覆盖官网 360 px 书架与章节跳转。首次全量回归发现 GitHub 布局隐藏文章封面，已恢复封面并保留原有可见性断言。切换到减少动态效果时原有过渡可能继续播放，现会取消运行中的过渡，相关用例连续运行四次通过。

## 主题 API v1 补充验收（Windows x64、Edge）

[ADR 0064](../../adr/0064-theme-api.md) · [接口测试](../../../packages/texel/tests/theme-api.test.ts) · [真实站点测试](../../../tests/m37/themes.spec.js)

- 首轮三项全部失败，缺少独立 CSS 文件、`defineTheme` 导出和 `--tx-motion-duration`。接通后窄屏测试发现深色切换期间立即打开选择器会滚离 `#fold-open`，375 px 视口内该块的可见比例变成 0。滚动后改为局部过渡，定位当前可见小节，并限制弹窗聚焦引发的滚动。原失败用例复测通过。
- `pnpm --filter texel typecheck`、`pnpm --filter texel build`、`pnpm --filter texel test:build` 通过。`pnpm --filter texel test` 通过 25 项，`pnpm test --reporter=list` 通过 36 项。浏览器测试包括 17 个独立包固定构建、360 px 深色书架、375 px 切换与 1366 px 桌面布局、键盘焦点、目标动效、减少动态效果、章节变量、提示块、表格与 KaTeX。
- 在页首记录真实 `animationstart` 事件。Frost、Gazette、GitHub、Material、3-hexo 的 `::view-transition-new(root)` 分别触发 `tx-mist`、`tx-print`、`tx-fade`、`tx-lift`、`tx-slide`。
- Playground 生成 59 页。潮汐手记生成 6 页。分别使用 `build --no-cache` 输出到独立目录，再与普通构建比较相对路径及字节，111 个和 40 个文件完全一致。
- `node scripts/package-npm.mjs --js-only --out-dir target/theme-packs-final` 生成 19 份压缩包及校验文件。另一次本地打包后，使用 `npm install --offline --ignore-scripts` 安装全部 17 个主题，按 npm 包名导入 GitHub，构建 6 页并确认样式只含 GitHub 布局。没有发布到注册表。
- 手册站原有 `site/dist` 两次原子替换返回 EPERM。`node packages/texel/dist/cli.js build --project site --output ../target/theme-doc-site` 成功生成 53 页，HTTP 预览确认 `#sec-custom-theme` 存在。未覆盖原目录。Linux CI 和发布流程仍需单独执行。

## 早期 Playground 实测（Windows）

- 初始验收在旧版首页找不到 `.tx-preset-trigger`。追加 GitHub 时选择器预期 17 项，实际 16 项。Fluid 在 375 px 视口曾占 391 px。全站链接检查报告 29 处含重复项的无效片段，涉及 `sec-texel-post`、分部和虚拟附录。对应回归测试均已通过。
- `pnpm --filter texel typecheck`、`pnpm playground:build` 与 `node packages/texel/dist/cli.js check --project examples/playground` 通过，内容检查零警告。42 个 HTML 页面、8 篇文章、2 本书、125 个图谱节点。无缓存重建后对比全部 94 个发布文件，路径和字节一致。
- `pnpm --filter texel test:build` 和 `pnpm --filter texel test` 通过 23 项。第一次运行加载了没有对应源码的旧 `dist-test/theme.test.js` 并失败。已保留旧编译目录，按当前测试源码重新编译。
- `pnpm test --reporter=list` 在 Edge 上通过 20 项。四项新增测试覆盖首页和窄屏样章的主题切换、标签页联动、3-hexo 筛选、灯箱、真实 Notebook 已保存输出、文献、图谱参数、搜索、站内片段、英日界面与外部媒体加载前状态。另用预览服务验证 WebM 的字节范围请求返回 206，Edge 能播放该视频。
- 未在本机执行 Linux CI、外部播放器联网播放或 Notebook 代码执行。后续可在 E01、E02 的独立主题包工作中评估公开组件覆盖接口。

## 语法对照补充验收

[决策与清单](../../adr/0062-syntax-comparison.md) · [专项测试](../../../tests/m37/syntax.spec.js)

- 初始失败包括任务项期望 3 个勾选框而实际为 0，图组的 display 为 block，导航缺少语法入口，邮箱链接缺少 mailto 前缀。后续全站检查检出两条指向章节导语的反链缺失锚点。已修复并复验。
- Windows 上运行 `cargo fmt --all --check`、`cargo clippy --workspace --all-targets --locked -- -D warnings`、`cargo test --workspace --locked`，55 项测试通过。运行 `cargo build -p texel-engine --locked` 更新本地引擎用于集成测试。
- `pnpm --filter texel typecheck`、`pnpm --filter texel test:build`、`pnpm --filter texel test` 通过，Node 测试 23 项。运行 `pnpm playground:build` 生成 59 页与 270 个图谱节点，`node packages/texel/dist/cli.js check --project examples/playground` 零警告。使用 `build --project examples/playground --no-cache --jobs 1` 重建，111 个文件路径及字节一致。
- `pnpm test --reporter=list` 在 Edge 上通过 28 项。逐节对比 13 章、105 例的源文件、代码块及正文，检查 1366 和 375 像素下的实际渲染，验证深链接、筛选、17 个主题、引用、视频元数据与外部媒体点击前状态。
- 主机没有 pytest，用 `python -m unittest tests.m39.test_v2_examples_and_site tests.m41.test_trilingual_i18n tests.m42.test_parallel_compilation` 通过 12 项。缺少 jupyter_client 和 ipykernel，跳过 1 项真实内核并行执行。实验站读取已有 Notebook 输出。Linux CI 仍待验证。

## 阅读器反馈修订

[ADR 0063](../../adr/0063-reader-semantics.md) · [验收用例](../../../tests/m37/reading.spec.js)

- 首次运行三组浏览器验收均失败，旧版缺少安全标记、节的富文本预览和代码语言栏。标记事件分离后，旧 AST 测试预期 Text，改为逐字核对 Markup 原文，并以真实浏览器确认脚本只显示为文本。
- Windows 上通过 Rust 格式检查、Clippy、55 项 Rust 测试、前端类型检查和 23 项 Node 测试。Python 集成 12 项通过，仍跳过缺少内核依赖的 1 项。
- `pnpm test --reporter=list` 在 Edge 通过 31 项，包含脚注多次返回、同章与跨书来源、图组和子图、页码与章号、非连续编号、折叠解答跳转、打印事件展开与恢复、Gazette 证毕标记、代码语言和从 0 开始的标签页。未检查纸质打印结果。
- 语法对照更新为 13 章 109 例。内容检查零警告。59 个页面，无缓存单线程重建前后 111 个文件逐字节一致。下一步在 Linux CI 复验，并在有 Jupyter 内核的环境中运行并行执行测试。
