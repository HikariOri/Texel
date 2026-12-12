# ADR 0024　MathJax New Computer Modern

已接受 · 2026-12-12

沿用 ADR 0016。NewCM 4.1.3 由 pnpm-lock.yaml 随 MathJax 4.1.3 锁定，本地包声明 Apache-2.0。动态 SVG 用同版本 CDN 字体，静态 worker 从 mathjax 的模块上下文解析包。字体参与缓存键。v1 默认 tex。

[配置、迁移和示例](../manual/09-publication.md)
