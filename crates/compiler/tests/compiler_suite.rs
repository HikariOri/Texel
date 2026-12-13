use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use texel_compiler::*;
use texel_core::Severity;
use texel_render_html::HtmlBackend;

static DIR_SEQ: AtomicU64 = AtomicU64::new(0);

struct TempProject(PathBuf);

impl TempProject {
    fn new(tag: &str) -> Self {
        let seq = DIR_SEQ.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("texel-m1-{tag}-{}-{seq}", std::process::id()));
        if dir.exists() {
            let _ = fs::remove_dir_all(&dir);
        }
        init_project(&dir).expect("init_project");
        Self(dir)
    }
    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempProject {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn build(dir: &Path, mode: BuildMode) -> BuildReport {
    Compiler::run(&BuildRequest::simple(dir.to_path_buf(), mode), &HtmlBackend)
}

#[test]
fn golden_t02_nested_ir_and_html_match_exactly() {
    let proj = TempProject::new("golden-t02");
    fs::write(
        proj.path().join("notes/intro.md"),
        include_bytes!("../../../tests/m1/fixtures/nested.md"),
    )
    .unwrap();
    let report = build(proj.path(), BuildMode::Build);
    assert_eq!(report.status, BuildStatus::Ok, "{:?}", report.diagnostics);
    assert!(report.diagnostics.is_empty(), "{:?}", report.diagnostics);

    let ir = fs::read_to_string(proj.path().join("dist/html/ir.json")).unwrap();
    let html = fs::read_to_string(proj.path().join("dist/html/pages/sec-intro.html")).unwrap();
    assert_eq!(ir, include_str!("golden/t02_nested.ir.golden"));
    assert_eq!(html, include_str!("golden/t02_nested.html.golden"));
}

#[test]
fn prefix_mismatch_warns_w0203_and_unregistered_numbered_remark_is_e0301() {
    let proj = TempProject::new("m2-rules");
    fs::write(
        proj.path().join("notes/intro.md"),
        "# 入门\n\n::: theorem {#def-wrong-prefix}\n前缀告警但不阻断。\n:::\n",
    )
    .unwrap();
    let ok = build(proj.path(), BuildMode::Build);
    assert_eq!(ok.status, BuildStatus::Ok, "{:?}", ok.diagnostics);
    assert!(
        ok.diagnostics
            .iter()
            .any(|d| d.code == "W0203" && d.severity == Severity::Warning)
    );

    // Enabling numbered=true on remark without registering a counter must error E0301.
    fs::write(
        proj.path().join("notes/intro.md"),
        "# 入门\n\n::: remark {#rem-1 numbered=true}\n未注册计数器。\n:::\n",
    )
    .unwrap();
    let bad = build(proj.path(), BuildMode::Check);
    assert_eq!(bad.status, BuildStatus::Failed);
    assert!(bad.diagnostics.iter().any(|d| d.code == "E0301"));
}

#[test]
fn proof_internal_equation_is_numbered_and_custom_remark_counter_works() {
    let proj = TempProject::new("m2-proof-eq");
    fs::write(
        proj.path().join("texel.toml"),
        "schema_version = 1\n[project]\ntitle = \"A\"\n[numbering]\npart = \"arabic\"\n[numbering.counters.remark]\nscope = \"section\"\nformat = \"{chapter}.{section}.{n}\"\nmembers = [\"remark\"]\n",
    )
    .unwrap();
    fs::write(
        proj.path().join("notes/intro.md"),
        "# 入门\n\n:::: theorem {#thm-1}\n主定理。\n\n::: proof {of=\"thm-1\"}\n$$\nx = 1\n$$ {#eq-in-proof}\n:::\n::::\n\n::: remark {#rem-1 numbered=true}\n有编号注。\n:::\n",
    )
    .unwrap();
    let report = build(proj.path(), BuildMode::Build);
    assert_eq!(report.status, BuildStatus::Ok, "{:?}", report.diagnostics);
    let resolved = report.resolved.expect("resolved book");
    assert_eq!(resolved.symbols["part-main"].number.as_deref(), Some("1"));
    assert_eq!(
        resolved.symbols["eq-in-proof"].number.as_deref(),
        Some("1.1")
    );
    assert_eq!(resolved.symbols["rem-1"].number.as_deref(), Some("1.1.1"));
}

#[test]
fn chapter_scope_and_explicit_bibliography_and_table_figure_errors() {
    let proj = TempProject::new("m3-bib-scope");
    let bib = include_str!("../../../tests/fixtures/csl/references.bib");
    fs::write(proj.path().join("references.bib"), bib).unwrap();
    fs::write(
        proj.path().join("texel.toml"),
        "schema_version = 1\n[project]\ntitle = \"A\"\n[bibliography]\nsources = [\"references.bib\"]\nscope = \"chapter\"\n",
    )
    .unwrap();
    fs::write(
        proj.path().join("notes/intro.md"),
        "# 入门\n\n参见 [@zh]。\n",
    )
    .unwrap();
    let ch_report = build(proj.path(), BuildMode::Build);
    assert_eq!(
        ch_report.status,
        BuildStatus::Ok,
        "{:?}",
        ch_report.diagnostics
    );
    assert!(
        proj.path()
            .join("dist/html/chapters/ch-intro-references.html")
            .exists()
    );

    // Explicit `::: bibliography` renders inline inside section page.
    fs::write(
        proj.path().join("notes/intro.md"),
        "# 入门\n\n参见 [@zh]。\n\n::: bibliography\n:::\n",
    )
    .unwrap();
    let inline_report = build(proj.path(), BuildMode::Build);
    assert_eq!(
        inline_report.status,
        BuildStatus::Ok,
        "{:?}",
        inline_report.diagnostics
    );
    let page = fs::read_to_string(proj.path().join("dist/html/pages/sec-intro.html")).unwrap();
    assert!(page.contains("class=\"tx-bibliography\""));
    assert!(page.contains("张三"));

    // Duplicate explicit `::: bibliography` in same scope -> E0103.
    fs::write(
        proj.path().join("notes/intro.md"),
        "# 入门\n\n参见 [@zh]。\n\n::: bibliography\n:::\n\n::: bibliography\n:::\n",
    )
    .unwrap();
    let dup_bib = build(proj.path(), BuildMode::Check);
    assert_eq!(dup_bib.status, BuildStatus::Failed);
    assert!(dup_bib.diagnostics.iter().any(|d| d.code == "E0103"));

    // Named table with extra prose -> E0103; figure-group with columns + layout -> E0701.
    fs::write(
        proj.path().join("notes/intro.md"),
        "# 入门\n\n::: table {#tbl-x}\n多余段落\n\n| A | B |\n|---|---|\n| 1 | 2 |\n:::\n\n::: figure-group {columns=\"2\" layout=\"2\"}\n:::\n",
    )
    .unwrap();
    let bad = build(proj.path(), BuildMode::Check);
    assert_eq!(bad.status, BuildStatus::Failed);
    let codes: Vec<&str> = bad.diagnostics.iter().map(|d| d.code.as_str()).collect();
    assert!(codes.contains(&"E0103"), "{codes:?}");
    assert!(codes.contains(&"E0701"), "{codes:?}");
}

#[test]
fn heading_mismatch_and_skip_report_e0105() {
    let proj = TempProject::new("heading");
    fs::write(
        proj.path().join("notes/intro.md"),
        "# 错误标题\n\n### 跳级\n",
    )
    .unwrap();
    let report = build(proj.path(), BuildMode::Check);
    assert_eq!(report.status, BuildStatus::Failed);
    let e0105_count = report
        .diagnostics
        .iter()
        .filter(|d| d.code == "E0105")
        .count();
    assert_eq!(e0105_count, 2, "{:?}", report.diagnostics);
}

#[test]
fn duplicate_ids_across_document_and_book_report_e0202_with_related_span() {
    let proj = TempProject::new("dup-id");
    fs::write(
        proj.path().join("notes/intro.md"),
        "::: theorem {#thm-x}\na\n:::\n\n::: lemma {#thm-x}\nb\n:::\n\n::: definition {#sec-intro}\nc\n:::\n",
    )
    .unwrap();
    let report = build(proj.path(), BuildMode::Check);
    assert_eq!(report.status, BuildStatus::Failed);
    let dupes: Vec<_> = report
        .diagnostics
        .iter()
        .filter(|d| d.code == "E0202")
        .collect();
    assert_eq!(dupes.len(), 2, "{:?}", report.diagnostics);
    assert!(dupes.iter().all(|d| d.related.len() == 1));
    for (diag, suggested) in dupes.iter().zip(["`thm-intro-x`", "`sec-intro-intro`"]) {
        let hint = diag.hint.as_deref().unwrap();
        assert!(
            hint.contains(suggested) && hint.contains(&diag.related[0].source),
            "{hint}"
        );
    }
}

#[test]
fn output_overlapping_source_or_config_is_rejected_with_e0002() {
    let proj = TempProject::new("overlap");
    fs::write(
        proj.path().join("texel.toml"),
        "schema_version = 1\n[project]\ntitle = \"A\"\noutput = \"notes\"\n",
    )
    .unwrap();
    let report = build(proj.path(), BuildMode::Build);
    assert_eq!(report.status, BuildStatus::Failed);
    assert!(report.is_config_error);
    assert_eq!(report.diagnostics[0].code, "E0002");
}

#[test]
fn blocks_javascript_links_and_raw_html_in_output() {
    let proj = TempProject::new("xss");
    fs::write(
        proj.path().join("notes/intro.md"),
        "# 入门\n\n[click](javascript:alert(1)) <img src=x onerror=alert(1)>\n",
    )
    .unwrap();
    let report = build(proj.path(), BuildMode::Build);
    assert_eq!(report.status, BuildStatus::Ok, "{:?}", report.diagnostics);
    let html = fs::read_to_string(proj.path().join("dist/html/pages/sec-intro.html")).unwrap();
    assert!(!html.contains("javascript:alert(1)"));
    assert!(html.contains("data-blocked-scheme=\"true\""));
    assert!(!html.contains("<img src=x"));
    assert!(html.contains("&lt;img src=x onerror=alert(1)&gt;"));
}

#[test]
fn rejects_symlink_or_junction_in_input_and_output_paths() {
    let proj = TempProject::new("reparse");
    let outside = std::env::temp_dir().join(format!("texel-m1-outside-{}", std::process::id()));
    let _ = fs::remove_dir_all(&outside);
    fs::create_dir_all(&outside).unwrap();
    fs::write(outside.join("intro.md"), "# 入门\n\nsecret\n").unwrap();

    // Replace `notes` directory with a symlink (Unix) or NTFS junction (Windows).
    let notes_dir = proj.path().join("notes");
    fs::remove_dir_all(&notes_dir).unwrap();

    let created = {
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(&outside, &notes_dir).is_ok()
        }
        #[cfg(windows)]
        {
            std::process::Command::new("cmd")
                .args(["/C", "mklink", "/J"])
                .arg(&notes_dir)
                .arg(&outside)
                .output()
                .map(|o| o.status.success())
                .unwrap_or(false)
        }
    };
    assert!(created, "must create symlink/junction for security test");

    let report = build(proj.path(), BuildMode::Check);
    assert_eq!(report.status, BuildStatus::Failed);
    assert_eq!(
        report.diagnostics[0].code, "E0003",
        "{:?}",
        report.diagnostics
    );

    // Clean up junction/symlink safely without removing target contents.
    #[cfg(windows)]
    let _ = fs::remove_dir(&notes_dir);
    #[cfg(unix)]
    let _ = fs::remove_file(&notes_dir);
    let _ = fs::remove_dir_all(&outside);
}

