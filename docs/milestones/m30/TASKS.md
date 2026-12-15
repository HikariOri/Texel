# M30　原生图谱持续物理模拟、参数调节与大规模优化

[待办 04a](../../design/BACKLOG.md) 第二切片 · [ADR 0044](../../adr/0044-graph-physics-controls.md)

- [x] 先添加 failing 浏览器测试（[tests/m30/browser.spec.js](../../../tests/m30/browser.spec.js)）：覆盖拖动实时拉动邻居与自动休眠、力参数滑块调节与重置、箭头开关，以及真实 CLI 编译的 1,050+ 节点大规模全局图交互帧率验收。
- [x] 在 [graph-canvas.js](../../../crates/render-html/assets/graph-canvas.js) 中实现确定性 Barnes-Hut 四叉树斥力、视口裁剪、按度数节点缩放、带阻尼自动休眠的实时物理模拟以及参数/重置 API。
- [x] 在 [lib.rs](../../../crates/render-html/src/lib.rs) 与 [assets.rs](../../../crates/render-html/src/assets.rs) 中加入默认折叠的布局参数与显示控制面板及样式，保持键盘可访问与明暗主题兼容。
- [x] 同步更新 [GRAPH_SPEC.md](../../spec/GRAPH_SPEC.md)、三语手册与官网指南，通过 `sync_site_guides.py --check`。
- [x] 完成 Windows 全量验收（Rust / Python / Playwright Edge 含 M28 与 M30）与 WSL Linux Rust/CSL 验收，记录 [REPORT](REPORT.md)。
