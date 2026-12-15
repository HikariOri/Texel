# Knowledge graph
节点为显式 ID 的 Symbol、结构和已引用书目（bib:key）；匿名对象归属最近显式 ID ancestor，否则 section。边方向定为 source→target：引用者→被引用对象、依赖者→前置知识、proof→theorem、派生→来源、推广→被推广对象、特例→一般对象、说明→对象、反驳→命题、引用者→文献、父→子。related_to 语义无向，存储时 lexicographic canonical pair。
自动从 ref occurrences 生成 references；proof of 生成 proves；显式关系属性见 LANGUAGE；不能自动把引用解释为依赖。节点 ID 不用编号。保留边 occurrences（source_id、span）；按 from/to/kind 去重，重复引用计数。contains 仅最近父子，避免全连接。
```json
{"schema_version":1,"nodes":[{"id":"thm-ftc","kind":"theorem","title":"牛顿—莱布尼茨公式","number":"1.2.1","href":"pages/sec-integral.html#thm-ftc"},{"id":"def-continuity","kind":"definition","title":"连续","number":"1.1.1","href":"pages/sec-limit.html#def-continuity"}],"edges":[{"from":"thm-ftc","to":"def-continuity","kind":"depends_on","count":1}]}
```
用邻接表或 petgraph；SCC 检查 depends_on，报告 W0601（self-loop 亦计）。一般引用环允许；DAG 路径仅针对显式依赖，不是数学正确性证明。反链查询按 incoming index，默认排除 contains；local graph BFS 双向深度 1–3、max nodes=300，类型过滤与 truncation 标记；全局图按 Part/Chapter 聚类，默认不显示 contains。布局由第一方 Canvas 渲染器管理，位置存当前页面的 UI 状态，不进 IR。单击节点预览，双击打开原段落；键盘可访问节点列表；导出 graph.json。排序稳定 by id/from/to/kind，未知 relation target error。M5 验收示例图含引用+依赖两种边、反链、深度限制、循环警告。

## 交互与主题（ADR 0013）
M28（[ADR 0042](../adr/0042-native-graph.md)）将本地 Cytoscape 替换为第一方 Canvas：固定初值的力导向布局、节点拖动、空白平移、滚轮锚点缩放、双指缩放、悬停高亮邻居并淡化其余、单击预览、双击跳转；节点/边颜色读取 CSS 变量（--tx-g-*），收到 tx-theme-change 事件后立即重绘。所有资源本地化，不放宽 CSP。

## M7–M10 多作品出版

集合根节点和边端点加作品 ID 与双冒号限定，引用与显式关系保留原边类型。未选作品不进入发布图谱。交互和布局沿用现有实现。

[使用示例](../manual/09-publication.md)

## M28 与 M30 布局、物理模拟与显示

全局图按所属章施加分组引力并绘制 Part/Chapter 边界。初始布局采用固定初值与确定性 Barnes-Hut 四叉树（$\theta = 0.8$）斥力计算，固定输入、视口与浏览器下初始坐标可重复；坐标不作为构建产物。筛选期间按模式保留已见节点坐标，刷新页面重置。

M30（[ADR 0044](../adr/0044-graph-physics-controls.md)）在拖动节点或调节力参数时启用带阻尼的实时物理模拟：拖动节点时相连邻居受弹簧与斥力实时拉动，松手后被拖节点保留在释放位置，其余节点阻尼收敛至阈值后自动停止动画循环（静止零占用）。侧边栏提供可折叠的布局参数面板，支持实时调节中心引力、节点斥力、连接拉力、连接距离，切换有向边箭头显示，以及一键重置参数与初始布局。节点半径按可见子图度数平滑缩放，绘制阶段对视口外元素执行裁剪。低倍率隐藏普通标签，高连接度或选中/悬停节点优先显示，长标题省略，完整标题可从列表和预览读取。沿用语义节点色、关系色、箭头及无向关系虚线；预览仍支持既有富文本，画布节点内不排版公式或图片。
