# M5 知识图谱、反链、悬停预览、离线对象搜索与声明式环境注册阶段报告

日期：2026-12-11。结论：M5 垂直切片（`[graph]` 与 `[environments]` 声明式扩展配置、动态环境与自定义属性解析、确定性知识图谱 `graph.json`、非递归 Tarjan SCC `depends_on` 依赖环告警 `W0601`、局部双向 BFS 与截断标记、反链索引、离线搜索索引 `search.json`、`texel graph` CLI、以及集成离线 Cytoscape.js 3.35.1 的静态交互图谱/键盘节点列表/页面反链/250ms 净化悬停预览/Unicode 搜索）已在 Windows 与 WSL Linux 本机完成全套离线验收，T18、T21、M1–M4 回归、`tests/fixtures/basic/` 端到端与离线浏览器 E2E 全部通过，PRD R01–R12 全部满足；CI 工作流已添加（`.github/workflows/ci.yml`（原阶段工作流已合并）），远端 CI 尚未运行。未新增任何锁外依赖，未提前混入 M6 功能。

## 变更概览

- **设计决策与规范同步**：新增 [ADR 0011](../../adr/0011-m5-graph-backlinks-search-environments.md) 与 [M5 任务清单](TASKS.md)；同步更新 [CONFIG_SPEC.md](../../spec/CONFIG_SPEC.md)、[COMPILER_SPEC.md](../../spec/COMPILER_SPEC.md)、[IR_SPEC.md](../../spec/IR_SPEC.md)、[LANGUAGE_SPEC.md](../../spec/LANGUAGE_SPEC.md) 与 [ROADMAP.md](../../design/ROADMAP.md) 的阶段合同。
- **核心配置、IR 与解析器扩展**（`crates/core`、`crates/parser`）：
  - `config.rs` 放开 `[graph]`（`max_local_nodes`，默认 300）与 `[environments.<name>]`（`title`/`numbered`/`counter`/`style`/`attributes`），严格校验环境名冲突（内置环境/容器/保留名报 `E0002`）、安全 CSS class token（`E0002`）、counter 存在性与 `members` 一致性（`E0301`）及自定义属性名冲突（`E0002`）。
  - `model.rs` 新增 `Graph`、`GraphNode`、`GraphEdge`、`GraphEdgeOccurrence`、`Backlink`、`SearchIndex`、`SearchItem` 并扩展 `ResolvedBook` 与 `Meta.custom_attrs`（空时跳过序列化，保持 `ir.json` 既有黄金快照字节不变）。
  - `parser` 新增 `parse_with_envs` 与 `attributes::parse_with_custom`，无需改动 Rust 解析器即可支持自定义环境及 `string`/`bool`/`int` 类型与 `required` 属性校验（缺必填/未知属性/类型错均报 `E0103`）。
- **编译器图谱、Tarjan SCC、反链、搜索与 CLI**（`crates/compiler`、`crates/cli`）：
  - 新增 `crates/compiler/src/graph.rs`：收集全部显式 ID 节点与被引用书目节点 `bib:<key>`（含 `part`/`chapter`/`section` 归属），生成最近父子 `contains`、自动 `references`/`cites`/`proves` 及全部显式关系（`related_to` 字典序规范化），按 `(from, to, kind)` 去重计数并保留稳定排序的 `occurrences` 与上下文片段。
  - 实现零外部依赖的迭代式 Tarjan SCC 仅检测显式 `depends_on` 环与自环，报 `W0601` 警告（不阻断发布；普通引用环合法不告警），并通过 1500 节点长链单测验证无栈溢出。
  - 提供可复用查询 `query_local_graph`（双向 BFS 深度 1–3、`max_local_nodes` 与 `truncated` 标记、节点/关系类型过滤）与 `query_backlinks`/`all_backlinks_by_target`（默认排除 `contains` 与自反边），并确定性输出 `graph.json` 与 `search.json`。
  - CLI 解锁 `texel graph [--project PATH] [--focus ID] [--depth 1|2|3] [--max-nodes N] [--kind KIND] [--relation REL] [--include-contains] [--backlinks ID] [--json]`；`serve`/`watch` 保持 `E0001`（留待 M6）。
