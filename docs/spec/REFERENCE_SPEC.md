# References & bibliography
全局 ID single namespace（所有结构、对象），文献 key 独立。ID ASCII lower-case regex ^[a-z][a-z0-9_-]*$；前缀推荐 thm-/def-/eq-/fig-/tbl-/part-/ch-/sec-（建议 `<前缀>-<主题>-<含义>`），不作类型推断依据；错前缀 W0203。auto- 保留。重复 E0202 同时报两个位置并附带基于所在节的改名建议 hint。ref target 可以前向或跨 Part，先收集后解析。URL 为目标页面相对当前页面的链接，IR 保存站点根相对路径，render 阶段计算 ../；不得把编号拼进 href。
引用默认 “定理 1.2.1”“公式 (1.1)”“图 1.1(a)”“第 1 章”；无编号用类型+标题，若无标题用 ID。format=number 只返回数字（未编号 E0205），text 优先替换显示文本，两参数互斥；refs 按输入顺序显示，各自可点，中文顿号连接。引用自循环允许，显式 depends_on 循环才警告。允许点击、悬浮预览与反链，预览净化、不递归嵌套预览、不执行 notebook。
```rust
fn collect_symbols(book: &BookIr) -> (SymbolTable, Vec<Diagnostic>);
fn resolve_refs(book: &BookIr, symbols: &SymbolTable) -> (Vec<ResolvedRef>, Vec<Diagnostic>);
```
E0201 不存在目标（最多 3 个编辑距离候选）；E0202 重复；E0204 of 指向非定理类；E0205 无编号；E0206 无效 ID；W0203 前缀不匹配。数学 TeX ref/label 不是第二套引用机制。
## 文献
bib sources 按配置顺序读取，主支持 BibTeX，CSL-JSON 在格式验证后加入，BibLaTeX 扩展字段后续。key 区分大小写；重复 key E0402，缺失 E0401。引用组 [@key, pp. 8-10; @key2]；locator 支持 p./pp./ch.，传给 CSL adapter，不拼接数字文本。引用按正文遍历顺序送 processor，重复 ID 返回同一文献实体；numeric/author-date 完全由 CSL 决定。CSL 文件本地读取，locale 同配置；建议 GB/T 7714 numeric、APA、IEEE 样例，版权和许可随包验证。
全书 scope：所有引用一次处理，默认 references.html；chapter scope：独立处理每章引用、默认 chapters/ch-x-references.html。显式 bibliography 块每 scope 最多一个，未引用条目默认不输出。书目锚点 bib-<safe key hash>，避免对象 ID 冲突。点击 citation 链到书目；图谱独立 bib:key 节点。禁联网获取 DOI；DOI/URL 仅外部链接。
测试：跨文件前向、重排、重复 key、同名 symbol/bib、混合 locator、chapter 独立计数、中文作者、HTML escape、反向链接。

## M7–M10 多作品出版

同一作品内 ID 唯一，跨作品使用 @ref(work::id)。限定 ID 不存在仍为 E0201。存在但未发布时保留目标编号和净化摘要、公式、出处与必要资源，说明不可跳转原因。使用可聚焦的无 href 元素，独立于搜索数据传递预览。

[使用示例](../manual/09-publication.md)

跨作品反链与单书反链共用源位置匹配。已发布的来源按引用所在段落生成富文本，图片相对接收页面定位，搜索摘要使用已解析的引用标签。未收录的来源不生成反链。跳转提示结束后清除临时标记，不移除 URL 锚点。

## M11　按章布局

正文目标统一指向 `chapters/<章 ID>.html`。节链接附加 `#<节 ID>`，正文对象附加自身锚点。章内引用可直接使用片段，跨章引用、反链、搜索、图谱和行内书目使用同一目标路径。跨作品引用保留作品前缀及选择发布规则。旧节路径不生成重定向。
# M29 内置语言数据

内置 CSL 语言数据解码失败时返回 E0002 并阻止发布。禁止使用不完整的语言集合继续生成引用。见 [ADR 0043](../adr/0043-csl-locales.md)。
