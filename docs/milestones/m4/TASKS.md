# M4 任务与验收

- [x] 阅读 NOTEBOOK_SPEC、ADR 0003 与 M0 notebook spike，记录 ADR 0010。
- [x] 先编写 T13–T17 与 `tests/fixtures/basic/` 失败 fixture / CLI 测试，保留红灯输出（`docs/milestones/m4/logs/m4-red.log`）。
- [x] 扩展 core：放开 `[notebook]` 配置与 `.ipynb` 源，新增 `BlockKind::Output` 与 `OutputKind`。
- [x] 实现 `workers/python/texel_worker`（`fingerprint`/`execute` JSON 协议、stdout 防污染、32/128 MiB 限额、eval=false 执行副本）。
- [x] 实现 Rust 进程树控制（Windows Job Object / Linux `/proc` 后代 + 进程组）、`.texel/trust.json` 信任记录与 `.texel/cache/` 执行缓存。
- [x] 实现 Notebook 源适配器（nbformat v4、cell IDs、`#|` 指令与 metadata、attachments、MIME 优先级、HTML/SVG 净化与安全表转换）。
- [x] 接入 CLI（`trust`、`--execute`、`--no-cache`）与 `render-html` 输出块渲染。
- [x] 运行 Windows/Linux 真实 `ipykernel` 集成测试（T13–T17）、`tests/fixtures/basic/` 端到端验收与离线浏览器验证。
- [x] 更新 CI 工作流（`.github/workflows/ci.yml`（原阶段工作流已合并））、核查锁文件/许可、撰写 M4 阶段报告与 M5 计划。
