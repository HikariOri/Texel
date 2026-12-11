# ADR 0012: M6 增量编译、`watch` 与本地回环 `serve`

日期：2026-12-11。状态：采纳（移除桌面端应用范围，聚焦纯 CLI 与离线静态 HTML 交付）。

## 背景

M1–M5 已满足 PRD R01–R12。M6 交付增量编译、构建取消与进度事件、单发布者互斥、源/输出冲突强化防护，以及标准库 `texel watch` 与 `texel serve`（覆盖 `TESTING.md` T19、T20）。不包含桌面 GUI 应用。

## 决策

1. **两级可丢弃增量缓存与确定性（T19）**：
   - 在 `.texel/cache/` 落盘 AST 解析缓存（`parse-<sha256>.json`）与渲染状态缓存（`render-state-v1.json` + 内容寻址页面缓存 `.texel/cache/pages/<hash>.bin`）。
   - 解析缓存键绑定 schema 版本、相对源路径、源字节 sha256 与规范化 `[environments]` 配置哈希；lowering 仍实时校验磁盘图片资产。
   - `HtmlBackend::render_incremental` 为每页计算包含全局配置、TOC、节 IR、编号、解析引用、文献引用、内联书目、反链集合与前后页链接的 `page_resolved_hash`。仅重渲脏页、未变页直接复用缓存字节；缓存损坏自动丢弃重算，`--no-cache` 强制全量重算。全量与增量 `manifest.json` 保证字节级完全一致。
2. **源/输出冲突防护与单发布者锁（T20）**：
   - `project.output` 与配置、源、`.texel`、文献源、本地 `.csl` 样式或 `notebook.inputs` 任何重叠均在编译期拒绝（`E0002`）；目标目录含未受 `manifest.json` 管理的外部文件、被篡改文件或普通文件冲突时拒绝覆盖（`E0003`）。
   - 进程内按规范化项目根路径维护单发布者互斥锁；`BuildRequest` 支持 `cancel: Option<Arc<AtomicBool>>`（`BuildStatus::Cancelled`，CLI exit 130）与 `progress` 进度回调。
3. **标准库 `watch` 与 `serve`**：
   - 遵循 `TECH_STACK.md`“优先使用标准库，不为每一功能添加依赖”，零新增外部 crate 实现防抖增量 `watch`（默认不执行 Notebook）与仅绑定本机回环地址、严格规范化路径边界并拒绝符号链接的 HTTP/1.1 静态预览服务 `PreviewServer`。

## 后果

- 零新增 Rust/Python/npm 外部依赖；保持纯 CLI + 离线静态 HTML 架构，无任何 GUI/桌面端运行时负担。
