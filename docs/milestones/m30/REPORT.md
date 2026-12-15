# M30 原生图谱持续物理模拟、参数调节与大规模优化验收记录

2026-12-15。待办 04a 第二切片已完成本机 Windows 全量验收与 WSL Linux Rust 验收。见 [ADR 0044](../../adr/0044-graph-physics-controls.md) 与 [任务清单](TASKS.md)。

## 变更摘要

- **确定性 Barnes-Hut 四叉树与视口裁剪（[graph-canvas.js](../../../crates/render-html/assets/graph-canvas.js)）**：以固定插入与遍历顺序实现第一方纯 JS Barnes-Hut 四叉树（$\theta = 0.8$，最大深度 16），将每步斥力由 $O(N^2)$ 与大于 600 节点的跳步采样升级为 $O(N \log N)$；绘制阶段对当前视口外节点、边与聚类框执行边界裁剪。
- **持续物理模拟与自动休眠**：加载与筛选沿用固定初值确定性预布局（`reload()` 坐标完全可重复）；拖动节点时被拖节点锚定至指针并加热带阻尼的实时物理模拟，相连邻居受弹簧与斥力实时拉动，松手后被拖节点停留在用户放置的位置，其余节点阻尼收敛至 `alpha < 0.008` 自动停止动画循环（静止零占用）。
- **布局参数与显示控制面板（[lib.rs](../../../crates/render-html/src/lib.rs)、[assets.rs](../../../crates/render-html/src/assets.rs)）**：在侧边栏新增默认折叠的 `#tx-graph-settings` 表单面板，支持实时调节中心引力、节点斥力、连接拉力、理想连接距离，切换有向边箭头显示，以及一键重置参数与确定性初始布局；节点半径与命中区域按当前可见子图度数平滑缩放，悬停/选中叠加柔和外圈，同时确保选中但非相邻节点在悬停孤立节点时正确淡化。
- **红灯先验与文档同步**：先添加 [tests/m30/browser.spec.js](../../../tests/m30/browser.spec.js) 并在实现前记录失败日志（本地 `target/m30-red-browser.log`）；同步更新 [GRAPH_SPEC.md](../../spec/GRAPH_SPEC.md)、三语手册与官网指南，未新增任何第三方依赖、未放宽 CSP、未修改 golden。

## 大规模与交互性能实测

同一台 AMD Ryzen 9 9950X3D、Windows 10.0.26300、Edge 159.0.4402.55，真实 CLI 编译产物连续 90 帧 `requestAnimationFrame` 缩放帧间隔测量：

| 场景 | 实现 | 节点数 | 初始布局耗时 | 缩放均值 | 缩放 P95 |
|---|---|---:|---:|---:|---:|
| M28 局部星形图 | M30 原生 Canvas | 300 | — | 4.11 ms | 4.50 ms |
| M30 大规模全局图（基线） | M28 跳步采样（45 轮） | 1,057 | 146 ms | 4.13 ms | 4.80 ms |
| M30 大规模全局图（最终） | M30 Barnes-Hut（75 轮）+ 裁剪 | 1,057 | 116 ms | 4.11 ms | 4.60 ms |

两项基准均远低于 30fps 对应的 33.3 ms 帧预算；原始测量 JSON 保留在本地 `target/m28-native-benchmark.json`、`target/m30-large-baseline.json` 与 `target/m30-large-benchmark.json`。

## 本机 Windows 验证

| 命令 | 实际结果 |
|---|---|
| `cargo fmt --all --check` | 通过 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 通过 |
| `RUSTDOCFLAGS="-D warnings -D missing_docs" cargo doc --workspace --no-deps --locked` | 通过 |
| `cargo test --workspace --locked` | 80 项通过（含单元、集成、golden 与 16 个文档示例） |
| `cargo build --bin texel --locked` | 通过 |
| `target\debug\texel.exe check --project site` / `build --project site` | 128 节、590 块、零警告 |
| `python scripts/sync_site_guides.py --check` | 通过 |
| `python -m pytest tests -q --tb=short` | 125 项全部通过（含真实 Notebook 与 M29） |
| `node node_modules/@playwright/test/cli.js test --reporter=line` | Edge 全量 40 项通过（含 M28 5 项与 M30 3 项） |

## 本机 WSL Arch Linux 验证

| 命令 | 实际结果 |
|---|---|
| `cargo fmt --all --check` | 通过 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 通过 |
| `RUSTDOCFLAGS="-D warnings -D missing_docs" cargo doc --workspace --no-deps --locked` | 通过 |
| `cargo test --workspace --locked` | 80 项全部通过 |
| `cargo build --bin texel --locked` | 通过 |
| `texel check --project site` | 128 节、590 块、零警告 |

## 范围与平台限制

- WSL Arch Linux 未安装 Linux 版 `pip`/`pytest`、Node 与 Chromium，Linux 侧 Python 套件与 Chromium 浏览器测试仍待远端 GitHub Actions CI（[ci.yml](../../../.github/workflows/ci.yml)）推送后触发验证。
- 性能实测基于本机高端桌面处理器，不代表所有移动或低功耗设备上的绝对帧率。
- 画布节点内渲染数学公式与图片属待办 04b，不在本切片范围内。