- **离线 Cytoscape 图谱与静态阅读器交互**（`crates/render-html`）：
  - 将 M0 已锁定且验证的 MIT 许可 `cytoscape@3.35.1`（`cytoscape.min.js` + `LICENSE`）打包至 `crates/render-html/assets/cytoscape/`。
  - 生成转义安全的只读同源脚本 `assets/graph-data.js` 与 `assets/search-data.js`，在不放宽严格 CSP（`connect-src 'none'`）的前提下同时兼容本地 HTTP 与直接 `file://` 离线打开。
  - 新增 `graph.html`（默认局部图、深度 1–3、截断提示、全局 Part/Chapter 聚类模式、默认隐藏 `contains`、节点/关系/Part/关键词筛选、缩放平移、画布点击预览与原文跳转、同步键盘可访问替代节点列表）、章节页与书目页反链面板、引用 250ms 纯文本净化悬停预览及 `/` / `Ctrl+K` 离线 Unicode 对象搜索弹窗。
  - 经人工复核更新 [t02_nested.html.golden](../../../crates/compiler/tests/golden/t02_nested.html.golden)（仅增加 `search-data.js`、`data-root-prefix=".."` 与导航栏图谱/搜索工具入口）；[t02_nested.ir.golden](../../../crates/compiler/tests/golden/t02_nested.ir.golden) 字节级保持不变。

## 验证命令与实际结果

所有测试均在离线锁依赖状态下使用本地编译二进制、真实 `ipykernel` 与离线 Edge 浏览器运行，脱敏日志保存在 本地验收记录（原始 `.log` 文件已按 `.gitignore` 排除出仓库）（已审计确认零私密用户名或本机绝对路径残留）：

| 检查项 | 平台 | 命令 | 结果 | 证据日志 |
|---|---|---|---|---|
| 失败基线（TDD 红灯） | Windows | `python -m pytest tests/m5 -q --tb=short`（实现前） | exit 1（4 failed，预期失败） | `m5-red.log` |
| 格式检查 | Windows | `cargo +stable fmt --all -- --check` | exit 0 | `windows-fmt.log` |
| Clippy 静态检查 | Windows / Linux | `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | exit 0（双平台零告警） | `windows-clippy.log` / `linux-clippy.log` |
| Rust 单元/集成/黄金测试 | Windows / Linux | `cargo test --workspace --locked --offline` | exit 0（56 passed：core 4、parser 11、compiler 13 含 1500 节点 SCC 与黄金测试、render-html 2、M0 spikes 26） | `windows-rust.log` / `linux-rust.log` |
| 真实二进制 + `ipykernel` 验收 | Windows / Linux | `python -m pytest tests/m1 tests/m2 tests/m3 tests/m4 tests/m5 -v` | exit 0（23 passed：M1 3 + M2 6 + M3 5 + M4 5 + M5 T18/T21/局部图反链/`tests/fixtures/basic/` 确定性 4 项） | `windows-cli.log` / `linux-cli.log` |
| 真实离线浏览器验收 | Windows (Edge) | `pnpm test` | exit 0（12 passed：M0 3 + M1 2 + M2 1 + M3 2 + M4 2 + M5 悬停预览/中文搜索/反链/Cytoscape 点击与键盘节点列表/全局聚类/截断与 XSS 防护 2 项，零外部请求） | `windows-browser.log` |

## 依赖与许可证

- M5 未新增任何外部依赖包：`crates/render-html/assets/cytoscape/` 复用 `package.json` / `pnpm-lock.yaml` 中 M0 已锁定且验证的 `cytoscape@3.35.1`（`MIT`，随包附 `LICENSE` 与 `NOTICE.md`）；Rust 侧 `graph.rs` 采用纯标准库邻接表 + 迭代式 Tarjan SCC，零新增 crate。

## 已知限制

- 静态阅读器对象搜索当前采用离线 JSON 索引 + 客户端大小写不敏感 Unicode 子串匹配 baseline（符合 `TECH_STACK.md` v1 定位），大规模全书分词/高亮检索（如 Tantivy）留待 M7+。
- 图谱页面布局位置保留在客户端临时 UI 状态中（按 `GRAPH_SPEC.md` 不写入 IR）；超大规模图谱建议始终使用默认局部图模式与 `max_local_nodes` 限额。
- 增量重建与 `serve`/`watch`（T19、T20）留待 M6。
- 远端 GitHub Actions CI 与 Linux 浏览器 E2E 尚未运行。

## 下一阶段（M6）

M6 交付增量编译与 `watch`/本地回环 `serve`（T19、T20）：
1. 实现按页 resolved hash 比较与受影响页面传播的增量构建（验证全量与增量 `manifest.json` 字节一致，T19），以及源/输出冲突防护（T20）。
2. 解锁 `texel watch` / `serve` 与稳定增量构建任务取消/进度事件机制，并完成 Windows/Linux CI 验收。
