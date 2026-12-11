# ADR 0013：light/dark 主题与力导向交互图谱

状态：已接受（2026-12-11）

## 决策
- 新增 assets/theme.js（同步加载，防闪烁；CSP script-src 'self' 不变）：初始主题=localStorage(texel-theme) 否则 prefers-color-scheme；导航栏 .tx-theme-toggle 切换并持久化；触发 tx-theme-change 事件。
- theme.css 全部颜色走 CSS 变量；:root[data-theme=dark] 覆盖；无 JS 时用 prefers-color-scheme 回退。图谱颜色用 --tx-g-* 变量。
- 图谱布局由 breadthfirst/grid 改为 cose（力导向），增加悬停邻居高亮与双击跳转；仍为静态预编译 graph-data.js + 本地 cytoscape，无网络依赖。
- 配置 theme.name 仍只接受 default，暂不增加自定义主题。

## 影响
t02_nested HTML golden 因新增 theme.js 与按钮而更新（已核对仅这两处差异）。

## 限制
未重跑浏览器端（Playwright）图谱验收；cose 布局为运行时随机初始化，不属于字节级确定性输出范围。
