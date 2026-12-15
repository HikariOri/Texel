# M29　CSL 稳定性调查

- [x] 通过 [教材多进程测试](../../../tests/m29/test_csl_repeat.py) 复现 Windows 异常（此前记录见下方）。
- [x] 按 [ADR 0043](../../adr/0043-csl-locales.md) 处理语言归档解码错误，验证截断数据与全量语言归档解码。
- [x] 审计 CSL 依赖链 `unsafe` 代码、实测主线程峰值栈深，并单独验证全部内置样式归档路径（消除 `ieee` 静默回退）。
- [x] 完成本机 Windows 全量验收与 WSL Linux Rust/CSL 验收，并记录调查结论与平台边界（见 [M29 报告](REPORT.md)）。

## 调查记录

- 2026-12-14 首轮调查：设置 `TEXEL_CSL_RUNS=120` 运行 `tests/m29` 时，修改前第 17 次、修改后第 22 次进程退出 `0xC0000005`（标准错误为空），调整 `citationberg`/`ciborium` 优化级别仍复现。
- 2026-12-15 深度排查：
  - `ciborium 0.2.2`、`ciborium-ll 0.2.2`、`hayagriva 0.10.1` 源码中 `unsafe` 数量为 0，`vendor/citationberg` 声明 `#![deny(unsafe_code)]`；`texel check` 路径唯一 `unsafe` 为无参数 `GetUserDefaultUILanguage()`。
  - `cdb.exe` 退出前 `!teb` 实测 `examples/textbook` 主线程峰值栈深为 `0x51000`（324 KB），远低于 PE 头 `1024 KB` 栈上限。
  - 在正常本机 Windows（Debug 串行/6 并发、Release、全量 125 项 Python 测试与 37 项 Edge 浏览器测试）及 WSL Arch Linux 下累计执行 2,000+ 次独立进程与多样式构建，全部零失败，未再复现 `0xC0000005` 或 CBOR 解码 panic；Windows `Application Error (1000)` 事件日志亦无 `texel.exe` 崩溃记录。
  - 详见 [验收记录](REPORT.md)。
