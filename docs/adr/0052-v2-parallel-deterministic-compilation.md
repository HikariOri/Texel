# ADR 0052: 确定性并行文档与 Notebook 编译管线

- **状态**：Accepted
- **日期**：2026-12-17
- **关联**：[ADR 0050](0050-v2-rust-engine-and-node-ssg.md) · [M42 PLAN](../milestones/m42/PLAN.md) · [COMPILER_SPEC](../spec/COMPILER_SPEC.md) · [CONFIG_SPEC](../spec/CONFIG_SPEC.md)

## 背景

在多章书籍（数十至数百个 `.md` 单章）、多篇博客以及含多份需 `--execute` 执行的 Jupyter Notebook（`.ipynb`）项目中，单线程顺序解析和串行派生 Python worker 成为主要耗时瓶颈。同时 Texel v2 要求**严格字节级确定性**（相同输入产出完全一致的 JSON IR 与 HTML）与 **Notebook 安全边界不降级**（单本 Notebook 内 cell 顺序依赖、未信任 Notebook 绝不执行、缓存不损坏）。

## 决策

1. **零新增外部依赖的标准库确定性线程池（Map-Reduce）**：
   - Rust 编译引擎（`texel-compiler`）使用标准库 `std::thread::scope` + `AtomicUsize` 动态工作窃取 + `16 MiB` 工作线程栈，构建扁平单一任务池，不引入新第三方并发 crate、不产生嵌套线程池过订阅。
   - **三段式编译**：
     1. **串行发现（Discover）**：按确定性顺序读取全部 `books/<slug>/index.md`、Part `index.md` 与 `blogs/` 目录，校验目录边界、重复章路径与根级 Frontmatter，生成有序的编译任务列表（跨全部书籍的单章/附录任务 + 全部博客任务）。
     2. **并行编译（Parallel Map）**：每个工作线程持独立的局部 `AssetStore` 与诊断列表，并行执行 Markdown 文件读取、`parse_with_frontmatter`、局部 `lower_section`、媒体读取与 SVG 净化，以及 `.ipynb` 解析、输出净化与受信任 `--execute` 执行。
     3. **确定性归并（Ordered Reduce）**：按任务原始下标顺序依次合并 `AssetStore`（SHA-256 内容寻址，天然幂等）、诊断列表（最终统一 `sort_diagnostics`）与各书/博客的 `BookIr`，随后进入全局 Pass 1/Pass 2（符号表、编号、跨作品引用、CSL 文献、图谱与搜索索引）。
2. **Notebook 受限并发执行与原子缓存写入**：
   - `--jobs <N>`（CLI 参数 `-j` / `--jobs`，默认 `min(available_parallelism, 8)`，`--jobs 1` 强制串行）控制全局工作线程数。
   - `texel.config.ts` 新增可选 `notebook.maxConcurrency`（默认 `min(jobs, 4)`），通过内部 `Semaphore` 限制 `--execute` 模式下同时存活的独立 Python worker 进程数，避免内存争抢。
   - **单本 `.ipynb` 内部所有代码单元格仍严格在同一内核中顺序执行**；信任校验在启动 worker 之前由既有 `is_trusted` 门禁完成。
   - `.texel/cache/nb-*.json` 与 `.texel/` 目录创建升级为并发安全模式：容忍目录 `AlreadyExists` 竞争，缓存写入采用同目录唯一临时文件 + 原子 `rename`（Windows 瞬态占用重试）。
   - `notebook.max_concurrency` 不参与 `config_hash` 计算，确保调整并发度绝不改变 `site-ir.json` 的确定性字节输出。

## 影响

- **字节级确定性**：对同一项目，任意 `--jobs 1` 与 `--jobs N` 产生的 `.texel/ir/*.json`、`assets/` 与 `dist/` 逐字节完全一致。
- **可维护性**：零新增 Cargo 依赖，不改变 IR v3 schema，向后完全兼容。
