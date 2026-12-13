# M15　官网迁至 project

[ADR 0030](../../adr/0030-site-project.md) · [产品待办](../../design/BACKLOG.md)

- [x] 先加入官网验收，记录 v1 站点的失败输出。
- [x] 23　`site/texel.toml` 改为 `kind = "project"`，登记 `guide` 与 `notes` 两本书，加入站点外观。
- [x] 23　说明文件改为 `guide` 的章，按 v2 改写配置、快速开始、Notebook、图谱与输出说明。
- [x] 23　删除 v1 Demo 副本，`site/textbook/` 改为 `examples/textbook` 的逐字节副本，说明书改用跨作品引用。
- [x] 23　验证站内链接、锚点与静态资源均可解析，Pages 仍发布 `site/dist/html`。
- [x] 新增 `scripts/sync_site_demo.py`，一条命令同步示例书副本。
- [x] 同步引用旧路径的测试、测试说明与路线图。
- [x] 记录本地验收、限制和后续任务。
