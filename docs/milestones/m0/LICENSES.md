# M0 依赖审查

审查范围：Cargo.lock、pnpm-lock.yaml、Python requirements.lock。机器清单见 dependencies.json（按 ecosystem/name/version 排序，不包含私有路径）。安全公告查询需要显式 `scripts/audit.py --online`，普通测试不联网。

主要依赖及资产：

| 项目 | 声明许可 | 处置 |
|---|---|---|
| pulldown-cmark、Hayagriva、citationberg | MIT / Apache-2.0 | 保留上游 notices；citationberg 本地补丁连同原许可证入库 |
| Hayagriva archive CSL styles/locales | CC BY-SA 3.0 | 不误记为 MIT；将上游 NOTICE 保留在本报告目录，M3 打包必须同时包含署名及许可 |
| KaTeX、Cytoscape.js | MIT | M3/M5 资源打包保留许可证 |
| MathJax、新计算机现代字体包 | Apache-2.0（包声明） | 本地资源包及 notices 随产物分发时复核 |
| Playwright | Apache-2.0 | 测试工具；浏览器二进制另外遵循浏览器许可 |
| nbclient/nbformat/ipykernel/jupyter_client | BSD 系列 | 作为外部 Python 环境依赖，锁定并保留 notices |

原型未发行安装包；本清单不等于最终发行 SBOM。项目第一方代码与文档采用根目录 [MIT 许可证](../../../LICENSE)；第三方依赖、vendor 内容及资产继续遵循各自原有许可证与 NOTICE。

安全审查实测：原始 quick-xml 0.38.4 命中 RUSTSEC-2026-0194/0195。升级到 0.42.0 后 namespace 回归从失败转为通过，两个 CSL golden 无需改动。保留 paste / unsafe-libyaml 两项停止维护告警，见 ADR 0005；不将它们隐瞒为“零告警”。pnpm audit 本次返回 0 漏洞。
