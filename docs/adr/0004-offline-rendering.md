# ADR 0004 — 本地数学资源和受限 MathJax 配置

日期：2026-12-10。状态：采纳。

KaTeX 0.19.1 与 MathJax 4.1.3 各在真实 Edge 中渲染 20 公式，拦截非回环请求，验证无外联、无 merror、相同锚点和编号。KaTeX trust=false、strict=error、maxExpand=1000；不共享宏状态。

MathJax 默认组合包在严格 CSP 下尝试创建 blob speech worker，实测初始化失败。改用 startup + input/tex-base + ams + output/svg，并显式定位 mathjax-newcm-font 4.1.3 本地资源。不启用 require/autoload，也不放宽 script-src。当前实验未覆盖语音/盲文功能；M3 如加入须单独验证本地 worker 与 CSP，不能以加载 CDN 解决。

官方配置参考：[MathJax accessibility](https://docs.mathjax.org/en/latest/options/accessibility.html)，本地包 README 的字体路径说明。

Cytoscape.js 3.35.1 实测 1000 节点/3000 边输入、双向深度 3 局部筛选（最多 300 节点）、类型过滤和真实鼠标点击。此实验不声称达到 30fps，也不实现编译器图谱语义。
