# ADR 0005 — CSL 选型与 XML 安全修复

日期：2026-12-10。状态：采纳；补丁、两种 golden、XML roundtrip、namespace 回归均通过。

Hayagriva 0.10.1 的真实 BibTeX 输入通过 GB/T 7714-2015 numeric 与 APA author-date golden；重复中文引用保持同一条目，APA page locator 输出 8–10。GB/T 内置 numeric 样式未在文中输出 locator，不由应用强行拼接；样式适配必须保留 CSL 的决定。

OSV 查询发现 citationberg 0.7.0 → quick-xml 0.38.4 命中 RUSTSEC-2026-0194/0195（XML 属性二次复杂度和 namespace 分配无界）；修复版本 >=0.41.0。已查询 registry，citationberg 最新仍为 0.7.0，不能靠普通 cargo update 跨越 0.x 兼容边界。

决策：保留小范围 vendor 的 citationberg 0.7.0（原始许可证、NOTICE、版本来源），只将 quick-xml 约束升级到精确 0.42.0。补丁必须经过现有 CSL golden、真实 XML style roundtrip 与恶意 namespace regression；若不兼容则不采纳，改评估独立 citeproc。不得忽略公告或编辑 registry 全局缓存。

paste、unsafe-libyaml 停止维护属于 informational 公告；当前只使用 BibTeX 和内置样式，不开放 YAML 导入。可在原型中保留，发布前持续审查/替换。

来源：[XML CPU DoS](https://osv.dev/vulnerability/RUSTSEC-2026-0194)、[XML memory DoS](https://osv.dev/vulnerability/RUSTSEC-2026-0195)。审查结果保存在 dependencies.json，不将“无已知可利用漏洞”解读为安全保证。
