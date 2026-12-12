# Numbering
编号是展示属性，不充当 ID。按 book.toml 顺序及块深度优先前序遍历；章节全书连续，Part 罗马数字（1→I），Section chapter.section，H2–H6 逐级添加数字。章节切换重置 section；section 切换重置 theorem counter；subsection 不重置 theorem，避免冲突。
| counter | scope | format | members |
|---|---|---|---|
| theorem | section | {chapter}.{section}.{n} | definition theorem lemma corollary proposition axiom conjecture property identity |
| equation | chapter | {chapter}.{n} | display math |
| figure | chapter | {chapter}.{n} | figure/figure-group |
| table | chapter | {chapter}.{n} | table |
| example | section | {chapter}.{section}.{n} | example counterexample |
| exercise | section | {chapter}.{section}.{n} | exercise |
| algorithm | chapter | {chapter}.{n} | algorithm |
proof/solution/remark/assumption/notation 默认不编号；用户启用时必须注册 counter。所有未编号对象不消耗计数；未编号 group 子图也无编号，不消耗全局 counter。子图序号 a..z, aa..az（Excel 字母式小写），继承组号，如 2.3(a)，不独立递增 figure。
配置 counter scope=book|part|chapter|section，format 占位符仅 n/part/chapter/section，所有格式都必须包含 `{n}`。part、chapter 分别还需 `{part}`、`{chapter}`，section 还需同时包含 `{chapter}` 与 `{section}`。遗漏、未知占位符或重复成员报 E0301。参见[公式示例](../manual/02-project.md#公式编号实测)。chapter mode global 固定 v1；Part display roman 或 arabic。
算法：进入结构记录上下文→递增所属 scope 路径计数→格式化→写 numbers→更新显式 Symbol。图组整体先分配再处理子图；证明内公式正常编号。方程括号由引用和 HTML renderer 添加，number 本身为 1.1。
示例：chapter1 sec1 定义 1.1.1、定理 1.1.2；sec2 定理 1.2.1、公式 1.1、图组 1.1、子图 1.1(a)、普通图 1.2；chapter2 公式 2.1。重排 section 后编号随遍历变而 ID、链接路径保持稳定。
检查：插入匿名定理会改变后续号；numbered=false 不占位；多 counter 同标签碰撞报错；跨文档并行结果应等同串行。

## M7–M10 多作品出版

v2 每作品独立计数。无 Part 时章节从 1 连续编号。文章各计数器从 1 开始，无合成章节前缀。附录按 A…Z、AA…编号，内部计数为 A.1 等。选择集不改变编号。

[使用示例](../manual/09-publication.md)

## M11　按章布局

章和节都按父项的声明顺序编号。清单取数组顺序，Markdown 取引入指令或顶层 H2 的出现顺序。首节为 1，节内 H3–H6 逐级附加数字。导言本身无节号，导言内按节计数的对象使用节上下文 0，章级计数器跨导言与各节连续。
