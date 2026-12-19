# ADR 0065　CI 工作流中的命令解析

状态　采纳。关联 [M45 终端验收](../milestones/tui/TODO.md)。

[CI 运行 50518966620](https://github.com/HikariOri/Texel/actions/runs/50518966620) 在生成任务前失败。原第 50 行将 pip 的 `--only-binary=:all:` 参数直接放在 YAML 普通标量中，末尾的冒号与空格被解析为映射分隔符。

Windows PTY 安装步骤改用 `run: |`，保留 pip 参数、版本、执行条件及测试矩阵。复用仓库已锁定的 `yaml` 依赖，在 [Node 回归测试](../../packages/texel/tests/workflows.test.ts) 中解析所有工作流并检查各步的 `run` 类型。可在提交前运行 `pnpm --filter texel test:build` 和 `node --test packages/texel/dist-test/workflows.test.js`。这项检查覆盖 YAML 语法，Actions 表达式和运行环境仍由远端验收。
