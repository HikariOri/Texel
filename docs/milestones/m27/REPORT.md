# M27 本地视频验收记录

待办 01 的首个嵌入类型为本地视频。见 [ADR 0041](../../adr/0041-local-video.md) 和 [示例源文件](../../../tests/m27/fixture/notes/wave.md)。

## 从失败到通过

实现前专项测试有 9 项失败、4 项通过。首次验证分段请求时，服务器返回了完整响应 200。增加单段字节范围支持后，测试覆盖 206、416、开放结束位置和后缀范围。两轮失败输出保留在本地 `target/m27-red.log` 和 `target/m27-range.log`。

## 本地验证

- Windows 和 WSL Linux 均通过 `cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、严格 rustdoc 检查及 `cargo test --workspace`，各通过 77 项 Rust 测试。
- Windows 上 `python -m pytest -q` 通过 122 项。Windows 与 WSL Linux 上 `python -m pytest tests/m27 -q` 各通过 16 项，覆盖资源去重、路径和格式检查、编号引用、缺失封面时保留上次产物以及两种格式的分段读取。
- Windows Edge 上 `pnpm test` 通过 32 项。视频用例通过 `texel serve` 播放 WebM，跳到 1.25 秒并检查窄屏布局及引用跳转。
- `python scripts/sync_site_guides.py --check`、`texel check --project site` 和 `texel build --project site` 通过。三语站点含 128 节、586 个块，零警告。

## 样例和限制

使用本地 FFmpeg 按正弦函数生成两秒无声行波，尺寸 320 × 180，每秒 24 帧。测试使用 VP8 WebM、H.264 MP4 和 PNG 封面。官网复用 WebM 和封面。构建和运行 Texel 无需 FFmpeg。

仅支持项目内的 MP4 和 WebM。构建时完整读取资源，检查基本文件头，不转码，也不验证每帧。MP4 已验证发布和分段读取，实际解码取决于浏览器和系统。本轮未运行远程 CI。
