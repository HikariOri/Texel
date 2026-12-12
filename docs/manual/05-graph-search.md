# 05 图谱与搜索

## 图谱数据

构建时 Texel 为所有带显式 ID 的对象、结构（part/chapter/section）和被引用的文献生成知识图谱，写入 `graph.json`。边的方向是「引用者 → 被引用者」：

| 边 | 来源 |
|---|---|
| `references` | 正文中的 `@id` 引用（自动） |
| `proves` | `proof` 的 `of` 属性 |
| `depends_on` / `derives_from` / `generalizes` / `specializes` / `illustrates` / `contradicts` / `related_to` | 你写的关系属性 |
| `cites` | `[@key]` 文献引用 |
| `contains` | 父子结构（默认不显示） |

引用不会被自动解释为依赖。`depends_on` 构成环时给出 `W0601`。

## 交互式图谱页（`graph.html`）

- 力导向布局：拖拽节点，滚轮 / 按钮缩放，适应画布。
- 悬停节点时高亮其邻居、淡化其余；单击在侧栏预览，双击跳转到原文。
- 模式：全局图（按 Part/Chapter 聚类）或以某节点为中心的局部图（深度 1–3，节点数上限 `graph.max_local_nodes`）。
- 过滤：节点类型、关系类型、Part、是否显示 `contains`；顶部有搜索框。
- 键盘可用：右侧有等价的节点列表。
- 随 light / dark 主题即时换色。
- 每个页面导航栏的「图谱」会带 `?focus=<当前对象>` 打开局部图。

## 反向链接与悬停预览

每个对象页下方列出引用它的位置（反向链接）；鼠标悬停交叉引用时显示完整渲染的富文本预览卡片（包含数学公式、图片、代码块、三线表与列表等，支持在卡片内滚轮浏览，内部引用自动转为纯文本以避免递归嵌套）。

## 搜索

导航栏的「搜索」按钮打开对象搜索（定理、定义、公式、图表、文献、章节），支持中文与 Unicode，数据来自构建期生成的 `search.json`，完全离线。

## 命令行查询

```
texel graph --project my-notes --focus thm-ftc --depth 2 --json
texel graph --project my-notes --backlinks thm-ftc
texel graph --project my-notes --kind theorem --relation depends_on --max-nodes 50
```