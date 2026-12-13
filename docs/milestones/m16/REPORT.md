# M16　作品元数据与个人站点验收

2026-12-13 · [决策](../../adr/0031-work-metadata-profile.md) · [任务](TASKS.md)

## 发现与修复

核对 `examples/site` 的实际产物后确认以下缺口：首页书籍条目不显示副标题，文章条目不显示标签；分组名固定为英文 `Books`、`Articles`，不使用博客标题；作品页的作者、日期、标签与简介是四段无标注的 `p.tx-meta`，日期没有 `<time>`；配置规范明确拒绝 `book.date`；站点只能配置标题、简介和图片。

按用户确认的范围，书籍增加 `date` 与 `updated`，站点增加站长信息、外部链接与页脚。设计见 ADR 0031。

[最初的验收](../../../tests/m16/test_metadata.py)在未修改的编译器上有 4 项失败、11 项通过。失败项为首页展示、作品页与页脚、英文标签、独立书的日期与页脚；通过的 11 项是错误输入用例，原实现因未知字段同样拒绝，作为回归保护保留。原始输出保存在忽略文件 `red.log`。

## 实现

- 编译器解析 `[book]` 的两个日期、根清单的 `[profile]` 与 `[footer]`，统一校验日期格式、先后顺序、链接协议与空字段；独立书写 `[profile]` 报 E0002。头像与其他站点图片一样经路径与 SVG 检查后写入内容寻址资源。
- 渲染器的首页条目与作品页共用一组元数据输出；首页按语言和博客标题命名分组；站长信息位于首页简介之后；页脚在全部 v2 页面 `</main>` 之后输出。v1 输出与 golden 不变。页面缓存版本升至 9。
- `examples/site` 填写全部新字段并新增头像；`textbook` 和只填必填字段的文章覆盖省略情况。官网加上 MIT 许可页脚。

## 本机验证

| 命令 | 环境 | 结果 |
|---|---|---|
| `cargo fmt --all --check` | Windows | 通过 |
| `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | Windows | 通过 |
| `cargo test --workspace --locked --offline` | Windows | 59 项通过 |
| `python -m pytest tests -q --tb=short` | Windows | 61 项通过，含 15 项 M16 用例 |
| `pnpm test` | Windows Edge | 27 项通过 |

未在 Linux 上复验，未运行远端 CI，未部署 Pages，没有下载依赖或修改 golden。

## 范围与后续

文章没有更新日期；站点没有“关于”页，站长介绍只支持纯文本；页脚不支持链接或 Markdown。以上可视需要另立待办。下一阶段建议处理 03b 三语文档。
