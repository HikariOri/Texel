# M6 任务清单（增量编译、`watch` 与 `serve`）

对应规范：[ROADMAP.md](../../design/ROADMAP.md)、[COMPILER_SPEC.md](../../spec/COMPILER_SPEC.md)、[ARCHITECTURE.md](../../design/ARCHITECTURE.md)、[TESTING.md](../../design/TESTING.md)（T19、T20）及 [ADR 0012](../../adr/0012-m6-incremental-watch-serve.md)。

- [x] 审阅 M6 规范与缓存/发布边界，落盘 ADR 0012 与本任务清单。
- [x] TDD 红灯：新增 `tests/m6/test_m6_incremental_watch_serve.py`（覆盖 T19 全量/增量确定性哈希一致与页级复用、T20 源/输出冲突防护、缓存损坏自动恢复、`watch` 与 `serve`）并记录 `docs/milestones/m6/logs/m6-red.log`。
- [x] 实现编译器两级可丢弃增量缓存（`crates/compiler/src/incremental.rs`）、`HtmlBackend::render_incremental` 按页 resolved hash 差异渲染、取消令牌与进度事件、单发布者互斥锁，以及 T20 源/输出冲突强化防护。
- [x] 基于 Rust 标准库实现 `texel watch`（防抖增量重建、默认不执行 Notebook）与 `texel serve`（回环地址静态预览、规范化路径防越界与拒绝符号链接）。
- [x] 在 Windows 与 WSL Linux 上完成 `fmt`/`clippy -D warnings`/`cargo test`/`pytest`/`pnpm test` 全套离线验收与日志脱敏审计。
- [x] 新增 `.github/workflows/ci.yml`（原阶段工作流已合并），同步更新 `COMPILER_SPEC.md`、`ROADMAP.md` 与 `docs/milestones/m6/REPORT.md`。
