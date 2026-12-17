# M42 规划：Markdown 与 Notebook 并行编译管线（确定性并发）

- **状态**：Completed ✓（见 [REPORT.md](REPORT.md)）
- **关联 ADR**：[ADR 0050](../../adr/0050-v2-rust-engine-and-node-ssg.md) · [ADR 0052](../../adr/0052-v2-parallel-deterministic-compilation.md)
- **关联规范**：[COMPILER_SPEC](../../spec/COMPILER_SPEC.md) · [NOTEBOOK_SPEC](../../spec/NOTEBOOK_SPEC.md) · [IR_SPEC](../../spec/IR_SPEC.md)

---

## 1. 目标与核心不变量

将当前单线程串行的 Markdown（`.md`）与 Jupyter Notebook（`.ipynb`）解析、净化与受信任执行流水线升级为**受限并发管线**，提升大篇幅多章书籍与多份 `--execute` Notebook 项目的构建速度，同时严格坚守：

1. **字节级确定性不变量（Determinism Invariant）**
   - 任意 `--jobs N`（如 `--jobs 1`、`--jobs 2`、`--jobs 4`、默认自动）编译同一项目，产出的 `.texel/ir/*.json`（`site-ir.json`、`graph.json`、`search.json`、`diagnostics.json`、`assets-manifest.json`）与最终 `dist/` 全部 HTML / JS / CSS / 资产必须**逐字节完全一致**。
   - 统一采用 **「串行发现任务清单 → 并行纯计算/独立进程执行 → 按原始声明顺序确定性归并」**（Map-Reduce）模式，绝不依赖线程完成先后决定符号顺序、编号、资产写入顺序或诊断顺序。

2. **Notebook 安全边界不降级**
   - **同一 `.ipynb` 内部**所有代码单元格依然严格在同一内核中**按顺序执行**（保持单元格状态依赖语义）。
   - **不同 `.ipynb` 之间**在 `--execute` 模式下可按受限并发度并行启动独立 `workers/python` 子进程，每个子进程独立受单格超时（`timeoutSec`）、整本超时（`totalTimeoutSec`）与输出上限（32 MiB / 128 MiB）约束，超时时各自终止整个进程树。
   - 信任校验（`.texel/trust.json`）在派生任何 Python worker 前完成；任一未信任或被篡改的 `.ipynb` 依然以 `E0501` 阻断，不执行未授权代码。

---

## 2. 分层设计清单

### 2.1 CLI 与配置接口
- `texel build` 与 `texel check` 新增可选参数 `--jobs <N>`（正整数，`--jobs 1` 强制串行，未传时默认按逻辑核数合理封顶，如 `min(available_parallelism, 8)`）。
- Node CLI 将 `--jobs <N>` 透传至 `texel-engine compile --jobs <N>`。
- 可选在 `texel.config.ts` 的 `notebook` 下支持 `maxConcurrency`（控制 `--execute` 时同时存活的 Python 内核上限，默认不超过 `min(jobs, 4)`，避免大内存科学计算内核争抢内存）。

### 2.2 Stage 1：Rust 引擎（`crates/compiler` + `crates/engine`）
1. **阶段拆分（Discover → Parallel Compile → Deterministic Merge）**：
   - **Discover**：按既有确定性顺序扫描 `books/<slug>/index.md`、Part `index.md`、各原子单章路径（`*.md` / `*.ipynb`）、`blogs/<slug>/index.md` 与 `about`，完成目录校验、去重与 Frontmatter 基础结构检查，构造有序工作任务列表。
   - **Parallel Compile**：
     - 对所有 `.md` 章节与博客：使用工作线程池（标准库 `std::thread::scope` 或经许可审查锁定的 `rayon`）并行执行 UTF-8 读取、`parse_with_frontmatter`、局部 `lower_section`、媒体校验与 SVG 白名单净化，每个任务仅产出局部结果（局部 IR + 局部资产列表 + 局部诊断），无共享可变状态竞争。
     - 对所有 `.ipynb` 章节：
       - 默认只读模式：与 `.md` 一同并发执行 JSON 解析、`#|` 指令解析、Markdown cell 解析与输出 MIME 优先级净化；
       - `--execute` 模式：先统一检查所有目标 `.ipynb` 的信任状态，再按受限并发度并行执行缓存未命中的 Notebook Python worker。
   - **Deterministic Merge**：按原始任务下标顺序依次合并 `BookIr`、注册 `AssetStore`、汇总并稳定排序 `diagnostics`，再执行全局 Pass 1（跨作品符号表与确定性编号）、Pass 2（引用/反链/CSL/图谱/搜索索引）与原子写入 `.texel/ir/`。
2. **并发缓存写安全**：
   - `.texel/cache/` 下的 Notebook 执行缓存采用「同目录唯一临时文件写入 + 原子 `rename`」策略（含 Windows 瞬态占用重试），防止多进程/多线程并发写同一缓存键损坏文件。

### 2.3 Stage 2：Node.js 前端渲染（`packages/texel/src/ssg/`，按基准择优启用）
- 在 `prepareMath`（去重后的数学表达式集合）与 `prepareCodeHighlights`（去重后的代码块集合）规模超过阈值时，评估使用 Node `worker_threads` 池化分片计算并按确定性键归并（小站点仍走主线程零启动开销，避免负优化）。

---

## 3. 验收门禁（Exit Gate）

1. **字节级确定性测试**：
   - 在 `site/`、`examples/textbook` 以及新增的 M42 多章多 Notebook 压测夹具（如 60+ `.md` 章 + 4 份真实 `.ipynb`）上，分别运行 `--jobs 1` 与 `--jobs 4`；
   - 逐文件比对 `.texel/ir/*.json` 与 `dist/` 全部产物的 SHA-256，要求 **100% 字节级一致**。
2. **多 Notebook 并行 `--execute` 实测**：
   - 使用真实 Python + Jupyter 内核并行执行多份独立 `.ipynb`，验证总耗时较 `--jobs 1` 明显下降、无缓存损坏、单本超时杀进程树不影响其余并发任务且报错确定。
3. **跨平台 CI 与全量回归**：
   - Windows 与 Linux CI 全量通过 `cargo fmt`、`cargo clippy`、`cargo test`、Node/Python 集成测试与 Playwright 浏览器测试。
