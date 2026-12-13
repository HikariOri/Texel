# 05 图谱与搜索

**简体中文** · [English](en/05-graph-search.md) · [日本語](ja/05-graph-search.md)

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

## 反向链接、悬停预览与跳转高亮

每页正文之后只有一个反向链接区。v2 书籍的章页在整章末尾汇总本章各节及其对象，v1 每节一页，按本页被引用对象分组列出**来自其他页面的反向链接**（默认过滤同页正文自引用，同页内部对象关联收起在可折叠区域中），并使用带语义色彩的关系徽章（如「依赖于」「证明了」「举例说明」「引用了」等，与知识图谱边色保持一致）完整渲染来源对象或引用段落的数学公式、语法高亮代码、图片与表格；鼠标悬停交叉引用、打开对象搜索弹窗或在图谱侧栏选中节点时，同样显示完整渲染的富文本预览。点击任意页内或跨页锚点链接跳转时，目标元素会自动滚动至视野中央并触发短暂的高亮提示。高亮结束后地址栏保留锚点，描边自动消失。无 JS 时使用浏览器原生锚点定位；点击任意插图、子图或 Notebook 图像输出可打开内置灯箱放大查看（支持点击/滚轮/+−缩放、左右键切换与 Esc 关闭）。

## 搜索

导航栏的「搜索」按钮打开对象搜索（定理、定义、公式、图表、文献、章节），支持中文与 Unicode，数据来自构建期生成的 `search.json`，完全离线。每个对象会自动附带所属父环境/小节的上下文路径（`context`），并纳入检索匹配，即使未给公式单独起 `title` 也可按所属定理名称搜到并一眼辨认。

## 命令行查询

以下命令使用 `texel init my-notes` 生成的定理。类型、关系和节点上限用于 `--focus` 指定的局部图。

```
texel graph --project my-notes --focus thm-sample --depth 2 --json
texel graph --project my-notes --backlinks thm-sample
texel graph --project my-notes --focus thm-sample --kind theorem --relation depends_on --max-nodes 50
```

**v2**　[项目、书籍与博客的创建、选择性发布、跨作品引用与迁移](09-publication.md)
