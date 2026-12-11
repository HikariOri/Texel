# ADR 0003 — Notebook 真实 kernel 与进程生命周期

日期：2026-12-10。状态：Windows/Linux 方案均已实测。

使用 nbclient 0.11.0、nbformat 5.11.1、ipykernel 7.4.0、jupyter_client 8.10.0。
测试自行创建 kernelspec，绑定当前 Python，不依赖全局 `python3` 指向。仅执行测试中作者提供的可信 cells；M4 再实现项目根+内容 hash 的持久信任流程。

最初 `taskkill /T /F` 实验出现存活后代 PID，拒绝采纳。Windows 改用带 KILL_ON_JOB_CLOSE 的 Job Object；在发送 cells 前将等待 stdin 的 worker 归入 Job。实际执行 kernel 再启动子 Python，触发总超时后验证两者均退出。未归入 Job 时拒绝开始执行。

Job 和进程组解决生命周期，不是代码沙箱。Python 仍拥有当前用户权限。共享变量输出 3、真实 PNG、Markdown MIME、失败传播均有实测。完整 worker JSON 协议、缓存、MIME 净化、执行限额仍是 M4。

Linux 首轮仅 killpg(worker) 失败：Jupyter kernel 可以创建独立 session，仍持有管道。改为终止可见后代再终止 worker 进程组；测试将 zombie 与仍在运行的进程区分。修复后四项真实测试通过。此方案不承诺抵御主动脱离进程树的恶意代码；若 M4 要求更强生命周期保证，必须另评估 cgroup，不将该能力称为沙箱。
