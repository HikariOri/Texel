# M42 验收报告：Markdown 与 Notebook 并行编译管线（确定性并发）

- **状态**：Passed ✓
- **关联 ADR**：[ADR 0052](../../adr/0052-v2-parallel-deterministic-compilation.md)
- **关联规划**：[PLAN.md](PLAN.md)

## 1. 交付内容

1. **ADR 与权威规范**：
   - 新增 [ADR 0052](../../adr/0052-v2-parallel-deterministic-compilation.md)，同步更新 [COMPILER_SPEC.md](../../spec/COMPILER_SPEC.md) 与 [CONFIG_SPEC.md](../../spec/CONFIG_SPEC.md)。
2. **Rust 引擎确定性并发管线（零新增外部 crate）**：
   - `crates/compiler/src/engine_v2.rs`：
     - 将编译阶段拆分为「串行发现全部书/Part/博客清单（Stage A）→ 统一扁平 `std::thread::scope` 16 MiB 栈工作窃取线程池并发编译所有 `.md` 与 `.ipynb`（Stage B）→ 按原始任务下标顺序确定性归并（Stage C）」；
     - 引入内部 `Semaphore`，将 `--execute` 模式下并发运行的独立 Python worker 进程数限制在 `notebook.resolved_max_concurrency(effective_jobs)` 内（默认 `min(jobs, 4)`），单本 `.ipynb` 内部所有代码单元格仍严格单内核顺序执行；
     - `compute_config_hash` 忽略 `notebook.max_concurrency`，保证并发调优不影响 `site-ir.json` 确定性哈希。
   - `crates/compiler/src/assets.rs`：新增 `AssetStore::merge` 确定性归并各工作线程产出的内容寻址资产。
   - `crates/compiler/src/notebook_trust.rs`：`.texel/`、`.texel/cache/` 目录创建容忍 `AlreadyExists` 竞争；Notebook 缓存写入升级为同目录唯一临时文件 + 原子 `rename`（含 Windows 瞬态重试）。
   - `crates/core/src/config.rs` & `crates/engine/src/main.rs`：支持 `notebook.max_concurrency` 配置与 `texel-engine compile/check -j, --jobs <N>` 参数校验。
3. **Node CLI 与配置接线**：
   - `packages/texel/src/{types,config,cli,ssg/build}.ts`：支持 `texel build` / `texel check` 的 `-j, --jobs <N>` 校验与透传，以及 `texel.config.ts` 中 `notebook.maxConcurrency` 校验与透传。

## 2. 真实测试与验证结果

| 验证项 | 命令 | 结果 |
| --- | --- | --- |
| Rust 格式检查 | `cargo fmt --all --check` | 通过 |
| Rust Clippy | `cargo clippy --workspace --all-targets --locked -- -D warnings` | 通过（0 警告） |
| Rust 公开 API 文档 | `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked` | 通过（0 警告） |
| Rust 全量单元/集成/文档测试 | `cargo test --workspace --locked` | 52/52 通过（含 M42 新增 `--jobs 1 vs 4` 字节等价、错误诊断顺序等价、8 线程并发原子缓存写入测试） |
| Node TypeScript 编译与测试（M36–M38） | `tsc` & `node --test packages/texel/dist-test/*.test.js` | 10/10 通过 |
| Python M42 并行确定性测试 | `python -m unittest discover -s tests/m42 -v` | 4 通过 / 1 跳过（`site/` 53 页与 36 `.md` + 4 `.ipynb` + 10 博客在 `--jobs 1` 与 `--jobs 4` 下 `dist/` 100% SHA-256 逐字节一致；非法 `--jobs` / `maxConcurrency` 与并行未信任 `.ipynb` 均按预期阻断；本机无 `ipykernel`，真实多内核 `--execute` 用例按需跳过） |
| Python M39 / M41 与官网同步校验 | `tests/m39`、`tests/m41`、`sync_site_demo.py --check` | 全部通过 |
| Playwright 真实浏览器离线 E2E | `node node_modules/@playwright/test/cli.js test`（M37–M41） | 8/8 通过 |

## 3. 限制说明

- 本机开发环境中未安装 Python `jupyter_client` / `ipykernel`，因此真实多内核 `--execute` 并发用例在本地按 `unittest.SkipTest` 跳过（未用 mock 冒充真实执行）；安装了 Jupyter 内核的环境会自动运行该测试。
- Stage 2 Node.js 侧的公式预编译与 Shiki 代码高亮目前仍留在主线程（已有内容哈希缓存复用），后续如需对超大规模站点进一步压低 Node 阶段耗时，可独立评估 `worker_threads` 池化。
