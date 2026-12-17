# M41 验收报告：全前端三语适配（zh-CN / en / ja）与作品级语言配置

- **状态**：Passed ✓
- **关联 ADR**：[ADR 0051](../../adr/0051-v2-trilingual-i18n-and-work-locale.md)
- **关联规划**：[PLAN.md](PLAN.md)

## 1. 交付内容

1. **规范与 ADR**：
   - 新增 [ADR 0051](../../adr/0051-v2-trilingual-i18n-and-work-locale.md)，明确「全前端三语 i18n + 两级语言配置（全局默认 + 单书/单篇博客 `lang` 覆写）+ 严禁书内多语混排」。
   - 更新 [CONFIG_SPEC.md](../../spec/CONFIG_SPEC.md) 与 [IR_SPEC.md](../../spec/IR_SPEC.md)。
2. **Rust 纯数据引擎（零 UI i18n）**：
   - `crates/core/src/ir_v3.rs`：`WorkMetaV3` 新增可选透传字段 `lang: Option<String>`。
   - `crates/compiler/src/engine_v2.rs`：
     - 书籍（`books/<slug>/index.md`）与博客（`blogs/<slug>/index.md`）允许可选 `lang` 并校验合法 BCP-47 格式；
     - Hayagriva CSL 参考文献按 `work.meta.lang ?? config.bibliography.locale` 自动匹配作品语言；
     - Part（`books/<slug>/<part>/index.md`）与单章（`*.md`）若声明 `lang` 或 `locale`，直接报结构化错误 `E0002`（`intra_book_lang_forbidden`），阻断单书内多语混排。
3. **Node.js SSG 与客户端交互岛三语全量适配**：
   - `packages/texel/src/i18n.ts`：补全 `zh-CN` / `en` / `ja` 三语结构化前缀模板（`第 {n} 部分 / Part {n} / 第 {n} 部`、`第 {n} 章 / Chapter {n} / 第 {n} 章`、`附录 {n} / Appendix {n} / 付録 {n}`、`第 {n} 节 / Section {n} / 第 {n} 節`）、文章阅读时间与字数格式化、知识图谱工具栏与全部 `aria-label`、以及新增诊断码三语译文。
   - `packages/texel/src/ssg/build.ts` & `pages.tsx`：按作品创建独立 `I18nContext` 渲染整本书（书首页、Part、全部章节/附录、参考文献）与单篇博客的 `<html lang>` 及全部前端文案；同步修复了嵌套章页在 `<SearchPalette />` 富文本预览中加载嵌入视频（`<video src/poster>`）的相对路径解析。
   - `packages/texel/client/src/`：`lib/i18n.ts`、`SearchPalette.tsx`、`entries/graph.ts` 全部升级为基于 `<html lang>` 的完整 `zh` / `en` / `ja` 三语（含节点类型与关系名三语字典）。
4. **官网三语指南实装**：
   - `site/books/guide/index.md`（`lang: zh-CN`）、`site/books/guide-en/index.md`（`lang: en`）、`site/books/guide-ja/index.md`（`lang: ja`），同一站点原生混排三语书籍，各书内部语言完全一致。

## 2. 真实测试与验证结果

| 验证项 | 命令 | 结果 |
| --- | --- | --- |
| Rust 格式检查 | `cargo fmt --all --check` | 通过 |
| Rust Clippy | `cargo clippy --workspace --all-targets --locked -- -D warnings` | 通过（0 警告） |
| Rust 公开 API 文档 | `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked` | 通过（0 警告） |
| Rust 全量单元/集成/文档测试 | `cargo test --workspace --locked` | 49/49 通过（含 M41 新增 3 项作品 `lang` 与书内禁混排测试） |
| Node TypeScript & 客户端打包 | `tsc -p packages/texel/tsconfig.json`、`tsc -p packages/texel/client/tsconfig.json --noEmit`、`node packages/texel/scripts/build-client.mjs` | 通过（0 错误） |
| Node 集成测试（M36–M38） | `node --test packages/texel/dist-test/*.test.js` | 10/10 通过 |
| Python M41 三语集成测试 | `python -m unittest discover -s tests/m41 -v` | 3/3 通过 |
| Python M39 迁移与官网同步校验 | `python -m unittest discover -s tests/m39 -v` & `python scripts/sync_site_demo.py --check` | 5/5 通过 & 同步一致 |
| Playwright 真实浏览器离线 E2E | `node node_modules/@playwright/test/cli.js test`（M37–M41） | **8/8 通过**（0 外部请求，0 404，0 控制台错误） |