#[test]
fn graph_scc_handles_cycles_self_loops_and_deep_chains_without_overflow() {
    let proj = TempProject::new("m5-scc");
    let mut md = String::from("# 入门\n\n");
    // 1500-node linear depends-on chain + a 2-node cycle + a self-loop.
    md.push_str("::: theorem {#thm-0}\n起点。\n:::\n\n");
    for i in 1..1500 {
        md.push_str(&format!(
            "::: theorem {{#thm-{i} depends-on=\"thm-{}\"}}\n节点 {i}。\n:::\n\n",
            i - 1
        ));
    }
    md.push_str("::: theorem {#cyc-a depends-on=\"cyc-b\"}\nA。\n:::\n\n");
    md.push_str("::: theorem {#cyc-b depends-on=\"cyc-a\"}\nB。\n:::\n\n");
    md.push_str("::: lemma {#lem-self depends-on=\"lem-self\"}\n自环。\n:::\n");
    fs::write(proj.path().join("notes/intro.md"), md).unwrap();

    let report = build(proj.path(), BuildMode::Check);
    assert_eq!(report.status, BuildStatus::Ok, "{:?}", report.diagnostics);
    let w0601: Vec<_> = report
        .diagnostics
        .iter()
        .filter(|d| d.code == "W0601")
        .collect();
    assert_eq!(w0601.len(), 2, "{:?}", w0601);

    let resolved = report.resolved.expect("resolved");
    let local = query_local_graph(&resolved.graph, "thm-500", 3, 5, None, None, false)
        .expect("local query");
    assert_eq!(local.nodes.len(), 5);
    assert!(local.truncated);
}

