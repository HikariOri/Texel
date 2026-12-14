# M28 原生图谱验收记录

2026-12-14。待办 04a 的首个切片已实现，完整发布验收仍有未关闭项。见 [ADR 0042](../../adr/0042-native-graph.md) 与 [任务清单](TASKS.md)。

## 变更与对照

第一方 Canvas 替换 Cytoscape，图谱数据仍由编译器生成。保留局部 BFS、过滤与截断、结构分组、语义色、预览、跳转和键盘列表。新增空白平移、指针锚点缩放、双指缩放及页面内按模式保留坐标。移除旧运行时、Node 依赖和许可打包，没有新增第三方依赖。规范、技术栈、三语阅读手册与官网说明同步更新。

[真实 fixture](../../../tests/m28/fixture) 含两个章、310 个节点：301 条中心星形关系、19 条局部密集关联、三个孤立对象，以及结构节点。局部图只显示 300 个节点并标记截断。用两个独立完整构建比较全部发布文件字节，核对原 Markdown 未变化。没有修改 golden。

实现前浏览器断言失败：期望一个原生画布，旧 Cytoscape 实际生成三个画布；记录保留在本地 `target/m28-red-browser.log`。发行包测试发现移除 Cytoscape 后许可根目录未创建，补上显式创建后通过；首轮输出为 `target/m28-python-first.log`。

## Windows 验证

| 命令 | 实际结果 |
|---|---|
| `cargo fmt --all --check` | 通过 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 通过 |
| `cargo test --workspace --locked` | 77 项通过，包含集成、golden 与文档示例 |
| `RUSTDOCFLAGS="-D warnings -D missing_docs" cargo doc --workspace --no-deps --locked` | 通过；PowerShell 使用对应环境变量写法 |
| `cargo build --bin texel --locked` | 通过 |
| `node node_modules/@playwright/test/cli.js test --reporter=line` | Edge 完整 37 项通过 |
| `node node_modules/@playwright/test/cli.js test tests/m28/browser.spec.js --reporter=line` | 最终双章样例 5 项通过，包括真实触摸协议输入 |
| `python -m pytest tests/m28 -q` | 最终双章样例通过 |
| `python -m pytest tests/m28 tests/m5 tests/m18 -q` | 最终专项 6 项通过，含原图谱回归与两次发行包字节比较 |
| `python -m pytest tests -q --tb=short` | 最后全量为 121 项通过、2 项失败，详见下节；不能宣布全量通过 |
| `pnpm install --frozen-lockfile --ignore-scripts` | 锁文件校验通过，移除 Cytoscape |
| `python scripts/sync_site_guides.py --check` | 通过 |
| `texel check --project site` / `texel build --project site` | 128 节、588 块、零警告 |

Python 使用本地 `target/m28-venv`，安装项目带哈希的 worker 依赖锁文件，真实 Notebook 验收未用 mock 替代。直接调用 Playwright CLI 等价于 package.json 的 test 脚本；项目没有 build 脚本。运行时为 Node 26.14.0、Python 3.14.10，安装器 pnpm 11.25.0 自带 Node 24.22.3，与 CI 锁定的 Node 25.1.0 / pnpm 10.20.0 不同；未改动项目版本要求。

## 交互性能

同一台 Intel i9-13900HX、Windows 10.0.26300、Edge 159.0.4402.55，300 节点局部图连续缩放 90 帧，记录 requestAnimationFrame 帧间隔：

| 渲染器 | 均值 | P95 |
|---|---:|---:|
| 原 Cytoscape | 8.28ms | 8.5ms |
| Canvas 最终专项复测 | 8.44ms | 8.7ms |

两者都低于本机 30fps 对应的 33.3ms 帧间隔；本次替换没有测出性能提升。这是短时交互测量，未包含初始化布局，不代表目标 i5/Ryzen 5 硬件或所有大图。基线局部图的 300 个节点和关系与最终样例相同；后续只是把三个不可达孤立对象移入第二章。原始 JSON 留在 `target/m28-cytoscape-benchmark.json` 和 `target/m28-native-benchmark.json`。

## 未关闭的全量验收故障

全量 Python 测试多轮出现不同位置的异常：CSL 或教材构建有时以 Windows `0xC0000005` 退出，无诊断；另有归档反序列化 panic。最后一轮失败项为 M14 教材命令与 M25 教材排版后重建，单独复验过的 CSL 与浏览器教材用例能通过。没有给测试加重试或跳过来掩盖问题。

从提交 `5854ed7` 的 `git archive HEAD` 在 `target/m28-baseline-src` 构建独立旧版 CLI，保留原 Cytoscape 实现。指定可信数学 worker 后运行 `python -m pytest tests/m3 tests/m14 tests/m25 -q --tb=short`，得到 16 项通过、2 项失败；旧版教材构建同样触发归档解析 panic（`Syntax(15945)`、`untagged enum Term`）。因此归档解析故障在 M28 之前已存在。Windows 访问异常的具体根因仍未确定，本轮没有修改 CSL 解析或依赖来猜测修复。

当前与基线输出分别保留在 `target/m28-python-final.log`、`target/m28-baseline-python.log`；首轮浏览器中的一次无诊断教材构建失败见 `target/m28-all-browser-first.log`，随后完整 37 项通过见 `target/m28-all-browser.log`。沙箱内 Rust 集成测试曾出现链接权限及进程异常，改用正常本机权限后完整通过。

## 平台与范围限制

现有 Rust/Python Windows/Linux CI 矩阵保留，浏览器 CI 新增 Linux Chromium，与 Windows Edge 并行。当前 WSL Arch 没有可用的 Rust、Node 和 pytest，因此没有运行 Linux 本机验收；远程 CI 也未触发，不能宣布双平台通过。

布局在主线程按有限轮次计算，拖动后没有持续物理模拟；大于 600 节点的全局图采用采样斥力，未完成大规模性能验收。坐标只保留在当前页面，重新加载重置。画布普通标签在低倍率隐藏，长标题省略；完整标题和富文本仍可从列表与预览读取。04b 的公式、图片节点未实现。

下一阶段先隔离并修复既有 CSL 归档/构建稳定性问题、跑通完整双平台验收，再继续 04a 的持续布局与参数调优。主题工作继续暂缓。
