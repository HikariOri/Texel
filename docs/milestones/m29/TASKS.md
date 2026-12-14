# M29　CSL 稳定性调查

- [x] 通过 [教材多进程测试](../../../tests/m29/test_csl_repeat.py) 复现 Windows 异常。
- [x] 按 [ADR 0043](../../adr/0043-csl-locales.md) 处理语言归档解码错误，验证截断数据。
- [ ] 定位访问异常的具体调用栈，单独验证样式归档路径。
- [ ] 完成 Windows 与 Linux 全量验收。

设置环境变量 TEXEL_CSL_RUNS 为 120，运行 python -m pytest tests/m29 -q。每次启动新的 CLI 进程，首次失败即停止。修改前第 17 次、修改后第 22 次检查退出 0xC0000005，标准错误为空。首轮记录在本地 target/m29-red.log。单独调整 citationberg 与 ciborium 的优化级别仍复现，未保留构建参数。Windows cargo test --workspace --locked 与严格 Clippy 通过。尚无证据表明访问异常与解码返回错误有相同根因。
