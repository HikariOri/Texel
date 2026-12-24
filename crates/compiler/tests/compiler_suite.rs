use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use texel_compiler::engine_v2::{EngineCompileRequest, run_engine};
use texel_compiler::{format_markdown, trust_notebook};
use texel_core::ir_v3::{BlockIrV3, EngineConfig, WorkIrV3};
use texel_core::{Severity, SourceFile};

static DIR_SEQ: AtomicU64 = AtomicU64::new(0);

struct TempV2Project(PathBuf);

impl TempV2Project {
    fn new(tag: &str) -> Self {
        let seq = DIR_SEQ.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("texel-v2-{tag}-{}-{seq}", std::process::id()));
        if dir.exists() {
            let _ = fs::remove_dir_all(&dir);
        }
        fs::create_dir_all(dir.join("books/demo")).unwrap();
        fs::create_dir_all(dir.join("blogs/welcome")).unwrap();
        Self(dir)
    }
    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempV2Project {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn v2_compiler_emits_pure_ir_v3_with_warnings_and_rejects_table_style_attr() {
    let proj = TempV2Project::new("pure-ir");
    fs::write(
        proj.path().join("books/demo/index.md"),
        "---\ntitle: Demo Book\nchapters:\n  - ch01.md\n---\n\nBook intro.\n",
    )
    .unwrap();
    fs::write(
        proj.path().join("books/demo/ch01.md"),
        "# Chapter One\n\n## Basics\n\n::: theorem {#def-wrong-prefix title=\"Prefix Warn\"}\nTriggers W0203 without blocking.\n:::\n\n::: table {#tab-sample caption=\"Sample table\"}\n| A | B |\n|---|---|\n| 1 | 2 |\n:::\n",
    )
    .unwrap();
    fs::write(
        proj.path().join("blogs/welcome/index.md"),
        "---\ntitle: Welcome\ndate: 2026-12-17\n---\n\n# Welcome\n\nSee @ref(demo::def-wrong-prefix).\n",
    )
    .unwrap();

    let out_ir = proj.path().join(".texel/ir");
    let report = run_engine(&EngineCompileRequest {
        project_root: proj.path().to_path_buf(),
        out_ir: Some(out_ir.clone()),
        config: EngineConfig::default(),
        execute: false,
        no_cache: true,
        jobs: None,
    });
    assert!(report.ok, "{:?}", report.diagnostics);
    assert!(
        report
            .diagnostics
            .diagnostics
            .iter()
            .any(|d| d.severity == Severity::Warning && d.code == "W0203"),
        "expected W0203 warning for mismatched ID prefix"
    );

    let site_ir = report.site_ir.expect("site_ir");
    let book = site_ir
        .works
        .iter()
        .find_map(|w| match w {
            WorkIrV3::Book(b) => Some(b),
            _ => None,
        })
        .expect("book work");
    let has_table_without_style = book.chapters[0].sections.iter().any(|s| {
        s.blocks.iter().any(|b| match b {
            BlockIrV3::Table { meta, .. } => {
                meta.id.as_deref() == Some("tab-sample") && !meta.attrs.contains_key("style")
            }
            _ => false,
        })
    });
    assert!(
        has_table_without_style,
        "table IR must not carry visual style attributes"
    );
    assert!(out_ir.join("site-ir.json").exists());
    assert!(out_ir.join("graph.json").exists());
    assert!(out_ir.join("search.json").exists());

    // Visual table style attributes are rejected by the Rust engine.
    fs::write(
        proj.path().join("books/demo/ch01.md"),
        "# Chapter One\n\n## Basics\n\n::: table {#tab-sample style=\"normal\" caption=\"Bad\"}\n| A | B |\n|---|---|\n| 1 | 2 |\n:::\n",
    )
    .unwrap();
    let bad = run_engine(&EngineCompileRequest {
        project_root: proj.path().to_path_buf(),
        out_ir: None,
        config: EngineConfig::default(),
        execute: false,
        no_cache: true,
        jobs: None,
    });
    assert!(!bad.ok, "::: table {{style=...}} must be rejected");
}

#[test]
fn v2_compiler_rejects_blog_title_mismatch_and_legacy_include() {
    let proj = TempV2Project::new("errors");
    fs::write(
        proj.path().join("books/demo/index.md"),
        "---\ntitle: Demo\nchapters:\n  - ch01.md\n---\n",
    )
    .unwrap();
    fs::write(
        proj.path().join("books/demo/ch01.md"),
        "# Ch 1\n\n\\include{old.md}\n",
    )
    .unwrap();
    fs::write(
        proj.path().join("blogs/welcome/index.md"),
        "---\ntitle: Frontmatter Title\ndate: 2026-12-17\n---\n\n# Different Heading\n",
    )
    .unwrap();

    let report = run_engine(&EngineCompileRequest {
        project_root: proj.path().to_path_buf(),
        out_ir: None,
        config: EngineConfig::default(),
        execute: false,
        no_cache: true,
        jobs: None,
    });
    assert!(!report.ok);
    let codes: Vec<&str> = report
        .diagnostics
        .diagnostics
        .iter()
        .map(|d| d.code.as_str())
        .collect();
    assert!(codes.contains(&"E0105"), "expected E0105, got {codes:?}");
    assert!(codes.contains(&"E0106"), "expected E0106, got {codes:?}");
}

#[test]
fn format_markdown_and_trust_notebook_work_without_texel_toml() {
    let src = SourceFile::new("demo.md", "中文English混合$x+1$内容。\n".into());
    let formatted = format_markdown(&src, None).expect("format_markdown");
    assert!(formatted.contains("中文 English 混合"));

    let proj = TempV2Project::new("trust");
    let nb_path = proj.path().join("books/demo/nb.ipynb");
    fs::write(
        &nb_path,
        r##"{"cells":[{"cell_type":"markdown","metadata":{},"source":["# NB"]},{"cell_type":"code","execution_count":null,"metadata":{},"outputs":[],"source":["print(1)"]}],"metadata":{},"nbformat":4,"nbformat_minor":5}"##,
    )
    .unwrap();
    trust_notebook(proj.path(), "books/demo/nb.ipynb").expect("trust_notebook without texel.toml");
    assert!(proj.path().join(".texel/trust.json").exists());
}
