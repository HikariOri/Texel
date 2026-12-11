# ADR 0010 — M4 Notebook 源适配、受控 Python Worker、信任与缓存

状态：采纳；日期：2026-12-11。

M4 接通 `.ipynb`（nbformat v4）源适配、真实外部 `ipykernel` 执行、显式信任授权、内容寻址缓存与 MIME 净化（T13–T17），并打通仓库贯穿式示例 `examples/`（无须修改 `examples/` 源文件）。不提前混入 M5（图谱/反链/注册扩展）或 M6（增量构建/watch/serve）。

## 关键决策

1. **只读默认与显式信任授权（T13）**：
   - `book.toml` 放开 `.ipynb` 源，`texel.toml` 放开 `[notebook]` 配置节。默认 `check`/`build` 仅读取 `.ipynb` 存量输出，不启动 Python，不回写 `.ipynb`。
   - 执行代码必须同时满足：`--execute` 参数 + 本地信任记录匹配（`sha256(canonical_project_root)` + 相对路径 + 规范化可执行代码内容哈希）。信任记录存放在项目 `.texel/trust.json`，不包含明文私有绝对路径。
   - 新增 CLI 子命令 `texel trust <notebook> [--project PATH] [--json]` 显式记录信任；非交互模式下未授权或代码修改后执行均立即报 `E0501`（不自动执行、不卡死等待交互）。明确声明：信任授权与进程树清理不是代码沙箱。

2. **版本化 Python Worker 与跨平台进程树终止（T15）**：
   - 在 `workers/python/texel_worker/` 实现版本化 JSON-line 协议（`version = 1`，`op = "fingerprint" | "execute"`），通过 `python -m texel_worker` 直接 spawn（禁止 shell 插值）。worker 启动时重定向 `sys.stdout` 到 `sys.stderr`，仅通过保留的协议流输出单行 JSON，防止第三方库打印污染协议。
   - 沿用 ADR 0003 已验证的跨平台生命周期方案并在 Rust 侧原生实现：Windows 使用 Win32 Job Object（`JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`）在写入 stdin 请求前绑定 worker 进程，总超时关闭句柄终止整个进程树；Linux 使用独立 session（`setsid`）并在超时时扫描 `/proc` 递归终止所有可见后代再 `SIGKILL` 进程组。超限（32 MiB/输出、128 MiB/Notebook）报 `E0505`，超时或 kernel/cell 报错报 `E0502`，不缓存失败结果，不覆盖旧 `dist/html`。

3. **Cell 指令与 MIME 净化管线（T14、T16、T17）**：
   - 优先级：`#| key: value` 首部标量指令 > `cell.metadata.texel` > `[notebook]` 项目默认值；重复或未知键报错。
   - `echo=false` 隐藏代码；`output=false` 隐藏输出且不注册其内部符号/资产；`eval=false` 在执行副本中以 no-op 替换并清空输出（未执行模式保留存量输出）；`warning=false` 仅隐藏 stderr 警告流，不隐藏执行错误；`cache=false` 整本 Notebook 跳过缓存。单 cell 内存在多个可编号图/表时若指定 `label` 报 `E0103` 消除歧义。
   - MIME 优先级严格遵循 `NOTEBOOK_SPEC`：`text/markdown` → `image/svg+xml` → `image/png` → `image/jpeg` → `text/latex` → `text/html` → `text/plain`。`text/markdown` 经 parser 与 lowering 注册真实符号/公式/引用；`image/svg+xml` 经 `quick-xml` 净化并哈希落盘；`text/html` 经结构化净化，仅安全 `<table>` 转为 `BlockKind::Table`，其余危险脚本/属性一律剥离并安全降级为纯文本。

4. **内容寻址执行缓存**：
   - 缓存保存在 `.texel/cache/nb-<sha256>.json`，键由 worker 版本 + 规范化可执行 Notebook 内容 + Python/kernelspec/包环境指纹 + 声明的 `inputs` 文件哈希 + 执行选项派生；提供 `--no-cache` 跳过缓存读取。缓存损坏时丢弃重算，只缓存成功结果，从不缓存信任授权。
