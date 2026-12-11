# ADR 0011: M5 知识图谱、反链、悬停预览、本地对象搜索与声明式环境注册

日期：2026-12-11。状态：采纳。

## 背景

M4 已完成多页编译、编号、交叉引用、三线表、图组、BibTeX/CSL、双数学引擎（KaTeX/MathJax）与 Notebook 受控执行，满足 PRD R01–R08、R10、R12 及部分 R11。M5 需要补齐 PRD R09 与完整 R11（使 R01–R12 全部满足），对应 `TESTING.md` T18、T21 与 `GRAPH_SPEC.md`、`PLUGIN_SPEC.md`：
1. 放开 `[graph]` 与 `[environments]` 配置节，支持声明式自定义环境注册，无需修改 Rust 解析器即可参与编号、引用、渲染与图谱。
2. 编译器生成确定性知识图谱（`graph.json`）、Tarjan SCC `depends_on` 依赖环告警（`W0601`）、反链索引与本地离线搜索索引（`search.json`），并开放 `texel graph` CLI 导出与局部查询。
3. 静态离线 HTML 阅读器集成 Cytoscape.js 3.35.1 局部/全局交互图谱与键盘替代列表、页面反链面板、引用 250ms 净化悬停预览及离线 Unicode 对象搜索，同时严格维持 CSP `connect-src 'none'` 与零外部网络请求。

## 决策

1. **声明式环境注册（`[environments.<name>]`）**：
   - 环境名须匹配 ASCII 小写标识符 `^[a-z][a-z0-9-]*$`，禁止与内置环境（`ENVIRONMENTS`）、内置容器（`table`/`figure-group`/`bibliography`）或保留结构名（`part`/`chapter`/`section`/`heading`/`equation`/`figure`/`block`/`bib`）重名；冲突报 `E0002`（执行 `PLUGIN_SPEC.md`“注册名称冲突报错”）。
   - `title` 为必填非空显示标签（渲染时强制 HTML 转义）；`style` 可选，默认等于环境名，须为安全 CSS class token `^[a-z][a-z0-9-]*$`（非法报 `E0002`）。
   - `numbered` 可选，缺省时若声明了 `counter` 则为 `true` 否则为 `false`。若声明 `counter`，该 counter 必须存在于默认或自定义 `[numbering.counters]` 中（否则 `E0301`）；若环境同时出现在某 counter 的 `members` 与自身 `counter` 字段，两者必须一致（否则 `E0301`）；若仅声明 `counter` 且未在 `members` 列出，编译器自动将该环境加入该 counter 的 `members`。`numbered = true` 但未绑定任何 counter 时报 `E0301`。
   - 自定义属性通过 `[environments.<name>.attributes.<attr>]` 定义 `type = "string" | "bool" | "int"` 与 `required = true | false`（默认 `false`）；属性名须匹配 `^[a-z][a-z0-9_-]*$` 且不得与内置属性重名（否则 `E0002`）。解析器通过 `parse_with_envs` 动态接收配置表，未知属性、类型错误或缺少必填属性均报 `E0103`，无需改动 Rust 解析器源码；自定义属性存入 `Meta.custom_attrs`（空时跳过序列化，保持既有 `ir.json` 黄金兼容）。
   - 绑定至 `theorem` counter 的自定义环境允许作为 `proof {of="..."}` 的合法目标。

2. **知识图谱构建、SCC 环检测与反链查询（`crates/compiler/src/graph.rs`）**：
   - 节点集合为全部显式 ID 符号（`part`/`chapter`/`section`/显式 ID 块与子图）及全部被引用书目 `bib:<key>`（`kind = "bibliography"`），携带 `part`/`chapter`/`section` 归属信息以支持全局聚类与筛选，按 `id` 稳定排序。
   - 匿名对象（如正文段落、匿名公式、匿名 `proof`）的源节点归属最近显式 ID 祖先，若无则归属所在 `section.id`。
   - 边类型严格遵守 `GRAPH_SPEC.md`：
     - 结构与块父子：`contains`（仅最近显式 ID 父子，避免全连接）。
     - 自动生成：`references`（来自 `@ref`/`@refs`）、`cites`（来自 `[@key]`，目标 `bib:<key>`）、`proves`（来自 `proof {of="..."}`）。
     - 显式属性：`depends_on`、`related_to`（语义无向，按字典序规范化 `(min, max)`）、`derives_from`、`generalizes`、`specializes`、`illustrates`、`contradicts`。
   - 边按 `(from, to, kind)` 去重并累加 `count`，保留稳定排序的 `occurrences`（`source_id`、`span` 与可读纯文本 `snippet`）；边列表按 `(from, to, kind)` 稳定排序。
   - 使用零外部依赖的邻接表 + Tarjan 强连通分量（SCC）算法仅检查 `depends_on` 边（含自环 self-loop），对每个环报告 `W0601` 警告（不阻断发布）；普通 `references` 引用环合法且不告警。
   - 反链查询按 incoming index 默认排除 `contains` 与自反边（`from == to`），并对无向 `related_to` 双向索引；局部图查询以双向 BFS（深度 1–3、`max_local_nodes` 默认 300、按 ID 稳定遍历）支持节点/边类型过滤与 `truncated` 标记。

