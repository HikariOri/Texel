# 知识图谱数据与交互规范（Texel v2）

> 权威依据：[ADR 0050](../adr/0050-v2-rust-engine-and-node-ssg.md)  
> 职责边界：**Rust 编译引擎仅产出纯数据 `graph.json`**，不包含任何 HTML 模板或前端 Canvas 脚本；图谱可视化、物理布局、主题配色与 i18n 文案全部由前端 React `<KnowledgeGraph />` 组件负责。

---

## 1. 图谱语义与数据生成（Rust 引擎职责）

1. **节点范围**：
   - 显式声明 ID 的语义对象（定理、定义、公式、图表、表格、Callout 等）、结构节点（书籍、Part、章、节、博客文章、关于页）以及已引用的书目条目（`bib:<key>`）。
   - 无 ID 的匿名对象归属最近的显式 ID 祖先，否则归属所在节/章；不作为独立图谱节点。
   - 多作品站点中节点与边端点采用作品限定 ID（`<work-id>::<object-id>`）；未发布草稿不进入图谱。
2. **边方向与关系类型**：
   - 自动由交叉引用生成 `references`（引用者 → 被引用对象）；
   - 由 `proof {of="..."}` 生成 `proves`（证明 → 命题）；
   - 由结构包含生成 `contains`（仅直接父 → 子，避免全连接）；
   - 显式关系属性（`depends_on`、`derives_from`、`generalizes`、`specializes`、`illustrates`、`contradicts`）均保持 source → target；
   - 无向关系 `related_to` 按字典序规范化端点对去重。
   - 严禁把普通 `references` 自动推断为 `depends_on`。
3. **校验与循环检测**：
   - 未知关系目标报 `E0201` 并阻断发布；
   - 使用强连通分量（SCC）检测 `depends_on` 依赖环（含自环），报告警告 `W0601`（不阻断发布）；一般 `references` 环合法。
4. **排序与确定性**：
   - `nodes` 按 `id` 字典序稳定排序；`edges` 按 `(from, to, kind)` 去重计数并稳定排序；`backlinks` 按目标 ID 与来源位置稳定排序。
   - 输出中**不包含 `.html` 路径或绝对磁盘路径**，仅提供逻辑定位字段（`work_id`、`page_id`、`anchor`），由前端路由解析为最终链接。

### 1.1 `graph.json` 结构示例（`schema_version = 3`）

```json
{
  "schema_version": 3,
  "max_local_nodes": 300,
  "nodes": [
    {
      "id": "algebra::thm-spectral",
      "work_id": "algebra",
      "page_id": "ch-matrices",
      "anchor": "thm-spectral",
      "kind": "theorem",
      "title": "谱定理",
      "number": "1.1.1",
      "group": { "part": null, "chapter": "ch-matrices" },
      "in_degree": 3,
      "out_degree": 0
    }
  ],
  "edges": [
    {
      "from": "svd::sec-decomp",
      "to": "algebra::thm-spectral",
      "kind": "references",
      "count": 1
    }
  ],
  "backlinks": {
    "algebra::thm-spectral": [
      {
        "source_id": "svd::sec-decomp",
        "work_id": "svd",
        "page_id": "blog",
        "anchor": "sec-decomp"
      }
    ]
  }
}
```

---

## 2. 前端图谱渲染与交互要求（React 前端职责）

前端通过 React 组件 `<KnowledgeGraph />` 消费 `graph.json`（及 `site-ir.json` 中的结构化预览片段）：

1. **视图与焦点策略**：
   - 支持全局图（按作品/Part/章聚类，默认隐藏 `contains`）与局部图（BFS 双向深度 1–3，上限默认 `max_local_nodes = 300`，超限时显示截断提示）。
   - 无显式 `?focus=` 时默认聚焦度数最高的连通非结构节点，避免进入 0 边孤立视图。
2. **布局与物理交互**：
   - 采用确定性初始布局 + Barnes-Hut 四叉树（$\theta = 0.8$）斥力计算；坐标仅存前端运行时状态，不进入构建产物。
   - 支持节点拖动（实时拉动邻居并自动阻尼收敛至静止）、画布平移、指针锚点滚轮缩放与双指触摸缩放。
   - 提供可折叠布局力参数面板（中心引力、节点斥力、连接拉力、连接距离、箭头开关与一键重置）。
3. **可读性、主题与无障碍**：
   - 节点半径按可见子图度数平滑缩放，视口外元素裁剪；Canvas 节点/边标签带背景光晕描边防穿插。
   - 全部配色读取前端三层 CSS 变量（`--tx-g-*` / `--tx-graph-bg`），切换明暗或阅读主题立即重绘。图谱状态与力参数保留。文章及关于页的逻辑节定位到页首，Part 锚点定位到分部标题，虚拟附录分部定位到所属书首页的附录入口。
   - 单击节点在侧栏展示结构化富文本预览（支持公式与反链列表），双击或点击按钮跳转原文；同时提供完整键盘可访问的节点列表与筛选器。
   - 所有控件名称、关系名、类型名均走前端 i18n 字典。
