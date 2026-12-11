# M5 任务清单（知识图谱、反链、对象搜索与声明式环境注册）

对应规范：[ROADMAP.md](../../design/ROADMAP.md)、[GRAPH_SPEC.md](../../spec/GRAPH_SPEC.md)、[PLUGIN_SPEC.md](../../spec/PLUGIN_SPEC.md)、[TESTING.md](../../design/TESTING.md)（T18、T21）及 [ADR 0011](../../adr/0011-m5-graph-backlinks-search-environments.md)。

- [x] 审阅 M5 相关规范、既有 M0–M4 代码与 Cytoscape 3.35.1 离线包许可（MIT），落盘 ADR 0011 与本任务清单，同步更新规范阶段合同。
- [x] TDD 红灯：新增 `tests/m5/test_m5_graph_env.py`（覆盖 T18 引用环/依赖环 W0601、T21 声明式自定义环境与属性/重复注册/无效 counter、反链、局部 BFS 深度与截断、`texel graph` CLI 及 `tests/fixtures/basic/` 端到端图谱）并记录 `docs/milestones/m5/logs/m5-red.log`。
- [x] 解锁 `[graph]` 与 `[environments]` 配置及校验（`crates/core`），新增 `Graph`/`Backlink`/`SearchIndex` IR 模型；扩展 `crates/parser` 支持 `parse_with_envs` 动态环境与自定义属性（string/bool/int/required）校验。
- [x] 实现编译器图谱与搜索管线（`crates/compiler/src/graph.rs`）：显式 ID 节点 + `bib:key`、最近父子 `contains`、自动 `references`/`cites`/`proves` 与全部显式关系（`related_to` 字典序规范化）、Tarjan SCC `depends_on` 环告警 `W0601`、反链索引与局部 BFS 查询、`search.json` 与 `graph.json` 确定性输出；解锁 CLI `texel graph`。
- [x] 集成离线 Cytoscape 3.35.1 与静态阅读器交互（`crates/render-html`）：`graph.html`（局部/全局聚类图、节点/关系/Part/关键词过滤、截断提示、缩放平移、节点预览与跳转、键盘可访问替代列表）、页面反链面板、引用 250ms 净化悬停预览与离线 Unicode 对象搜索，保持严格 CSP `connect-src 'none'`；人工复核更新 `t02_nested.html.golden`。
- [x] 补齐 Rust 单元/集成测试与离线 Playwright 浏览器 E2E（`tests/m5/browser.spec.js`，验证图谱点击/过滤/截断/键盘列表、反链跳转、悬停预览、中文搜索、自定义环境、XSS 防护与零外部请求）。
- [x] 在 Windows 与 WSL Linux 上完成 `fmt`/`clippy -D warnings`/`cargo test`/`pytest`/`pnpm test` 全套离线验收，脱敏审计 `docs/milestones/m5/logs/`。
- [x] 新增 `.github/workflows/ci.yml`（原阶段工作流已合并），更新 `ROADMAP.md` 与 `docs/milestones/m5/REPORT.md`。