3. **CLI `texel graph` 与构建产物**：
   - 放开 `texel graph [--project PATH] [--focus ID] [--depth 1|2|3] [--max-nodes N] [--kind KIND] [--relation REL] [--include-contains] [--backlinks ID] [--json]`；默认导出纯 `graph.json` 格式到 stdout（告警输出至 stderr），传 `--json` 时返回与其他子命令一致的 CLI JSON 信封（含 `diagnostics`、`graph`、`backlinks`、`stats`）。`serve`/`watch` 仍报 `E0001`（留待 M6）。
   - `ResolvedBook` 纳入 `graph` 与 `search` 字段；`build` 除原有产物外确定性输出 `graph.json`、`search.json`、`graph.html`、`assets/graph-data.js`、`assets/search-data.js`、`assets/graph.js` 与 `assets/cytoscape/{cytoscape.min.js,LICENSE}`。

4. **严格 CSP（`connect-src 'none'`）下的离线交互体验与黄金快照更新**：
   - 将 M0 已锁定且验证的 MIT 许可 `cytoscape@3.35.1`（`cytoscape.min.js` + `LICENSE`）嵌入 `crates/render-html/assets/cytoscape/`。
   - 为同时保持最严格 CSP（`connect-src 'none'`）并支持双击本地 `file://` 直接打开静态产物，编译器在输出 `graph.json` / `search.json` 供外部工具读取的同时，同步生成转义安全（转义 `<`/`>`/`&`/U+2028/U+2029）的 `assets/graph-data.js` 与 `assets/search-data.js`，通过 `script-src 'self'` 加载，绝不放宽 CSP 或发起任何外部请求。
   - 悬停预览（250ms 延迟）与搜索结果全部以纯文本（`textContent`）渲染，不注入原始 HTML、不递归嵌套预览、不执行 Notebook。
   - `graph.html` 默认展示局部图（深度 1–3、上限取 `[graph].max_local_nodes`、含截断提示），支持切换全局图（按 Part/Chapter 聚类、默认隐藏 `contains`）、按节点类型/边类型/Part/关键词过滤、缩放平移、节点预览与原文跳转，并提供同步过滤的键盘可访问替代节点列表。
   - 经人工复核更新 `crates/compiler/tests/golden/t02_nested.html.golden` 以反映新增的离线搜索脚本标签与导航栏图谱/搜索入口；`t02_nested.ir.golden` 保持字节级不变。

## 替代方案与权衡

- **引入 `petgraph` vs 自写邻接表 Tarjan SCC**：`GRAPH_SPEC.md` 明确允许邻接表或 `petgraph`；自写 Tarjan SCC 仅约 60 行且零新增 crate/lockfile 变更，完全确定性，满足当前与大规模性能目标。
- **放宽 CSP `connect-src 'self'` 使用 `fetch()` vs 生成同源只读数据脚本**：`fetch()` 在浏览器直接打开 `file://` 本地 HTML 时会因 CORS 失败，而生成转义后的 `graph-data.js`/`search-data.js` 既保持 `connect-src 'none'` 又同时兼容 `http://127.0.0.1` 与 `file://` 离线阅读。

## 后果

- 零新增 Rust/Python/npm 外部依赖（复用了 M0 已锁定的 `cytoscape@3.35.1`，MIT 许可）。
- PRD R01–R12 全部闭环；`crates/compiler::graph` 的局部图、反链与搜索索引模型可供 CLI 与静态阅读器统一复用。