#[test]
fn build_cancellation_and_progress_sink_work_cleanly() {
    use std::sync::atomic::AtomicBool;
    use std::sync::{Arc, Mutex};

    let proj = TempProject::new("m6-cancel-progress");
    let phases: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let phases_cb = Arc::clone(&phases);
    let mut req = BuildRequest::simple(proj.path().to_path_buf(), BuildMode::Build);
    req.job_id = 7;
    req.generation = 42;
    req.progress = Some(Arc::new(move |evt| {
        assert_eq!(evt.job_id, 7);
        assert_eq!(evt.generation, 42);
        phases_cb.lock().unwrap().push(evt.phase);
    }));
    let ok = Compiler::run(&req, &HtmlBackend);
    assert_eq!(ok.status, BuildStatus::Ok);
    let recorded = phases.lock().unwrap().clone();
    assert!(recorded.contains(&"load".to_owned()));
    assert!(recorded.contains(&"prepare_parse".to_owned()));
    assert!(recorded.contains(&"resolve_graph".to_owned()));
    assert!(recorded.contains(&"render".to_owned()));
    assert!(recorded.contains(&"emit".to_owned()));

    // Pre-cancelled build returns Cancelled immediately without modifying dist.
    let mut cancelled_req = BuildRequest::simple(proj.path().to_path_buf(), BuildMode::Build);
    cancelled_req.cancel = Some(Arc::new(AtomicBool::new(true)));
    let cancelled = Compiler::run(&cancelled_req, &HtmlBackend);
    assert_eq!(cancelled.status, BuildStatus::Cancelled);
    assert!(cancelled.manifest.is_none());
}
