//! End-to-end integration, validation, security, and byte-determinism tests for `texel-engine` (M35).

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use texel_core::ir_v3::*;

static SEQ: AtomicU64 = AtomicU64::new(0);

fn temp_dir(name: &str) -> PathBuf {
    let n = SEQ.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("texel-m35-{name}-{}-{n}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn write(root: &Path, rel: &str, content: &str) {
    let path = root.join(rel);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("mkdir");
    }
    fs::write(path, content).expect("write file");
}

fn run_bin(args: &[&str], stdin_json: Option<&str>) -> Output {
    let bin = env!("CARGO_BIN_EXE_texel-engine");
    let mut cmd = Command::new(bin);
    cmd.args(args);
    if stdin_json.is_some() {
        cmd.stdin(Stdio::piped());
    }
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = cmd.spawn().expect("spawn texel-engine");
    if let Some(body) = stdin_json {
        child
            .stdin
            .as_mut()
            .expect("stdin")
            .write_all(body.as_bytes())
            .expect("write stdin");
    }
    child.wait_with_output().expect("wait texel-engine")
}

fn create_full_v2_site(root: &Path) {
    // Global BibTeX
    write(
        root,
        "references.bib",
        r#"@book{rudin1976,
  author = {Walter Rudin},
  title = {Principles of Mathematical Analysis},
  publisher = {McGraw-Hill},
  year = {1976}
}
"#,
    );

    // Book A: WITH Parts (`analysis`)
    write(
        root,
        "books/analysis/index.md",
        r#"---
title: 数学分析
subtitle: 实数、极限与微积分
author: 林知
date: 2026-09-01
updated: 2026-12-16
tags: [数学, 分析]
parts:
  - calculus
appendices:
  - appendix-notation.md
---

# 数学分析

这是一本带 Part 的数学分析讲义。
"#,
    );
    write(
        root,
        "books/analysis/calculus/index.md",
        r#"---
title: 微积分基础
chapters:
  - limits.md
---

# 微积分基础

本部分讨论极限与连续。
"#,
    );
    write(
        root,
        "books/analysis/calculus/assets/circle.svg",
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="60" height="60"><script>alert(1)</script><circle cx="30" cy="30" r="20"/></svg>"#,
    );
    write(
        root,
        "books/analysis/calculus/limits.md",
        r#"---
tags: [极限, 连续性]
---

# 极限与连续

本章先介绍基本定义，再展示表格与图示。

## 数列极限 {#sec-seq}

::: definition {#def-limit title="数列极限"}
称 $\lim_{n\to\infty} a_n = L$，参见 [@rudin1976, pp. 8-10]。
:::

![单位圆](assets/circle.svg){#fig-circle width="60%" align="center" caption="单位圆示意"}

## 函数连续 {#sec-cont}

::: table {#tbl-normal caption="具名表格示例"}
| 对象 | 说明 |
|---|---|
| $x^n$ | 幂函数 |
:::

::: table {#tbl-default caption="继承前端默认样式"}
| 函数 | 导数 |
|---|---|
| $\sin x$ | $\cos x$ |
:::
"#,
    );
    write(
        root,
        "books/analysis/appendix-notation.md",
        r#"---
title: 常用符号
---

# 常用符号

## 记号表

$\RR$ 表示实数集。
"#,
    );

    // Book B: WITHOUT Parts (`linear`) — flat chapters + dependency cycle warning test
    write(
        root,
        "books/linear/index.md",
        r#"---
title: 线性代数
author: 林知
tags: [线性代数]
chapters:
  - matrices.md
---

# 线性代数
"#,
    );
    write(
        root,
        "books/linear/matrices.md",
        r#"# 矩阵与谱定理

## 正交对角化 {#sec-spectral}

::: theorem {#thm-spectral title="谱定理" depends-on="def-sym"}
设 $A$ 为实对称矩阵，则存在正交矩阵 $Q$ 使 $A = Q \Lambda Q^T$。
:::

::: definition {#def-sym title="实对称矩阵" depends-on="thm-spectral"}
满足 $A^T = A$ 的实矩阵。
:::
"#,
    );

    // Blog post (`blogs/svd/index.md`) with cross-work ref + Callout + citation
    write(
        root,
        "blogs/svd/index.md",
        r#"---
title: 理解奇异值分解
date: 2026-12-12
updated: 2026-12-16
author: 林知
tags: [线性代数]
summary: 从谱定理出发理解 SVD。
---

# 理解奇异值分解

> [!tip]+ 阅读提示
> 本篇跨作品引用 @ref(linear::thm-spectral) 与 @ref(analysis::def-limit)。

## 矩阵分解 {#sec-svd}

由 @ref(linear::thm-spectral) 可得：

$$
A = U \Sigma V^T
$$ {#eq-svd}

进一步阅读 [@rudin1976]。
"#,
    );

    // About page (`about/index.md`)
    write(
        root,
        "about/index.md",
        r#"---
title: 关于本站
---

# 关于本站

这里整理我的笔记，见 @ref(linear::thm-spectral)。
"#,
    );
}

#[test]
fn compiles_full_v2_site_to_pure_deterministic_ir_v3_with_zero_html() {
    let root = temp_dir("full-site");
    create_full_v2_site(&root);

    let engine_cfg = serde_json::json!({
        "math": {
            "strict": true,
            "macros": { "RR": "\\mathbb{R}" }
        },
        "bibliography": {
            "sources": ["references.bib"],
            "style": "apa",
            "locale": "en-US",
            "scope": "book"
        },
        "graph": { "maxLocalNodes": 150 }
    })
    .to_string();

    let out1 = root.join(".texel/ir-1");
    let out2 = root.join(".texel/ir-2");

    let res1 = run_bin(
        &[
            "compile",
            "--project",
            root.to_str().unwrap(),
            "--out-ir",
            out1.to_str().unwrap(),
            "--config-stdin",
            "--json",
        ],
        Some(&engine_cfg),
    );
    assert_eq!(
        res1.status.code(),
        Some(0),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&res1.stdout),
        String::from_utf8_lossy(&res1.stderr)
    );

    let res2 = run_bin(
        &[
            "compile",
            "--project",
            root.to_str().unwrap(),
            "--out-ir",
            out2.to_str().unwrap(),
            "--config-stdin",
            "--json",
        ],
        Some(&engine_cfg),
    );
    assert_eq!(res2.status.code(), Some(0));

    // 1. Byte-level determinism across all 5 JSON artifacts.
    for fname in [
        "site-ir.json",
        "graph.json",
        "search.json",
        "diagnostics.json",
        "assets-manifest.json",
    ] {
        let b1 = fs::read(out1.join(fname)).expect(fname);
        let b2 = fs::read(out2.join(fname)).expect(fname);
        assert_eq!(b1, b2, "{fname} must be byte-deterministic");
    }

    let site_raw = fs::read_to_string(out1.join("site-ir.json")).unwrap();
    let graph_raw = fs::read_to_string(out1.join("graph.json")).unwrap();
    let search_raw = fs::read_to_string(out1.join("search.json")).unwrap();

    // 2. Zero `.html` paths and zero private absolute paths leaked into JSON!
    assert!(
        !site_raw.contains(".html"),
        "site-ir.json must not contain .html paths"
    );
    assert!(
        !graph_raw.contains(".html"),
        "graph.json must not contain .html paths"
    );
    assert!(
        !search_raw.contains(".html"),
        "search.json must not contain .html paths"
    );
    let root_str = root.to_string_lossy();
    assert!(
        !site_raw.contains(root_str.as_ref()),
        "no absolute host path in IR"
    );

    let site: SiteIrV3 = serde_json::from_str(&site_raw).unwrap();
    let graph: GraphV3 = serde_json::from_str(&graph_raw).unwrap();
    let search: SearchIndexV3 = serde_json::from_str(&search_raw).unwrap();
    let diags: DiagnosticsReportV3 =
        serde_json::from_str(&fs::read_to_string(out1.join("diagnostics.json")).unwrap()).unwrap();
    let assets: AssetsManifestV3 =
        serde_json::from_str(&fs::read_to_string(out1.join("assets-manifest.json")).unwrap())
            .unwrap();

    assert_eq!(site.schema_version, 3);
    assert_eq!(site.works.len(), 3); // analysis, linear, svd
    assert!(site.about.is_some());
    assert_eq!(
        site.about.as_ref().unwrap().title.as_deref(),
        Some("关于本站")
    );

    // 3. Check W0601 dependency cycle warning was emitted without blocking compile.
    assert!(
        diags
            .diagnostics
            .iter()
            .any(|d| d.code == "W0601" && d.key == "dependency_cycle"),
        "expected W0601 warning: {:?}",
        diags.diagnostics
    );

    // 4. Verify book WITH parts vs book WITHOUT parts + table style passthrough + SVG sanitization.
    let analysis = site
        .works
        .iter()
        .find_map(|w| match w {
            WorkIrV3::Book(b) if b.id == "analysis" => Some(b),
            _ => None,
        })
        .expect("analysis book");
    assert!(analysis.has_parts);
    assert_eq!(analysis.parts.len(), 1);
    assert!(analysis.chapters.is_empty());
    assert_eq!(analysis.appendices.len(), 1);
    assert_eq!(
        analysis.word_count,
        analysis.parts[0].chapters[0].word_count + analysis.appendices[0].word_count
    );
    assert_eq!(
        analysis.reading_minutes,
        analysis.parts[0].chapters[0].reading_minutes + analysis.appendices[0].reading_minutes
    );
    assert!(analysis.word_count > 0 && analysis.reading_minutes >= 2);
    assert_eq!(analysis.bibliography.len(), 1);
    // CSL bibliography entry has structured StyledSpanV3 (italic book title, zero raw HTML tags!).
    let bib_entry = &analysis.bibliography[0];
    assert!(bib_entry.spans.iter().any(|s| s.italic));
    assert!(bib_entry.spans.iter().all(|s| !s.text.contains("<i>")));

    let limits = &analysis.parts[0].chapters[0];
    assert_eq!(limits.title, "极限与连续");
    assert_eq!(limits.sections.len(), 2);
    // Check tables carry no visual style metadata (owned by themes)
    let sec_cont = &limits.sections[1];
    let mut found_normal = false;
    let mut found_default = false;
    for blk in &sec_cont.blocks {
        if let BlockIrV3::Table { meta, .. } = blk {
            assert!(
                !meta.attrs.contains_key("style"),
                "table IR must omit visual style attributes"
            );
            if meta.id.as_deref() == Some("tbl-normal") {
                found_normal = true;
            }
            if meta.id.as_deref() == Some("tbl-default") {
                found_default = true;
            }
        }
    }
    assert!(found_normal && found_default);

    // Check sanitized SVG asset in assets-manifest.json
    assert_eq!(assets.assets.len(), 1);
    let svg_entry = assets.assets.values().next().unwrap();
    assert_eq!(svg_entry.mime, "image/svg+xml");
    let svg_bytes = fs::read_to_string(out1.join(&svg_entry.path)).unwrap();
    assert!(
        !svg_bytes.contains("<script"),
        "SVG script must be stripped"
    );

    // 5. Verify book WITHOUT parts (`linear`)
    let linear = site
        .works
        .iter()
        .find_map(|w| match w {
            WorkIrV3::Book(b) if b.id == "linear" => Some(b),
            _ => None,
        })
        .expect("linear book");
    assert!(!linear.has_parts);
    assert!(linear.parts.is_empty());
    assert_eq!(linear.chapters.len(), 1);
    assert_eq!(linear.chapters[0].title, "矩阵与谱定理");
    assert_eq!(linear.word_count, linear.chapters[0].word_count);
    assert_eq!(linear.reading_minutes, linear.chapters[0].reading_minutes);

    // 6. Verify cross-work backlinks & graph degrees on `linear::thm-spectral`
    let bl = site
        .backlinks
        .get("linear::thm-spectral")
        .expect("backlinks for thm-spectral");
    assert!(bl.iter().any(|b| b.work_id == "svd"));
    assert!(bl.iter().any(|b| b.work_id == "about"));

    assert_eq!(graph.max_local_nodes, 150);
    let spectral_node = graph
        .nodes
        .iter()
        .find(|n| n.id == "linear::thm-spectral")
        .expect("spectral node");
    assert!(spectral_node.in_degree >= 1);
    assert!(!search.items.is_empty());

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn rejects_title_mismatch_parts_chapters_conflict_include_and_preserves_previous_ir() {
    let root = temp_dir("errors");
    create_full_v2_site(&root);
    let out = root.join(".texel/ir");

    // First build a valid IR so we can verify failed builds never overwrite it.
    let cfg = serde_json::json!({
        "math": { "strict": true, "macros": { "RR": "\\mathbb{R}" } },
        "bibliography": { "sources": ["references.bib"], "style": "apa" }
    })
    .to_string();
    let ok = run_bin(
        &[
            "compile",
            "--project",
            root.to_str().unwrap(),
            "--out-ir",
            out.to_str().unwrap(),
            "--config-stdin",
        ],
        Some(&cfg),
    );
    assert_eq!(ok.status.code(), Some(0));
    let original_ir = fs::read(out.join("site-ir.json")).unwrap();

    // Case 1: Blog H1 != Frontmatter title -> exit 1, E0105, key = title_mismatch, with related span!
    write(
        &root,
        "blogs/svd/index.md",
        "---\ntitle: 正确标题\n---\n\n# 错误标题\n\n正文。\n",
    );
    let r1 = run_bin(
        &[
            "compile",
            "--project",
            root.to_str().unwrap(),
            "--out-ir",
            out.to_str().unwrap(),
            "--config-stdin",
            "--json",
        ],
        Some(&cfg),
    );
    assert_eq!(r1.status.code(), Some(1));
    let v1: serde_json::Value = serde_json::from_slice(&r1.stdout).unwrap();
    let d1 = &v1["diagnostics"][0];
    assert_eq!(d1["code"], "E0105");
    assert_eq!(d1["key"], "title_mismatch");
    assert_eq!(d1["primary"]["position"]["line"], 5);
    assert_eq!(d1["related"][0]["location"]["position"]["line"], 2);
    // Previous IR preserved intact!
    assert_eq!(fs::read(out.join("site-ir.json")).unwrap(), original_ir);

    // Case 2: Book declaring BOTH `parts` and `chapters` -> exit 2, E0002, parts_chapters_conflict
    let root2 = temp_dir("conflict");
    write(
        &root2,
        "books/bad/index.md",
        "---\ntitle: 冲突书\nparts: [p1]\nchapters: [c1.md]\n---\n",
    );
    let r2 = run_bin(
        &["check", "--project", root2.to_str().unwrap(), "--json"],
        None,
    );
    assert_eq!(r2.status.code(), Some(2));
    let v2: serde_json::Value = serde_json::from_slice(&r2.stdout).unwrap();
    assert_eq!(v2["diagnostics"][0]["code"], "E0002");
    assert_eq!(v2["diagnostics"][0]["key"], "parts_chapters_conflict");

    // Case 3: Chapter optional frontmatter title mismatch + `\include` rejected + typo suggestion
    let root3 = temp_dir("chapter-err");
    write(
        &root3,
        "books/b/index.md",
        "---\ntitle: 书\ntitel: Typo\nchapters: [ch1.md]\n---\n",
    );
    write(
        &root3,
        "books/b/ch1.md",
        "---\ntitle: 声明章名\n---\n\n# 实际章名\n\n\\include{sec.md}\n",
    );
    let r3 = run_bin(
        &["check", "--project", root3.to_str().unwrap(), "--json"],
        None,
    );
    assert_eq!(r3.status.code(), Some(2));
    let v3: serde_json::Value = serde_json::from_slice(&r3.stdout).unwrap();
    let ds = v3["diagnostics"].as_array().unwrap();
    assert!(
        ds.iter()
            .any(|d| d["key"] == "unknown_frontmatter_key" && d["params"]["suggestion"] == "title")
    );
    assert!(
        ds.iter()
            .any(|d| d["key"] == "title_mismatch" && d["code"] == "E0105")
    );
    assert!(
        ds.iter()
            .any(|d| d["key"] == "include_removed_in_v2" && d["code"] == "E0106")
    );

    // Case 4: Both about/index.md and about.md -> duplicate_about_source
    let root4 = temp_dir("dup-about");
    write(&root4, "about.md", "# About\n");
    write(&root4, "about/index.md", "# About\n");
    let r4 = run_bin(
        &["check", "--project", root4.to_str().unwrap(), "--json"],
        None,
    );
    assert_eq!(r4.status.code(), Some(2));
    let v4: serde_json::Value = serde_json::from_slice(&r4.stdout).unwrap();
    assert_eq!(v4["diagnostics"][0]["key"], "duplicate_about_source");

    // Case 5: Output dir overlapping source dir -> E0003
    let r5 = run_bin(
        &[
            "compile",
            "--project",
            root.to_str().unwrap(),
            "--out-ir",
            root.join("books").to_str().unwrap(),
            "--json",
        ],
        None,
    );
    assert_eq!(r5.status.code(), Some(2));
    let v5: serde_json::Value = serde_json::from_slice(&r5.stdout).unwrap();
    assert_eq!(v5["diagnostics"][0]["key"], "output_overlaps_source");

    let _ = fs::remove_dir_all(&root);
    let _ = fs::remove_dir_all(&root2);
    let _ = fs::remove_dir_all(&root3);
    let _ = fs::remove_dir_all(&root4);
}

#[test]
fn supports_notebook_chapter_with_sanitized_outputs_and_format_subcommand() {
    let root = temp_dir("nb-and-format");
    write(
        &root,
        "books/lab/index.md",
        "---\ntitle: 实验手册\nchapters:\n  - numeric.ipynb\n---\n",
    );
    write(
        &root,
        "books/lab/numeric.ipynb",
        r##"{
  "nbformat": 4,
  "nbformat_minor": 5,
  "metadata": {},
  "cells": [
    {
      "cell_type": "markdown",
      "id": "c1",
      "metadata": {},
      "source": ["# 数值实验\n\n## 差分测试\n\n演示Notebook与中文排版。"]
    },
    {
      "cell_type": "code",
      "id": "c2",
      "metadata": {},
      "execution_count": 1,
      "source": ["print(1 + 2)"],
      "outputs": [
        { "output_type": "stream", "name": "stdout", "text": ["3\n"] }
      ]
    }
  ]
}"##,
    );
    write(
        &root,
        "blogs/fmt/index.md",
        "---\ntitle: 排版测试\n---\n\n# 排版测试\n\n中文English混排。\n",
    );

    let out = root.join(".texel/ir");
    let res = run_bin(
        &[
            "compile",
            "--project",
            root.to_str().unwrap(),
            "--out-ir",
            out.to_str().unwrap(),
        ],
        None,
    );
    assert_eq!(
        res.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&res.stderr)
    );
    let site: SiteIrV3 =
        serde_json::from_str(&fs::read_to_string(out.join("site-ir.json")).unwrap()).unwrap();
    let lab = site
        .works
        .iter()
        .find_map(|w| match w {
            WorkIrV3::Book(b) if b.id == "lab" => Some(b),
            _ => None,
        })
        .expect("lab book");
    assert_eq!(lab.chapters[0].title, "数值实验");
    assert_eq!(lab.chapters[0].source_kind, SourceKindV3::Notebook);
    assert_eq!(lab.chapters[0].sections[0].title, "差分测试");

    // Verify `format --check` detects unspaced CJK/English and `--write` fixes it.
    let chk = run_bin(
        &[
            "format",
            "--project",
            root.to_str().unwrap(),
            "--file",
            "blogs/fmt/index.md",
            "--check",
        ],
        None,
    );
    assert_eq!(chk.status.code(), Some(1));

    let wr = run_bin(
        &[
            "format",
            "--project",
            root.to_str().unwrap(),
            "--file",
            "blogs/fmt/index.md",
            "--write",
        ],
        None,
    );
    assert_eq!(wr.status.code(), Some(0));
    let formatted = fs::read_to_string(root.join("blogs/fmt/index.md")).unwrap();
    assert!(formatted.contains("中文 English 混排。"));

    let _ = fs::remove_dir_all(&root);
}
