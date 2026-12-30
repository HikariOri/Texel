//! Pure-data Texel v2 compilation engine (`ADR 0050`).
//!
//! Discovers content from Markdown + YAML Frontmatter (`blogs/<slug>/index.md`,
//! `books/<slug>/index.md` with or without `parts`, atomic single-file chapters
//! `*.md`/`*.ipynb`, and optional `about/index.md` or `about.md`), validates heading
//! hierarchy and title consistency, reuses semantic lowering, numbering, cross-work
//! reference resolution, Hayagriva CSL (`StyledSpanV3`), Notebook sanitization, and
//! knowledge graph construction, and atomically emits deterministic JSON IR v3 files
//! and content-hashed assets with ZERO HTML/CSS/JS output.

use crate::assets::AssetStore;
use crate::bib::{BibV3Resolution, resolve_bibliography_v3};
use crate::fs_safe::{
    check_root_dir, is_symlink_or_reparse, paths_overlap, read_safe_utf8, resolve_no_symlink,
    sha256_hex,
};
use crate::history::{
    HistoryMatch, SymbolHistorySnapshot, build_symbol_snapshot, load_symbol_history,
    match_missing_target, save_symbol_history,
};
use crate::lower::{SectionSlice, extract_id, lower_section, plain_inline_text};
use crate::math_macros::{CompiledMathMacros, MacroConfigError, MacroExpandError};
use crate::notebook::compile_notebook_section;
use crate::resolve::{collect, levenshtein, resolve_indexed};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Condvar, Mutex};
use texel_core::ir_v3::*;
use texel_core::*;
use texel_parser::frontmatter::{
    DocumentParseResult, ParsedFrontmatter, SpannedScalar, parse_with_frontmatter,
};

const POST_SECTION_ID: &str = "sec-texel-post";

const BLOG_KEYS: &[&str] = &[
    "categories",
    "series",
    "seriesOrder",
    "description",
    "pinned",
    "toc",
    "comments",
    "title",
    "id",
    "date",
    "updated",
    "author",
    "lang",
    "tags",
    "summary",
    "cover",
    "draft",
    "bibliography",
];

const BOOK_KEYS: &[&str] = &[
    "title",
    "id",
    "subtitle",
    "author",
    "lang",
    "date",
    "updated",
    "tags",
    "summary",
    "cover",
    "parts",
    "chapters",
    "appendices",
    "bibliography",
    "draft",
];

const PART_KEYS: &[&str] = &["title", "id", "chapters"];

const CHAPTER_KEYS: &[&str] = &["title", "id", "tags", "summary", "draft"];

const ABOUT_KEYS: &[&str] = &["title", "bibliography", "draft"];

/// Request passed to [`run_engine`] to check or compile a Texel v2 project into pure JSON IR v3.
#[derive(Clone, Debug)]
pub struct EngineCompileRequest {
    /// Root directory of the project (`blogs/`, `books/`, `about/`).
    pub project_root: PathBuf,
    /// When `Some`, atomically emits `site-ir.json`, `graph.json`, `search.json`,
    /// `diagnostics.json`, `assets-manifest.json`, and `assets/` on success.
    pub out_ir: Option<PathBuf>,
    /// Compiler configuration extracted from `texel.config.ts` (or defaults).
    pub config: EngineConfig,
    /// Allow executing explicitly trusted Jupyter notebooks.
    pub execute: bool,
    /// Bypass incremental caches.
    pub no_cache: bool,
    /// Optional parallel worker count (`None` defaults to `min(available_parallelism, 8)`, `Some(1)` forces serial).
    pub jobs: Option<usize>,
}

/// Structured result of [`run_engine`].
#[derive(Clone, Debug)]
pub struct EngineCompileReport {
    /// `true` when zero errors occurred (warnings are allowed).
    pub ok: bool,
    /// `true` when failure was caused by CLI/config/path error (exit code 2).
    pub config_error: bool,
    /// All structured diagnostics emitted during compilation.
    pub diagnostics: DiagnosticsReportV3,
    /// Compiled `site-ir.json` payload when `ok == true`.
    pub site_ir: Option<SiteIrV3>,
    /// Compiled `graph.json` payload when `ok == true`.
    pub graph: Option<GraphV3>,
    /// Compiled `search.json` payload when `ok == true`.
    pub search: Option<SearchIndexV3>,
    /// Compiled `assets-manifest.json` payload when `ok == true`.
    pub assets_manifest: Option<AssetsManifestV3>,
}

/// Run the Texel v2 pure-data compilation pipeline.
pub fn run_engine(req: &EngineCompileRequest) -> EngineCompileReport {
    let mut diags: Vec<EngineDiagnosticV3> = Vec::new();
    let canon_root = match check_root_dir(&req.project_root) {
        Ok(c) => c,
        Err(d) => {
            diags.push(from_core_diag(&d, "invalid_project_root", BTreeMap::new()));
            return fail_report(true, diags);
        }
    };

    // Validate output IR directory does not overlap source roots.
    if let Some(out_dir) = &req.out_ir
        && let Err(d) = validate_out_ir_dir(&req.project_root, &canon_root, out_dir)
    {
        diags.push(*d);
        return fail_report(true, diags);
    }

    let prev_history = if req.no_cache {
        None
    } else {
        match load_symbol_history(&req.project_root, &canon_root) {
            Ok(h) => h,
            Err(msg) => {
                diags.push(make_diag(
                    "E0003",
                    Severity::Error,
                    "symlink_not_allowed",
                    BTreeMap::from([("path".into(), ".texel/cache/symbol-history.json".into())]),
                    msg,
                    None,
                    Vec::new(),
                ));
                return fail_report(true, diags);
            }
        }
    };

    let compiled_macros = match CompiledMathMacros::compile(&req.config.math.macros) {
        Ok(m) => m,
        Err(errs) => {
            for err in errs {
                diags.push(macro_config_error_diag(err));
            }
            sort_diagnostics(&mut diags);
            return fail_report(true, diags);
        }
    };

    let base_config = build_internal_config(&req.config);
    let config_hash = compute_config_hash(&req.config);
    let effective_jobs = resolve_jobs(req.jobs);
    let nb_max_concurrency = req.config.notebook.resolved_max_concurrency(effective_jobs);
    let mut assets = AssetStore::default();
    let mut works_staged: Vec<StagedWork> = Vec::new();
    let mut seen_work_ids: BTreeMap<String, String> = BTreeMap::new();

    // Stage A (Serial Manifest Discovery):
    // Discover all book manifests/parts and blog slugs in deterministic order, collecting
    // a single flat ordered list of chapter + blog compile tasks.
    let mut pending_books: Vec<PendingBook> = Vec::new();
    let mut unit_tasks: Vec<CompileUnitTask> = Vec::new();

    // 1. Discover book manifests (`books/<slug>/index.md`) and part manifests
    let books_dir = req.project_root.join("books");
    if books_dir.exists() {
        match list_child_dirs_safe(&req.project_root, &canon_root, "books") {
            Ok(slugs) => {
                for slug in slugs {
                    let book_idx = pending_books.len();
                    if let Some(pending) = discover_book_manifest(
                        &req.project_root,
                        &canon_root,
                        &slug,
                        book_idx,
                        &req.config,
                        &base_config,
                        &mut assets,
                        &mut unit_tasks,
                        &mut diags,
                    ) {
                        pending_books.push(pending);
                    }
                }
            }
            Err(d) => diags.push(*d),
        }
    }

    // 2. Discover blog directories (`blogs/<slug>/index.md`)
    let blogs_dir = req.project_root.join("blogs");
    if blogs_dir.exists() {
        match list_child_dirs_safe(&req.project_root, &canon_root, "blogs") {
            Ok(slugs) => {
                for slug in slugs {
                    unit_tasks.push(CompileUnitTask::Blog { slug });
                }
            }
            Err(d) => diags.push(*d),
        }
    }

    // Stage B (Bounded Deterministic Parallel Map):
    // Compile all `.md` / `.ipynb` chapters across all books and all blogs concurrently in
    // one flat worker pool (`<= effective_jobs` threads), with executing Python kernels
    // additionally bounded by `nb_max_concurrency` via `nb_sem`.
    let nb_sem = Semaphore::new(nb_max_concurrency);
    let pending_ref = &pending_books;
    let compiled_units = parallel_map_ordered(unit_tasks, effective_jobs, |task| match task {
        CompileUnitTask::Chapter {
            book_idx,
            slot,
            ch_rel,
            fname,
            stem,
        } => {
            let mut local_assets = AssetStore::default();
            let mut local_diags = Vec::new();
            let _nb_permit = if req.execute && fname.ends_with(".ipynb") {
                Some(nb_sem.acquire())
            } else {
                None
            };
            let result = compile_atomic_chapter(
                &req.project_root,
                &canon_root,
                ch_rel,
                fname,
                stem,
                &req.config,
                &pending_ref[*book_idx].book_config,
                req.execute,
                req.no_cache,
                &mut local_assets,
                &mut local_diags,
            );
            CompiledUnit::Chapter {
                book_idx: *book_idx,
                slot: *slot,
                result: result.map(Box::new),
                assets: local_assets,
                diags: local_diags,
            }
        }
        CompileUnitTask::Blog { slug } => {
            let mut local_assets = AssetStore::default();
            let mut local_diags = Vec::new();
            let staged = discover_blog(
                &req.project_root,
                &canon_root,
                slug,
                &req.config,
                &base_config,
                &mut local_assets,
                &mut local_diags,
            );
            CompiledUnit::Blog {
                slug: slug.clone(),
                staged: staged.map(Box::new),
                assets: local_assets,
                diags: local_diags,
            }
        }
    });

    // Stage C (Deterministic Ordered Reduce):
    // Merge per-task assets, diagnostics, book chapters, and blogs in exact original order.
    let mut staged_blogs: Vec<(String, StagedWork)> = Vec::new();
    for unit in compiled_units {
        match unit {
            CompiledUnit::Chapter {
                book_idx,
                slot,
                result,
                assets: local_assets,
                diags: local_diags,
            } => {
                assets.merge(local_assets);
                diags.extend(local_diags);
                if let Some(boxed) = result {
                    let (ch_ir, extra) = *boxed;
                    let book = &mut pending_books[book_idx];
                    book.chapter_meta.insert(ch_ir.id.clone(), extra);
                    match slot {
                        ChapterSlot::Part(part_idx) => {
                            book.parts_ir[part_idx].chapters.push(ch_ir);
                        }
                        ChapterSlot::Appendix => {
                            book.appendix_ids.insert(ch_ir.id.clone());
                            book.appendix_chapters.push(ch_ir);
                        }
                    }
                }
            }
            CompiledUnit::Blog {
                slug,
                staged,
                assets: local_assets,
                diags: local_diags,
            } => {
                assets.merge(local_assets);
                diags.extend(local_diags);
                if let Some(work) = staged {
                    staged_blogs.push((slug, *work));
                }
            }
        }
    }

    for mut pending in pending_books {
        if !pending.appendix_chapters.is_empty() {
            pending.parts_ir.push(PartIr {
                id: BACK_PART.to_owned(),
                title: "Appendices".to_owned(),
                chapters: pending.appendix_chapters,
            });
        }
        let index_rel = format!("books/{}/index.md", pending.slug);
        register_work_id(&pending.id, &index_rel, &mut seen_work_ids, &mut diags);
        works_staged.push(StagedWork {
            id: pending.id,
            slug: pending.slug,
            meta: pending.meta,
            kind: StagedWorkKind::Book {
                has_parts: pending.has_parts,
                intro_blocks: pending.intro_blocks,
                part_intros: pending.part_intros,
                part_slugs: pending.part_slugs,
                chapter_meta: pending.chapter_meta,
                appendix_ids: pending.appendix_ids,
            },
            book_ir: BookIr {
                schema_version: 2,
                parts: pending.parts_ir,
            },
            config: pending.book_config,
            bib_sources: pending.bib_sources,
            bib_scope: pending.bib_scope,
        });
    }

    let mut positions = BTreeMap::new();
    for (slug, staged) in staged_blogs {
        if let StagedWorkKind::Blog {
            options,
            order_loc: Some(location),
            ..
        } = &staged.kind
            && let (Some(series), Some(order)) = (&options.series, options.series_order)
            && let Some(first) = positions.insert((series.clone(), order), location.clone())
        {
            diags.push(make_diag(
                "E0002",
                Severity::Error,
                "duplicate_series_order",
                BTreeMap::new(),
                format!("Duplicate seriesOrder {order} in {series}"),
                Some(location.clone()),
                vec![RelatedLocationV3 {
                    key: "previous_order".into(),
                    params: BTreeMap::new(),
                    fallback_message: "Previous position".into(),
                    location: first,
                }],
            ));
        }
        register_work_id(
            &staged.id,
            &format!("blogs/{slug}/index.md"),
            &mut seen_work_ids,
            &mut diags,
        );
        works_staged.push(staged);
    }

    // 3. Discover optional about page (`about/index.md` OR `about.md`, mutually exclusive)
    let about_staged = discover_about(
        &req.project_root,
        &canon_root,
        &req.config,
        &base_config,
        &mut assets,
        &mut diags,
    );

    apply_compiler_mode(&mut diags, req.config.compiler.mode);
    if has_errors(&diags) {
        populate_missing_positions(&mut diags, &req.project_root, &canon_root);
        let cfg_err = diags
            .iter()
            .any(|d| d.severity == Severity::Error && (d.code == "E0002" || d.code == "E0003"));
        return fail_report(cfg_err, diags);
    }

    // 4. Pass 1: collect symbols & numbers per work to construct cross-work qualified symbol table.
    let mut external_symbols: BTreeMap<String, Symbol> = BTreeMap::new();
    let mut work_indices = Vec::with_capacity(works_staged.len());
    for work in &works_staged {
        let idx = collect(&work.book_ir, &work.config);
        for sym in idx.symbols.values() {
            let mut ext = sym.clone();
            ext.id = format!("{}::{}", work.id, sym.id);
            external_symbols.insert(ext.id.clone(), ext);
        }
        work_indices.push(idx);
    }
    let about_index = about_staged
        .as_ref()
        .map(|a| collect(&a.book_ir, &a.config));
    if let (Some(about), Some(idx)) = (&about_staged, &about_index) {
        for sym in idx.symbols.values() {
            let mut ext = sym.clone();
            ext.id = format!("{}::{}", about.id, sym.id);
            external_symbols.insert(ext.id.clone(), ext);
        }
    }

    // Build deterministic current symbol snapshot (used for history rename/removal comparison
    // and persisted to `.texel/cache/symbol-history.json` on clean success).
    let (current_snapshot, current_symbol_spans) = build_symbol_snapshot(
        &canon_root,
        works_staged
            .iter()
            .map(|w| (w.id.as_str(), &w.book_ir, &w.config))
            .chain(
                about_staged
                    .iter()
                    .map(|a| (a.id.as_str(), &a.book_ir, &a.config)),
            ),
    );

    // 5. Pass 2: resolve references, citations (structured StyledSpanV3), and graph edges per work.
    let mut resolved_works: Vec<(StagedWork, ResolvedBook, BibV3Resolution)> = Vec::new();
    for (work, idx) in works_staged.into_iter().zip(work_indices) {
        let mut ext_for_work = external_symbols.clone();
        // Remove self-qualified entries from external map? Keep them so `work::id` works too!
        ext_for_work.retain(|_, _| true);
        let candidate_ids: Vec<String> = idx
            .symbols
            .keys()
            .chain(ext_for_work.keys())
            .cloned()
            .collect();
        let bib_v3 = resolve_bibliography_v3(
            &work.book_ir,
            &work.bib_sources,
            req.config.bibliography.style.as_deref(),
            work.meta
                .lang
                .as_deref()
                .or(req.config.bibliography.locale.as_deref()),
            work.bib_scope,
            &req.project_root,
            &canon_root,
        );
        for d in &bib_v3.diagnostics {
            diags.push(convert_bib_diag(d));
        }
        // Clear bib sources on internal config so v1 resolve_indexed doesn't duplicate E0401/E0402.
        let mut resolve_cfg = work.config.clone();
        resolve_cfg.bibliography.sources.clear();
        let (resolved, res_diags) = resolve_indexed(
            work.book_ir.clone(),
            &resolve_cfg,
            &req.project_root,
            &canon_root,
            idx,
            &ext_for_work,
        );
        for d in &res_diags {
            // Skip E0401 from cleared bib_sources; bib_v3 already validated all citations.
            if d.code == "E0401" || d.code == "E0402" {
                continue;
            }
            diags.push(convert_resolve_diag(
                d,
                &work.id,
                &candidate_ids,
                prev_history.as_ref(),
                &current_snapshot,
                &current_symbol_spans,
            ));
        }
        resolved_works.push((work, resolved, bib_v3));
    }

    let resolved_about = if let (Some(about), Some(idx)) = (about_staged, about_index) {
        let candidate_ids: Vec<String> = idx
            .symbols
            .keys()
            .chain(external_symbols.keys())
            .cloned()
            .collect();
        let bib_v3 = resolve_bibliography_v3(
            &about.book_ir,
            &about.bib_sources,
            req.config.bibliography.style.as_deref(),
            req.config.bibliography.locale.as_deref(),
            about.bib_scope,
            &req.project_root,
            &canon_root,
        );
        for d in &bib_v3.diagnostics {
            diags.push(convert_bib_diag(d));
        }
        let mut resolve_cfg = about.config.clone();
        resolve_cfg.bibliography.sources.clear();
        let (resolved, res_diags) = resolve_indexed(
            about.book_ir.clone(),
            &resolve_cfg,
            &req.project_root,
            &canon_root,
            idx,
            &external_symbols,
        );
        for d in &res_diags {
            if d.code == "E0401" || d.code == "E0402" {
                continue;
            }
            diags.push(convert_resolve_diag(
                d,
                &about.id,
                &candidate_ids,
                prev_history.as_ref(),
                &current_snapshot,
                &current_symbol_spans,
            ));
        }
        Some((about, resolved, bib_v3))
    } else {
        None
    };

    populate_missing_positions(&mut diags, &req.project_root, &canon_root);
    apply_compiler_mode(&mut diags, req.config.compiler.mode);
    sort_diagnostics(&mut diags);
    if has_errors(&diags) {
        let cfg_err = diags
            .iter()
            .any(|d| d.severity == Severity::Error && (d.code == "E0002" || d.code == "E0003"));
        return fail_report(cfg_err, diags);
    }

    // 6. Build pure IR v3, GraphV3, SearchIndexV3, AssetsManifestV3 (ZERO HTML, ZERO `.html` hrefs).
    let (site_ir, graph, search) = assemble_v3_artifacts(
        &req.project_root,
        &canon_root,
        &config_hash,
        req.config.graph.max_local_nodes,
        &compiled_macros,
        &resolved_works,
        resolved_about.as_ref(),
        &mut diags,
    );
    populate_missing_positions(&mut diags, &req.project_root, &canon_root);
    apply_compiler_mode(&mut diags, req.config.compiler.mode);
    sort_diagnostics(&mut diags);
    if has_errors(&diags) {
        return fail_report(false, diags);
    }
    let assets_manifest = build_assets_manifest(&assets);
    let diag_report = DiagnosticsReportV3 {
        schema_version: IR_V3_SCHEMA_VERSION,
        diagnostics: diags,
    };

    // 7. Atomic emit into `out_ir` if requested.
    if let Some(out_dir) = &req.out_ir
        && let Err(err_diag) = emit_ir_atomically(
            out_dir,
            &site_ir,
            &graph,
            &search,
            &diag_report,
            &assets_manifest,
            &assets,
        )
    {
        let mut failed_diags = diag_report.diagnostics;
        failed_diags.push(*err_diag);
        sort_diagnostics(&mut failed_diags);
        return fail_report(true, failed_diags);
    }

    // 8. Persist symbol history snapshot for future rename/removal diagnostics when cache is enabled.
    // In loose mode, preserve an existing baseline while unresolved references remain so rename hints
    // stay active across repeated edits until all references are repaired.
    if !req.no_cache {
        let has_unresolved_refs = diag_report.diagnostics.iter().any(|d| d.code == "E0201");
        if (prev_history.is_none() || !has_unresolved_refs)
            && let Err(msg) = save_symbol_history(&req.project_root, &current_snapshot)
        {
            let mut failed_diags = diag_report.diagnostics;
            failed_diags.push(make_diag(
                "E0003",
                Severity::Error,
                "io_error",
                BTreeMap::new(),
                msg,
                None,
                Vec::new(),
            ));
            sort_diagnostics(&mut failed_diags);
            return fail_report(true, failed_diags);
        }
    }

    EngineCompileReport {
        ok: true,
        config_error: false,
        diagnostics: diag_report,
        site_ir: Some(site_ir),
        graph: Some(graph),
        search: Some(search),
        assets_manifest: Some(assets_manifest),
    }
}

// ---------------------------------------------------------------------------
// Internal staging structs
// ---------------------------------------------------------------------------

enum StagedWorkKind {
    Book {
        has_parts: bool,
        intro_blocks: Vec<BlockIr>,
        part_intros: BTreeMap<String, Vec<BlockIr>>,
        part_slugs: BTreeMap<String, String>,
        chapter_meta: BTreeMap<String, ChapterExtra>,
        appendix_ids: BTreeSet<String>,
    },
    Blog {
        options: BlogOptionsV3,
        order_loc: Option<SourceLocationV3>,
        source: String,
    },
    About {
        source: String,
        explicit_title: Option<String>,
    },
}

struct ChapterExtra {
    slug: String,
    source: String,
    source_kind: SourceKindV3,
    tags: Vec<String>,
    summary: Option<String>,
    title_inlines: Option<Vec<InlineIrV3>>,
}

struct StagedWork {
    id: String,
    slug: String,
    meta: WorkMetaV3,
    kind: StagedWorkKind,
    book_ir: BookIr,
    config: Config,
    bib_sources: Vec<String>,
    bib_scope: BibliographyScope,
}

#[derive(Clone, Copy)]
enum ChapterSlot {
    Part(usize),
    Appendix,
}

struct PendingBook {
    id: String,
    slug: String,
    meta: WorkMetaV3,
    has_parts: bool,
    intro_blocks: Vec<BlockIr>,
    part_intros: BTreeMap<String, Vec<BlockIr>>,
    part_slugs: BTreeMap<String, String>,
    parts_ir: Vec<PartIr>,
    appendix_chapters: Vec<ChapterIr>,
    chapter_meta: BTreeMap<String, ChapterExtra>,
    appendix_ids: BTreeSet<String>,
    book_config: Config,
    bib_sources: Vec<String>,
    bib_scope: BibliographyScope,
}

enum CompileUnitTask {
    Chapter {
        book_idx: usize,
        slot: ChapterSlot,
        ch_rel: String,
        fname: String,
        stem: String,
    },
    Blog {
        slug: String,
    },
}

enum CompiledUnit {
    Chapter {
        book_idx: usize,
        slot: ChapterSlot,
        result: Option<Box<(ChapterIr, ChapterExtra)>>,
        assets: AssetStore,
        diags: Vec<EngineDiagnosticV3>,
    },
    Blog {
        slug: String,
        staged: Option<Box<StagedWork>>,
        assets: AssetStore,
        diags: Vec<EngineDiagnosticV3>,
    },
}

struct Semaphore {
    state: Mutex<usize>,
    cvar: Condvar,
}

struct SemaphorePermit<'a> {
    sem: &'a Semaphore,
}

impl Semaphore {
    fn new(permits: usize) -> Self {
        Self {
            state: Mutex::new(permits.max(1)),
            cvar: Condvar::new(),
        }
    }

    fn acquire(&self) -> SemaphorePermit<'_> {
        let mut avail = self.state.lock().unwrap_or_else(|e| e.into_inner());
        while *avail == 0 {
            avail = self.cvar.wait(avail).unwrap_or_else(|e| e.into_inner());
        }
        *avail -= 1;
        SemaphorePermit { sem: self }
    }
}

impl Drop for SemaphorePermit<'_> {
    fn drop(&mut self) {
        let mut avail = self.sem.state.lock().unwrap_or_else(|e| e.into_inner());
        *avail += 1;
        self.sem.cvar.notify_one();
    }
}

fn resolve_jobs(jobs: Option<usize>) -> usize {
    match jobs {
        Some(n) => n.max(1),
        None => std::thread::available_parallelism()
            .map(|n| n.get().clamp(1, 8))
            .unwrap_or(1),
    }
}

fn parallel_map_ordered<T, R, F>(items: Vec<T>, max_workers: usize, f: F) -> Vec<R>
where
    T: Send + Sync,
    R: Send,
    F: Fn(&T) -> R + Sync,
{
    let len = items.len();
    if len == 0 {
        return Vec::new();
    }
    let workers = max_workers.max(1).min(len);
    if workers <= 1 {
        return items.iter().map(&f).collect();
    }
    let next_idx = AtomicUsize::new(0);
    let results: Mutex<Vec<Option<R>>> = Mutex::new((0..len).map(|_| None).collect());
    let items_ref = &items;
    let f_ref = &f;
    let next_ref = &next_idx;
    let results_ref = &results;

    std::thread::scope(|scope| {
        // Spawn `workers - 1` helper threads; the caller thread acts as the final worker.
        for worker_id in 1..workers {
            let spawn_res = std::thread::Builder::new()
                .name(format!("texel-worker-{worker_id}"))
                .stack_size(16 * 1024 * 1024)
                .spawn_scoped(scope, move || {
                    loop {
                        let idx = next_ref.fetch_add(1, Ordering::Relaxed);
                        if idx >= len {
                            break;
                        }
                        let out = f_ref(&items_ref[idx]);
                        if let Ok(mut guard) = results_ref.lock() {
                            guard[idx] = Some(out);
                        }
                    }
                });
            if spawn_res.is_err() {
                break;
            }
        }
        loop {
            let idx = next_ref.fetch_add(1, Ordering::Relaxed);
            if idx >= len {
                break;
            }
            let out = f_ref(&items_ref[idx]);
            if let Ok(mut guard) = results_ref.lock() {
                guard[idx] = Some(out);
            }
        }
    });

    results
        .into_inner()
        .expect("worker results mutex poisoned")
        .into_iter()
        .map(|slot| slot.expect("every parallel task slot populated"))
        .collect()
}

// ---------------------------------------------------------------------------
// Discovery: Books, Blogs, About, Atomic Chapters
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
fn discover_book_manifest(
    project_root: &Path,
    canon_root: &Path,
    slug: &str,
    book_idx: usize,
    engine_cfg: &EngineConfig,
    base_config: &Config,
    assets: &mut AssetStore,
    unit_tasks: &mut Vec<CompileUnitTask>,
    diags: &mut Vec<EngineDiagnosticV3>,
) -> Option<PendingBook> {
    let book_dir_rel = format!("books/{slug}");
    let index_rel = format!("{book_dir_rel}/index.md");
    let raw = match read_safe_utf8(project_root, canon_root, &index_rel) {
        Ok(s) => s,
        Err(d) => {
            diags.push(from_core_diag(&d, "missing_book_index", BTreeMap::new()));
            return None;
        }
    };
    let source = SourceFile::new(&index_rel, raw);
    let doc = parse_with_frontmatter(&source, &base_config.environments);
    push_parse_diags(&doc, diags);
    let Some(fm) = doc.frontmatter.as_ref() else {
        diags.push(make_diag(
            "E0002",
            Severity::Error,
            "missing_frontmatter",
            BTreeMap::from([("file".into(), index_rel.clone())]),
            format!("Book index `{index_rel}` must start with YAML frontmatter"),
            Some(loc(&source, 0, 0)),
            Vec::new(),
        ));
        return None;
    };

    check_unknown_keys(fm, BOOK_KEYS, &source, diags);
    let mut fm_diags = Vec::new();
    let title = match fm.get_string("title", &source, &mut fm_diags) {
        Some(t) if !t.value.trim().is_empty() => t,
        Some(t) => {
            diags.push(make_diag(
                "E0002",
                Severity::Error,
                "empty_frontmatter_field",
                BTreeMap::from([("field".into(), "title".into())]),
                "Book frontmatter `title` cannot be empty".into(),
                Some(loc(&source, t.span.start, t.span.end)),
                Vec::new(),
            ));
            return None;
        }
        None => {
            push_core_diags(&fm_diags, diags);
            diags.push(make_diag(
                "E0002",
                Severity::Error,
                "missing_frontmatter_field",
                BTreeMap::from([("field".into(), "title".into())]),
                format!("Book `{index_rel}` is missing required frontmatter field `title`"),
                Some(loc(&source, fm.block_span.start, fm.block_span.end)),
                Vec::new(),
            ));
            return None;
        }
    };

    let draft = fm
        .get_bool("draft", &source, &mut fm_diags)
        .unwrap_or(false);
    if draft && !engine_cfg.include_drafts {
        push_core_diags(&fm_diags, diags);
        return None;
    }

    let work_id = match fm.get_string("id", &source, &mut fm_diags) {
        Some(s) => validate_id_scalar(&s, &source, diags)?,
        None => validate_slug_id(slug, &source, diags)?,
    };
    let subtitle = fm
        .get_string("subtitle", &source, &mut fm_diags)
        .map(|s| s.value);
    let author = fm
        .get_string("author", &source, &mut fm_diags)
        .map(|s| s.value);
    let lang = extract_work_lang(fm, &source, &mut fm_diags, diags);
    let date = fm.get_string("date", &source, &mut fm_diags);
    let updated = fm.get_string("updated", &source, &mut fm_diags);
    validate_dates(date.as_ref(), updated.as_ref(), &source, diags);
    let tags = extract_tags(fm, &source, &mut fm_diags, diags);
    let summary = fm
        .get_string("summary", &source, &mut fm_diags)
        .map(|s| s.value);
    let cover_asset_id = fm
        .get_string("cover", &source, &mut fm_diags)
        .and_then(|c| {
            match assets.load_image(project_root, canon_root, &index_rel, &c.value, &c.span) {
                Ok(id) => Some(id),
                Err(d) => {
                    diags.push(from_core_diag(&d, "invalid_asset", BTreeMap::new()));
                    None
                }
            }
        });

    let bib_sources = extract_bib_sources(
        fm,
        &book_dir_rel,
        &engine_cfg.bibliography.sources,
        &source,
        &mut fm_diags,
    );
    let parts_opt = fm.get_string_list("parts", false, &source, &mut fm_diags);
    let chapters_opt = fm.get_string_list("chapters", false, &source, &mut fm_diags);
    let appendices_opt = fm.get_string_list("appendices", false, &source, &mut fm_diags);
    push_core_diags(&fm_diags, diags);

    // Optional leading `#` H1 in book index.md must match frontmatter `title` if present.
    let intro_ast = check_optional_index_h1(&doc.parsed.ast.blocks, &title, &source, diags);
    reject_includes(intro_ast, &source, diags);

    // Check strict mutual exclusion between `parts` and `chapters`.
    let has_parts = match (&parts_opt, &chapters_opt) {
        (Some(_), Some(_)) => {
            let p_span = fm.entries["parts"].key_span.clone();
            let c_span = fm.entries["chapters"].key_span.clone();
            diags.push(make_diag(
                "E0002",
                Severity::Error,
                "parts_chapters_conflict",
                BTreeMap::from([("book".into(), work_id.clone())]),
                format!(
                    "Book `{work_id}` cannot declare both `parts` and `chapters` in `{index_rel}`"
                ),
                Some(loc(&source, c_span.start, c_span.end)),
                vec![RelatedLocationV3 {
                    key: "parts_declared_here".into(),
                    params: BTreeMap::new(),
                    fallback_message: "`parts` was declared here".into(),
                    location: loc(&source, p_span.start, p_span.end),
                }],
            ));
            return None;
        }
        (None, None) => {
            diags.push(make_diag(
                "E0002",
                Severity::Error,
                "missing_book_structure",
                BTreeMap::from([("book".into(), work_id.clone())]),
                format!(
                    "Book `{work_id}` must declare either `parts` or `chapters` in `{index_rel}`"
                ),
                Some(loc(&source, fm.block_span.start, fm.block_span.end)),
                Vec::new(),
            ));
            return None;
        }
        (Some((items, span)), None) => {
            if items.is_empty() {
                diags.push(make_diag(
                    "E0002",
                    Severity::Error,
                    "empty_list",
                    BTreeMap::from([("field".into(), "parts".into())]),
                    format!("Book `{work_id}` `parts` list cannot be empty"),
                    Some(loc(&source, span.start, span.end)),
                    Vec::new(),
                ));
                return None;
            }
            true
        }
        (None, Some((items, span))) => {
            if items.is_empty() {
                diags.push(make_diag(
                    "E0002",
                    Severity::Error,
                    "empty_list",
                    BTreeMap::from([("field".into(), "chapters".into())]),
                    format!("Book `{work_id}` `chapters` list cannot be empty"),
                    Some(loc(&source, span.start, span.end)),
                    Vec::new(),
                ));
                return None;
            }
            false
        }
    };

    let mut book_config = base_config.clone();
    book_config.project.title = title.value.clone();
    book_config.bibliography.sources = bib_sources.clone();
    book_config.publication = Some(Publication {
        id: work_id.clone(),
        title: title.value.clone(),
        subtitle: subtitle.clone().unwrap_or_default(),
        description: summary.clone().unwrap_or_default(),
        tags: tags.clone(),
        authors: author.iter().cloned().collect(),
        date: date.as_ref().map(|d| d.value.clone()),
        updated: updated.as_ref().map(|u| u.value.clone()),
        article: false,
        about: false,
        prefix: format!("books/{slug}"),
        ..Publication::default()
    });

    // Lower book intro blocks (if any)
    let intro_sec = Section {
        id: format!("auto-book-intro-{work_id}"),
        title: title.value.clone(),
        source: index_rel.clone(),
    };
    let (intro_lowered, intro_diags) = lower_section(
        SectionSlice {
            input: intro_sec,
            heading: None,
            title_inlines: &[],
            body: intro_ast,
        },
        &book_config,
        project_root,
        canon_root,
        assets,
    );
    push_core_diags(&intro_diags, diags);

    let mut parts_ir: Vec<PartIr> = Vec::new();
    let mut part_intros: BTreeMap<String, Vec<BlockIr>> = BTreeMap::new();
    let mut part_slugs: BTreeMap<String, String> = BTreeMap::new();
    let mut seen_chapter_files: BTreeSet<String> = BTreeSet::new();

    if has_parts {
        let (part_items, _) = parts_opt.unwrap();
        let mut seen_parts: BTreeSet<String> = BTreeSet::new();
        for p_item in part_items {
            let p_slug = p_item.value.trim();
            if !is_single_segment(p_slug) {
                diags.push(make_diag(
                    "E0002",
                    Severity::Error,
                    "invalid_part_entry",
                    BTreeMap::from([("part".into(), p_item.value.clone())]),
                    format!(
                        "Part entry `{}` must be a single directory name",
                        p_item.value
                    ),
                    Some(loc(&source, p_item.span.start, p_item.span.end)),
                    Vec::new(),
                ));
                continue;
            }
            if !seen_parts.insert(p_slug.to_ascii_lowercase()) {
                diags.push(make_diag(
                    "E0002",
                    Severity::Error,
                    "duplicate_part_entry",
                    BTreeMap::from([("part".into(), p_slug.to_owned())]),
                    format!("Duplicate part `{p_slug}` in `{index_rel}`"),
                    Some(loc(&source, p_item.span.start, p_item.span.end)),
                    Vec::new(),
                ));
                continue;
            }
            let part_dir_rel = format!("{book_dir_rel}/{p_slug}");
            let part_idx_rel = format!("{part_dir_rel}/index.md");
            let part_raw = match read_safe_utf8(project_root, canon_root, &part_idx_rel) {
                Ok(s) => s,
                Err(d) => {
                    diags.push(from_core_diag(&d, "missing_part_index", BTreeMap::new()));
                    continue;
                }
            };
            let part_src = SourceFile::new(&part_idx_rel, part_raw);
            let part_doc = parse_with_frontmatter(&part_src, &book_config.environments);
            push_parse_diags(&part_doc, diags);
            let Some(pfm) = part_doc.frontmatter.as_ref() else {
                diags.push(make_diag(
                    "E0002",
                    Severity::Error,
                    "missing_frontmatter",
                    BTreeMap::from([("file".into(), part_idx_rel.clone())]),
                    format!("Part index `{part_idx_rel}` must start with YAML frontmatter"),
                    Some(loc(&part_src, 0, 0)),
                    Vec::new(),
                ));
                continue;
            };
            check_book_child_keys(pfm, PART_KEYS, &part_src, diags);
            let mut pfm_diags = Vec::new();
            let part_title = match pfm.get_string("title", &part_src, &mut pfm_diags) {
                Some(t) if !t.value.trim().is_empty() => t,
                _ => {
                    push_core_diags(&pfm_diags, diags);
                    diags.push(make_diag(
                        "E0002",
                        Severity::Error,
                        "missing_frontmatter_field",
                        BTreeMap::from([("field".into(), "title".into())]),
                        format!("Part `{part_idx_rel}` is missing required `title`"),
                        Some(loc(&part_src, pfm.block_span.start, pfm.block_span.end)),
                        Vec::new(),
                    ));
                    continue;
                }
            };
            let part_id = match pfm.get_string("id", &part_src, &mut pfm_diags) {
                Some(s) => match validate_id_scalar(&s, &part_src, diags) {
                    Some(id) => id,
                    None => continue,
                },
                None => format!("part-{}", sanitize_id_part(p_slug)),
            };
            let part_chapters = pfm.get_string_list("chapters", false, &part_src, &mut pfm_diags);
            push_core_diags(&pfm_diags, diags);

            let part_intro_ast =
                check_optional_index_h1(&part_doc.parsed.ast.blocks, &part_title, &part_src, diags);
            reject_includes(part_intro_ast, &part_src, diags);
            let (part_intro_lowered, pi_diags) = lower_section(
                SectionSlice {
                    input: Section {
                        id: format!("auto-part-intro-{part_id}"),
                        title: part_title.value.clone(),
                        source: part_idx_rel.clone(),
                    },
                    heading: None,
                    title_inlines: &[],
                    body: part_intro_ast,
                },
                &book_config,
                project_root,
                canon_root,
                assets,
            );
            push_core_diags(&pi_diags, diags);
            part_intros.insert(part_id.clone(), part_intro_lowered.blocks);
            part_slugs.insert(part_id.clone(), p_slug.to_owned());

            let Some((ch_items, ch_span)) = part_chapters else {
                diags.push(make_diag(
                    "E0002",
                    Severity::Error,
                    "missing_frontmatter_field",
                    BTreeMap::from([("field".into(), "chapters".into())]),
                    format!("Part `{part_idx_rel}` must declare `chapters`"),
                    Some(loc(&part_src, pfm.block_span.start, pfm.block_span.end)),
                    Vec::new(),
                ));
                continue;
            };
            if ch_items.is_empty() {
                diags.push(make_diag(
                    "E0002",
                    Severity::Error,
                    "empty_list",
                    BTreeMap::from([("field".into(), "chapters".into())]),
                    format!("Part `{part_idx_rel}` `chapters` list cannot be empty"),
                    Some(loc(&part_src, ch_span.start, ch_span.end)),
                    Vec::new(),
                ));
                continue;
            }

            let part_idx = parts_ir.len();
            for ch_item in ch_items {
                if let Some((ch_rel, fname, stem)) = validate_chapter_entry(
                    &part_dir_rel,
                    &ch_item,
                    &part_src,
                    &mut seen_chapter_files,
                    diags,
                ) {
                    unit_tasks.push(CompileUnitTask::Chapter {
                        book_idx,
                        slot: ChapterSlot::Part(part_idx),
                        ch_rel,
                        fname,
                        stem,
                    });
                }
            }
            parts_ir.push(PartIr {
                id: part_id,
                title: part_title.value,
                chapters: Vec::new(),
            });
        }
    } else {
        let (ch_items, _) = chapters_opt.unwrap();
        let part_idx = parts_ir.len();
        for ch_item in ch_items {
            if let Some((ch_rel, fname, stem)) = validate_chapter_entry(
                &book_dir_rel,
                &ch_item,
                &source,
                &mut seen_chapter_files,
                diags,
            ) {
                unit_tasks.push(CompileUnitTask::Chapter {
                    book_idx,
                    slot: ChapterSlot::Part(part_idx),
                    ch_rel,
                    fname,
                    stem,
                });
            }
        }
        parts_ir.push(PartIr {
            id: BODY_PART.to_owned(),
            title: title.value.clone(),
            chapters: Vec::new(),
        });
    }

    // Optional appendices
    if let Some((app_items, _)) = appendices_opt
        && !app_items.is_empty()
    {
        for app_item in app_items {
            if let Some((ch_rel, fname, stem)) = validate_chapter_entry(
                &book_dir_rel,
                &app_item,
                &source,
                &mut seen_chapter_files,
                diags,
            ) {
                unit_tasks.push(CompileUnitTask::Chapter {
                    book_idx,
                    slot: ChapterSlot::Appendix,
                    ch_rel,
                    fname,
                    stem,
                });
            }
        }
    }

    let title_inlines = parse_title_inlines_v3(&title.value, &index_rel, title.span.start);
    Some(PendingBook {
        id: work_id,
        slug: slug.to_owned(),
        meta: WorkMetaV3 {
            title: title.value,
            title_inlines,
            subtitle,
            author,
            lang,
            date: date.map(|d| d.value),
            updated: updated.map(|u| u.value),
            tags,
            summary,
            cover_asset_id,
            draft,
        },
        has_parts,
        intro_blocks: intro_lowered.blocks,
        part_intros,
        part_slugs,
        parts_ir,
        appendix_chapters: Vec::new(),
        chapter_meta: BTreeMap::new(),
        appendix_ids: BTreeSet::new(),
        book_config,
        bib_sources,
        bib_scope: engine_cfg.bibliography.scope,
    })
}

fn validate_chapter_entry(
    parent_dir_rel: &str,
    entry: &SpannedScalar,
    manifest_src: &SourceFile,
    seen_files: &mut BTreeSet<String>,
    diags: &mut Vec<EngineDiagnosticV3>,
) -> Option<(String, String, String)> {
    let fname = entry.value.trim();
    if !is_single_segment(fname) || !(fname.ends_with(".md") || fname.ends_with(".ipynb")) {
        diags.push(make_diag(
            "E0002",
            Severity::Error,
            "invalid_chapter_file",
            BTreeMap::from([("file".into(), entry.value.clone())]),
            format!(
                "Chapter `{}` must be a single `.md` or `.ipynb` file in the same directory",
                entry.value
            ),
            Some(loc(manifest_src, entry.span.start, entry.span.end)),
            Vec::new(),
        ));
        return None;
    }
    let ch_rel = format!("{parent_dir_rel}/{fname}");
    if !seen_files.insert(ch_rel.to_ascii_lowercase()) {
        diags.push(make_diag(
            "E0002",
            Severity::Error,
            "duplicate_chapter_file",
            BTreeMap::from([("file".into(), ch_rel.clone())]),
            format!("Chapter file `{ch_rel}` is referenced more than once"),
            Some(loc(manifest_src, entry.span.start, entry.span.end)),
            Vec::new(),
        ));
        return None;
    }
    let stem = fname
        .strip_suffix(".md")
        .or_else(|| fname.strip_suffix(".ipynb"))
        .unwrap_or(fname)
        .to_owned();
    Some((ch_rel, fname.to_owned(), stem))
}

#[allow(clippy::too_many_arguments)]
fn compile_atomic_chapter(
    project_root: &Path,
    canon_root: &Path,
    ch_rel: &str,
    fname: &str,
    stem: &str,
    engine_cfg: &EngineConfig,
    book_config: &Config,
    execute: bool,
    no_cache: bool,
    assets: &mut AssetStore,
    diags: &mut Vec<EngineDiagnosticV3>,
) -> Option<(ChapterIr, ChapterExtra)> {
    let ch_rel = ch_rel.to_owned();
    let raw = match read_safe_utf8(project_root, canon_root, &ch_rel) {
        Ok(s) => s,
        Err(d) => {
            diags.push(from_core_diag(&d, "missing_chapter_file", BTreeMap::new()));
            return None;
        }
    };

    if fname.ends_with(".ipynb") {
        let ch_id = format!("ch-{}", sanitize_id_part(stem));
        let peek_title = peek_notebook_h1(&raw).unwrap_or_else(|| stem.to_owned());
        let sec_input = Section {
            id: format!("sec-{ch_id}-1"),
            title: peek_title.clone(),
            source: ch_rel.clone(),
        };
        let (sec_ir, nb_diags) = compile_notebook_section(
            &sec_input,
            &raw,
            book_config,
            project_root,
            canon_root,
            execute,
            no_cache,
            assets,
            false,
        );
        push_core_diags(&nb_diags, diags);
        let mut ch_title = peek_title;
        let mut ch_title_inlines: Option<Vec<InlineIrV3>> = None;
        let mut body_blocks = sec_ir.blocks;
        if let Some(first) = body_blocks.first()
            && let BlockKind::Heading {
                level: 1, children, ..
            } = &first.value
        {
            let h1_text = plain_inline_text(children).trim().to_owned();
            if !h1_text.is_empty() {
                ch_title = h1_text;
                ch_title_inlines = inlines_to_title_v3(children);
                body_blocks.remove(0);
            }
        }
        if ch_title_inlines.is_none() {
            ch_title_inlines = parse_title_inlines_v3(&ch_title, &ch_rel, 0);
        }
        let sections = split_lowered_nb_sections(&ch_id, &ch_rel, &ch_title, body_blocks);
        return Some((
            ChapterIr {
                id: ch_id,
                title: ch_title,
                tags: Vec::new(),
                sections,
            },
            ChapterExtra {
                slug: stem.to_owned(),
                source: ch_rel,
                source_kind: SourceKindV3::Notebook,
                tags: Vec::new(),
                summary: None,
                title_inlines: ch_title_inlines,
            },
        ));
    }

    // Markdown atomic chapter
    let src = SourceFile::new(&ch_rel, raw);
    let doc = parse_with_frontmatter(&src, &book_config.environments);
    push_parse_diags(&doc, diags);
    let mut fm_diags = Vec::new();
    let mut fm_title: Option<SpannedScalar> = None;
    let mut explicit_id: Option<String> = None;
    let mut tags: Vec<String> = Vec::new();
    let mut summary: Option<String> = None;

    if let Some(fm) = doc.frontmatter.as_ref() {
        check_book_child_keys(fm, CHAPTER_KEYS, &src, diags);
        if fm.get_bool("draft", &src, &mut fm_diags).unwrap_or(false) && !engine_cfg.include_drafts
        {
            push_core_diags(&fm_diags, diags);
            return None;
        }
        fm_title = fm.get_string("title", &src, &mut fm_diags);
        if let Some(id_sc) = fm.get_string("id", &src, &mut fm_diags) {
            explicit_id = validate_id_scalar(&id_sc, &src, diags);
        }
        tags = extract_tags(fm, &src, &mut fm_diags, diags);
        summary = fm
            .get_string("summary", &src, &mut fm_diags)
            .map(|s| s.value);
    }
    push_core_diags(&fm_diags, diags);

    let nodes = &doc.parsed.ast.blocks;
    reject_includes(nodes, &src, diags);

    // Chapter MUST start with a top-level `#` H1.
    let (h1_text, h1_children, h1_attrs, h1_span) = match nodes.first() {
        Some(AstNode {
            span,
            value:
                Block::Heading {
                    level: 1,
                    children,
                    attrs,
                },
        }) => {
            let text = plain_inline_text(children).trim().to_owned();
            if text.is_empty() {
                diags.push(make_diag(
                    "E0105",
                    Severity::Error,
                    "empty_chapter_h1",
                    BTreeMap::from([("file".into(), ch_rel.clone())]),
                    format!("Chapter `{ch_rel}` H1 heading cannot be empty"),
                    Some(loc(&src, span.start, span.end)),
                    Vec::new(),
                ));
                return None;
            }
            (text, children.as_slice(), attrs.as_slice(), span.clone())
        }
        _ => {
            diags.push(make_diag(
                "E0105",
                Severity::Error,
                "missing_chapter_h1",
                BTreeMap::from([("file".into(), ch_rel.clone())]),
                format!("Chapter `{ch_rel}` must start with a level-1 `#` heading"),
                Some(loc(&src, doc.body_start, doc.body_start)),
                Vec::new(),
            ));
            return None;
        }
    };

    // Optional frontmatter `title` MUST match `#` H1 if supplied.
    if let Some(ft) = &fm_title
        && !titles_match_inline(&ft.value, h1_children)
    {
        diags.push(make_diag(
            "E0105",
            Severity::Error,
            "title_mismatch",
            BTreeMap::from([
                ("frontmatter_title".into(), ft.value.trim().to_owned()),
                ("heading_title".into(), h1_text.clone()),
            ]),
            format!(
                "Chapter H1 `{h1_text}` does not match frontmatter title `{}`",
                ft.value.trim()
            ),
            Some(loc(&src, h1_span.start, h1_span.end)),
            vec![RelatedLocationV3 {
                key: "frontmatter_title_declared_here".into(),
                params: BTreeMap::from([("title".into(), ft.value.trim().to_owned())]),
                fallback_message: format!("Frontmatter title `{}` declared here", ft.value.trim()),
                location: loc(&src, ft.span.start, ft.span.end),
            }],
        ));
    }

    let h1_id = extract_id(h1_attrs).map(|(id, _)| id);
    let ch_id = explicit_id
        .or(h1_id)
        .unwrap_or_else(|| format!("ch-{}", sanitize_id_part(stem)));
    let ch_title_inlines = inlines_to_title_v3(h1_children);

    // Partition remaining blocks at top-level `##` H2 (forbid a second top-level `#` H1).
    let rest = &nodes[1..];
    let mut sections_ir: Vec<SectionIr> = Vec::new();
    let mut intro_start = 0usize;
    let mut cur_id = format!("auto-intro-{ch_id}");
    let mut cur_title = h1_text.clone();
    let mut cur_title_inlines: &[Inline] = &[];
    let mut cur_heading: Option<&SourceSpan> = None;
    let mut sec_ordinal = 0usize;

    for (idx, node) in rest.iter().enumerate() {
        match &node.value {
            Block::Heading { level: 1, .. } => {
                diags.push(make_diag(
                    "E0105",
                    Severity::Error,
                    "duplicate_chapter_h1",
                    BTreeMap::from([("file".into(), ch_rel.clone())]),
                    format!("Chapter `{ch_rel}` cannot contain a second level-1 `#` heading"),
                    Some(loc(&src, node.span.start, node.span.end)),
                    Vec::new(),
                ));
            }
            Block::Heading {
                level: 2,
                children,
                attrs,
            } => {
                // Flush previous slice (intro only if non-empty, section always).
                let body = &rest[intro_start..idx];
                if !cur_id.starts_with("auto-intro-") || !body.is_empty() {
                    let (sec, l_diags) = lower_section(
                        SectionSlice {
                            input: Section {
                                id: cur_id.clone(),
                                title: cur_title.clone(),
                                source: ch_rel.clone(),
                            },
                            heading: cur_heading,
                            title_inlines: cur_title_inlines,
                            body,
                        },
                        book_config,
                        project_root,
                        canon_root,
                        assets,
                    );
                    push_core_diags(&l_diags, diags);
                    sections_ir.push(sec);
                }
                sec_ordinal += 1;
                let sec_title = plain_inline_text(children).trim().to_owned();
                let sec_id = extract_id(attrs)
                    .map(|(id, _)| id)
                    .unwrap_or_else(|| format!("sec-{ch_id}-{sec_ordinal}"));
                cur_id = sec_id;
                cur_title = sec_title;
                cur_title_inlines = children.as_slice();
                cur_heading = Some(&node.span);
                intro_start = idx + 1;
            }
            _ => {}
        }
    }
    let tail = &rest[intro_start..];
    if !cur_id.starts_with("auto-intro-") || !tail.is_empty() || sections_ir.is_empty() {
        let (sec, l_diags) = lower_section(
            SectionSlice {
                input: Section {
                    id: cur_id,
                    title: cur_title,
                    source: ch_rel.clone(),
                },
                heading: cur_heading,
                title_inlines: cur_title_inlines,
                body: tail,
            },
            book_config,
            project_root,
            canon_root,
            assets,
        );
        push_core_diags(&l_diags, diags);
        sections_ir.push(sec);
    }

    Some((
        ChapterIr {
            id: ch_id,
            title: h1_text,
            tags: tags.clone(),
            sections: sections_ir,
        },
        ChapterExtra {
            slug: stem.to_owned(),
            source: ch_rel,
            source_kind: SourceKindV3::Markdown,
            tags,
            summary,
            title_inlines: ch_title_inlines,
        },
    ))
}

fn discover_blog(
    project_root: &Path,
    canon_root: &Path,
    slug: &str,
    engine_cfg: &EngineConfig,
    base_config: &Config,
    assets: &mut AssetStore,
    diags: &mut Vec<EngineDiagnosticV3>,
) -> Option<StagedWork> {
    let blog_dir_rel = format!("blogs/{slug}");
    let index_rel = format!("{blog_dir_rel}/index.md");
    let raw = match read_safe_utf8(project_root, canon_root, &index_rel) {
        Ok(s) => s,
        Err(d) => {
            diags.push(from_core_diag(&d, "missing_blog_index", BTreeMap::new()));
            return None;
        }
    };
    let src = SourceFile::new(&index_rel, raw);
    let doc = parse_with_frontmatter(&src, &base_config.environments);
    push_parse_diags(&doc, diags);
    let Some(fm) = doc.frontmatter.as_ref() else {
        diags.push(make_diag(
            "E0002",
            Severity::Error,
            "missing_frontmatter",
            BTreeMap::from([("file".into(), index_rel.clone())]),
            format!("Blog post `{index_rel}` must start with YAML frontmatter"),
            Some(loc(&src, 0, 0)),
            Vec::new(),
        ));
        return None;
    };
    check_unknown_keys(fm, BLOG_KEYS, &src, diags);
    let mut fm_diags = Vec::new();
    let title = match fm.get_string("title", &src, &mut fm_diags) {
        Some(t) if !t.value.trim().is_empty() => t,
        _ => {
            push_core_diags(&fm_diags, diags);
            diags.push(make_diag(
                "E0002",
                Severity::Error,
                "missing_frontmatter_field",
                BTreeMap::from([("field".into(), "title".into())]),
                format!("Blog post `{index_rel}` is missing required `title`"),
                Some(loc(&src, fm.block_span.start, fm.block_span.end)),
                Vec::new(),
            ));
            return None;
        }
    };
    let draft = fm.get_bool("draft", &src, &mut fm_diags).unwrap_or(false);
    if draft && !engine_cfg.include_drafts {
        push_core_diags(&fm_diags, diags);
        return None;
    }

    let work_id = match fm.get_string("id", &src, &mut fm_diags) {
        Some(s) => validate_id_scalar(&s, &src, diags)?,
        None => validate_slug_id(slug, &src, diags)?,
    };
    let author = fm
        .get_string("author", &src, &mut fm_diags)
        .map(|s| s.value);
    let lang = extract_work_lang(fm, &src, &mut fm_diags, diags);
    let date = fm.get_string("date", &src, &mut fm_diags);
    let updated = fm.get_string("updated", &src, &mut fm_diags);
    validate_dates(date.as_ref(), updated.as_ref(), &src, diags);
    let tags = extract_tags(fm, &src, &mut fm_diags, diags);
    let mut invalid = |span: &SourceSpan, message: &str| {
        diags.push(make_diag(
            "E0002",
            Severity::Error,
            "invalid_blog_option",
            BTreeMap::new(),
            message.into(),
            Some(loc(&src, span.start, span.end)),
            vec![],
        ))
    };
    let summary = fm
        .get_string("summary", &src, &mut fm_diags)
        .map(|s| s.value);
    let description = fm.get_string("description", &src, &mut fm_diags);
    if let Some(d) = &description
        && (d.value.trim().is_empty()
            || summary.as_ref().is_some_and(|s| s.trim() != d.value.trim()))
    {
        invalid(
            &d.span,
            "description must be nonempty and agree with summary",
        );
    }
    let summary = summary.or_else(|| description.map(|d| d.value.trim().to_owned()));
    let mut categories = Vec::new();
    if let Some((items, span)) = fm.get_string_list("categories", true, &src, &mut fm_diags) {
        if items.is_empty() {
            invalid(&span, "Empty category path");
        }
        for item in items {
            let label = item.value.trim();
            if label.is_empty() || label.starts_with('[') || label.ends_with(']') {
                invalid(&item.span, "Invalid category component");
            }
            categories.push(label.to_owned());
        }
    }
    let series = fm.get_string("series", &src, &mut fm_diags).map(|s| {
        if s.value.trim().is_empty() {
            invalid(&s.span, "Empty series");
        }
        s.value.trim().to_owned()
    });
    let order = fm.get_string("seriesOrder", &src, &mut fm_diags);
    let order_loc = order.as_ref().map(|o| loc(&src, o.span.start, o.span.end));
    let series_order = order.and_then(|o| {
        let value = o.value.parse::<u32>().ok().filter(|n| *n > 0);
        if value.is_none() || series.is_none() {
            invalid(
                &o.span,
                "seriesOrder requires a series and a positive integer",
            );
        }
        value
    });
    let options = BlogOptionsV3 {
        categories,
        series,
        series_order,
        pinned: fm.get_bool("pinned", &src, &mut fm_diags).unwrap_or(false),
        show_toc: fm.get_bool("toc", &src, &mut fm_diags).unwrap_or(true),
        comments: fm.get_bool("comments", &src, &mut fm_diags),
    };
    let cover = fm.get_string("cover", &src, &mut fm_diags).filter(|c| {
        let valid = c.value.starts_with("assets/")
            && !c.value.contains('\\')
            && !c.value.split('/').any(|p| p == "..");
        if !valid {
            invalid(&c.span, "Blog cover must be under assets/");
        }
        valid
    });
    let cover_asset_id = cover.and_then(|c| {
        match assets.load_image(project_root, canon_root, &index_rel, &c.value, &c.span) {
            Ok(id) => Some(strip_assets_prefix(&id)),
            Err(d) => {
                diags.push(from_core_diag(&d, "invalid_asset", BTreeMap::new()));
                None
            }
        }
    });
    let bib_sources = extract_bib_sources(
        fm,
        &blog_dir_rel,
        &engine_cfg.bibliography.sources,
        &src,
        &mut fm_diags,
    );
    push_core_diags(&fm_diags, diags);

    let nodes = &doc.parsed.ast.blocks;
    reject_includes(nodes, &src, diags);

    // Blog MUST start with `#` H1 matching Frontmatter `title`!
    let (body_nodes, title_inlines) = match nodes.first() {
        Some(AstNode {
            span,
            value: Block::Heading {
                level: 1, children, ..
            },
        }) => {
            let h1_text = plain_inline_text(children).trim().to_owned();
            if !titles_match_inline(&title.value, children) {
                diags.push(make_diag(
                    "E0105",
                    Severity::Error,
                    "title_mismatch",
                    BTreeMap::from([
                        ("frontmatter_title".into(), title.value.trim().to_owned()),
                        ("heading_title".into(), h1_text.clone()),
                    ]),
                    format!(
                        "Blog H1 `{h1_text}` does not match frontmatter title `{}`",
                        title.value.trim()
                    ),
                    Some(loc(&src, span.start, span.end)),
                    vec![RelatedLocationV3 {
                        key: "frontmatter_title_declared_here".into(),
                        params: BTreeMap::from([("title".into(), title.value.trim().to_owned())]),
                        fallback_message: format!(
                            "Frontmatter title `{}` declared here",
                            title.value.trim()
                        ),
                        location: loc(&src, title.span.start, title.span.end),
                    }],
                ));
            }
            (&nodes[1..], inlines_to_title_v3(children))
        }
        _ => {
            diags.push(make_diag(
                "E0105",
                Severity::Error,
                "missing_blog_h1",
                BTreeMap::from([
                    ("file".into(), index_rel.clone()),
                    ("frontmatter_title".into(), title.value.trim().to_owned()),
                ]),
                format!(
                    "Blog post `{index_rel}` must start with `# {}` matching its frontmatter title",
                    title.value.trim()
                ),
                Some(loc(&src, doc.body_start, doc.body_start)),
                vec![RelatedLocationV3 {
                    key: "frontmatter_title_declared_here".into(),
                    params: BTreeMap::from([("title".into(), title.value.trim().to_owned())]),
                    fallback_message: format!(
                        "Frontmatter title `{}` declared here",
                        title.value.trim()
                    ),
                    location: loc(&src, title.span.start, title.span.end),
                }],
            ));
            (
                nodes.as_slice(),
                parse_title_inlines_v3(&title.value, &index_rel, title.span.start),
            )
        }
    };

    let mut post_config = base_config.clone();
    post_config.project.title = title.value.clone();
    post_config.bibliography.sources = bib_sources.clone();
    post_config.publication = Some(Publication {
        id: work_id.clone(),
        title: title.value.clone(),
        description: summary.clone().unwrap_or_default(),
        tags: tags.clone(),
        authors: author.iter().cloned().collect(),
        date: date.as_ref().map(|d| d.value.clone()),
        updated: updated.as_ref().map(|u| u.value.clone()),
        article: true,
        about: false,
        prefix: format!("blogs/{slug}"),
        ..Publication::default()
    });

    let (sec_ir, l_diags) = lower_section(
        SectionSlice {
            input: Section {
                id: POST_SECTION_ID.to_owned(),
                title: title.value.clone(),
                source: index_rel.clone(),
            },
            heading: None,
            title_inlines: &[],
            body: body_nodes,
        },
        &post_config,
        project_root,
        canon_root,
        assets,
    );
    push_core_diags(&l_diags, diags);

    Some(StagedWork {
        id: work_id,
        slug: slug.to_owned(),
        meta: WorkMetaV3 {
            title: title.value.clone(),
            title_inlines,
            subtitle: None,
            author,
            lang,
            date: date.map(|d| d.value),
            updated: updated.map(|u| u.value),
            tags,
            summary,
            cover_asset_id,
            draft,
        },
        kind: StagedWorkKind::Blog {
            source: index_rel,
            options,
            order_loc,
        },
        book_ir: BookIr {
            schema_version: 2,
            parts: vec![PartIr {
                id: POST_PART.to_owned(),
                title: title.value.clone(),
                chapters: vec![ChapterIr {
                    id: "ch-texel-post".to_owned(),
                    title: title.value,
                    tags: Vec::new(),
                    sections: vec![sec_ir],
                }],
            }],
        },
        config: post_config,
        bib_sources,
        bib_scope: BibliographyScope::Book,
    })
}

fn discover_about(
    project_root: &Path,
    canon_root: &Path,
    engine_cfg: &EngineConfig,
    base_config: &Config,
    assets: &mut AssetStore,
    diags: &mut Vec<EngineDiagnosticV3>,
) -> Option<StagedWork> {
    let about_dir_index = project_root.join("about").join("index.md");
    let about_root_file = project_root.join("about.md");
    let rel = match (about_dir_index.exists(), about_root_file.exists()) {
        (true, true) => {
            diags.push(make_diag(
                "E0002",
                Severity::Error,
                "duplicate_about_source",
                BTreeMap::new(),
                "Found both `about/index.md` and `about.md`; keep only one".into(),
                None,
                Vec::new(),
            ));
            return None;
        }
        (true, false) => "about/index.md",
        (false, true) => "about.md",
        (false, false) => return None,
    };

    let raw = match read_safe_utf8(project_root, canon_root, rel) {
        Ok(s) => s,
        Err(d) => {
            diags.push(from_core_diag(&d, "invalid_about_source", BTreeMap::new()));
            return None;
        }
    };
    let src = SourceFile::new(rel, raw);
    let doc = parse_with_frontmatter(&src, &base_config.environments);
    push_parse_diags(&doc, diags);
    let mut fm_diags = Vec::new();
    let mut fm_title: Option<SpannedScalar> = None;
    let mut bib_sources = engine_cfg.bibliography.sources.clone();
    if let Some(fm) = doc.frontmatter.as_ref() {
        check_unknown_keys(fm, ABOUT_KEYS, &src, diags);
        if fm.get_bool("draft", &src, &mut fm_diags).unwrap_or(false) && !engine_cfg.include_drafts
        {
            push_core_diags(&fm_diags, diags);
            return None;
        }
        fm_title = fm.get_string("title", &src, &mut fm_diags);
        let parent = if rel == "about/index.md" { "about" } else { "" };
        bib_sources = extract_bib_sources(
            fm,
            parent,
            &engine_cfg.bibliography.sources,
            &src,
            &mut fm_diags,
        );
    }
    push_core_diags(&fm_diags, diags);

    let nodes = &doc.parsed.ast.blocks;
    reject_includes(nodes, &src, diags);

    let (explicit_title, title_inlines, body_nodes) = match (fm_title, nodes.first()) {
        (
            Some(ft),
            Some(AstNode {
                span,
                value: Block::Heading {
                    level: 1, children, ..
                },
            }),
        ) => {
            let h1 = plain_inline_text(children).trim().to_owned();
            if !titles_match_inline(&ft.value, children) {
                diags.push(make_diag(
                    "E0105",
                    Severity::Error,
                    "title_mismatch",
                    BTreeMap::from([
                        ("frontmatter_title".into(), ft.value.trim().to_owned()),
                        ("heading_title".into(), h1.clone()),
                    ]),
                    format!(
                        "About H1 `{h1}` does not match frontmatter title `{}`",
                        ft.value.trim()
                    ),
                    Some(loc(&src, span.start, span.end)),
                    vec![RelatedLocationV3 {
                        key: "frontmatter_title_declared_here".into(),
                        params: BTreeMap::from([("title".into(), ft.value.trim().to_owned())]),
                        fallback_message: format!(
                            "Frontmatter title `{}` declared here",
                            ft.value.trim()
                        ),
                        location: loc(&src, ft.span.start, ft.span.end),
                    }],
                ));
            }
            (
                Some(ft.value.trim().to_owned()),
                inlines_to_title_v3(children),
                &nodes[1..],
            )
        }
        (Some(ft), _) => (
            Some(ft.value.trim().to_owned()),
            parse_title_inlines_v3(&ft.value, rel, ft.span.start),
            nodes.as_slice(),
        ),
        (
            None,
            Some(AstNode {
                value: Block::Heading {
                    level: 1, children, ..
                },
                ..
            }),
        ) => {
            let h1 = plain_inline_text(children).trim().to_owned();
            (
                if h1.is_empty() { None } else { Some(h1) },
                inlines_to_title_v3(children),
                &nodes[1..],
            )
        }
        (None, _) => (None, None, nodes.as_slice()),
    };

    let display_title = explicit_title.clone().unwrap_or_else(|| "About".to_owned());
    let mut about_cfg = base_config.clone();
    about_cfg.project.title = display_title.clone();
    about_cfg.bibliography.sources = bib_sources.clone();
    about_cfg.publication = Some(Publication {
        id: "about".to_owned(),
        title: display_title.clone(),
        article: false,
        about: true,
        prefix: "about".to_owned(),
        ..Publication::default()
    });

    let (sec_ir, l_diags) = lower_section(
        SectionSlice {
            input: Section {
                id: POST_SECTION_ID.to_owned(),
                title: display_title.clone(),
                source: rel.to_owned(),
            },
            heading: None,
            title_inlines: &[],
            body: body_nodes,
        },
        &about_cfg,
        project_root,
        canon_root,
        assets,
    );
    push_core_diags(&l_diags, diags);

    Some(StagedWork {
        id: "about".to_owned(),
        slug: "about".to_owned(),
        meta: WorkMetaV3 {
            title: display_title.clone(),
            title_inlines,
            ..WorkMetaV3::default()
        },
        kind: StagedWorkKind::About {
            source: rel.to_owned(),
            explicit_title,
        },
        book_ir: BookIr {
            schema_version: 2,
            parts: vec![PartIr {
                id: POST_PART.to_owned(),
                title: display_title.clone(),
                chapters: vec![ChapterIr {
                    id: "ch-texel-about".to_owned(),
                    title: display_title,
                    tags: Vec::new(),
                    sections: vec![sec_ir],
                }],
            }],
        },
        config: about_cfg,
        bib_sources,
        bib_scope: BibliographyScope::Book,
    })
}

// ---------------------------------------------------------------------------
// Assemble Pure IR v3, GraphV3, SearchIndexV3
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
fn assemble_v3_artifacts(
    project_root: &Path,
    canon_root: &Path,
    config_hash: &str,
    max_local_nodes: usize,
    compiled_macros: &CompiledMathMacros,
    resolved_works: &[(StagedWork, ResolvedBook, BibV3Resolution)],
    resolved_about: Option<&(StagedWork, ResolvedBook, BibV3Resolution)>,
    diags: &mut Vec<EngineDiagnosticV3>,
) -> (SiteIrV3, GraphV3, SearchIndexV3) {
    let math_expander = MathExpanderCtx::new(project_root, canon_root, compiled_macros);
    // 1. Build global logical symbol lookup table (qualified ID -> SymbolEntryV3).
    let mut global_symbols: BTreeMap<String, SymbolEntryV3> = BTreeMap::new();
    let mut local_to_qualified: BTreeMap<(String, String), SymbolEntryV3> = BTreeMap::new();

    for (work, resolved, _) in resolved_works.iter().chain(resolved_about) {
        let page_map = build_section_page_map(work);
        for sym in resolved.symbols.values() {
            if sym.id.contains("::") {
                continue;
            }
            let page_id = resolve_logical_page(work, sym, &page_map);
            let anchor = sym.id.clone();
            let qid = format!("{}::{}", work.id, sym.id);
            let entry = SymbolEntryV3 {
                id: qid.clone(),
                work_id: work.id.clone(),
                local_id: sym.id.clone(),
                page_id,
                anchor,
                kind: sym.kind.clone(),
                title: sym.title.clone(),
                number: sym.number.clone(),
            };
            global_symbols.insert(qid, entry.clone());
            local_to_qualified.insert((work.id.clone(), sym.id.clone()), entry);
        }
    }

    // 2. Convert every work and about page into IR v3, collecting backlinks, previews, tags, graph, search.
    let mut works_v3: Vec<WorkIrV3> = Vec::with_capacity(resolved_works.len());
    let mut tag_map: BTreeMap<String, Vec<TagTargetV3>> = BTreeMap::new();
    let mut backlinks: BTreeMap<String, Vec<BacklinkItemV3>> = BTreeMap::new();
    let mut previews: BTreeMap<String, PreviewIrV3> = BTreeMap::new();
    let mut graph_nodes: BTreeMap<String, GraphNodeV3> = BTreeMap::new();
    let mut graph_edges: BTreeMap<(String, String, String), usize> = BTreeMap::new();
    let mut search_items: Vec<SearchItemV3> = Vec::new();

    for (work, resolved, bib_v3) in resolved_works {
        let ctx = ConvertCtx {
            work_id: &work.id,
            numbers: &resolved.numbers,
            refs_by_occ: resolved
                .refs
                .iter()
                .map(|r| (r.occurrence.as_str(), r))
                .collect(),
            bib_v3,
            global_symbols: &global_symbols,
            local_to_qualified: &local_to_qualified,
            math_expander: &math_expander,
        };

        match &work.kind {
            StagedWorkKind::Book {
                has_parts,
                intro_blocks,
                part_intros,
                part_slugs,
                chapter_meta,
                appendix_ids,
            } => {
                for tag in &work.meta.tags {
                    tag_map.entry(tag.clone()).or_default().push(TagTargetV3 {
                        kind: "book".into(),
                        work_id: work.id.clone(),
                        page_id: "index".into(),
                        title: work.meta.title.clone(),
                        book_title: None,
                        date: work.meta.date.clone(),
                    });
                }

                let intro_v3 = convert_blocks(
                    intro_blocks,
                    &format!("auto-book-intro-{}", work.id),
                    &ctx,
                    &mut previews,
                    &work.id,
                    "index",
                );

                let mut parts_v3 = Vec::new();
                let mut flat_chapters_v3 = Vec::new();
                let mut appendices_v3 = Vec::new();

                for part in &resolved.book.parts {
                    let is_appendix_part = part.id == BACK_PART;
                    let part_num = resolved.numbers.get(&format!("part:{}", part.id)).cloned();
                    let mut chs_v3 = Vec::new();

                    for ch in &part.chapters {
                        let extra = chapter_meta.get(&ch.id);
                        let ch_num = resolved.numbers.get(&format!("ch:{}", ch.id)).cloned();
                        let (ch_v3, ch_search) = convert_chapter(
                            ch,
                            ch_num,
                            extra,
                            &work.id,
                            &work.meta.title,
                            bib_v3,
                            &ctx,
                            &mut previews,
                            &mut backlinks,
                        );
                        for tag in &ch_v3.tags {
                            tag_map.entry(tag.clone()).or_default().push(TagTargetV3 {
                                kind: "chapter".into(),
                                work_id: work.id.clone(),
                                page_id: ch_v3.id.clone(),
                                title: ch_v3.title.clone(),
                                book_title: Some(work.meta.title.clone()),
                                date: work.meta.date.clone(),
                            });
                        }
                        search_items.extend(ch_search);
                        if is_appendix_part || appendix_ids.contains(&ch.id) {
                            appendices_v3.push(ch_v3);
                        } else {
                            chs_v3.push(ch_v3);
                        }
                    }

                    if *has_parts && !is_appendix_part {
                        let p_intro = part_intros
                            .get(&part.id)
                            .map(|blks| {
                                convert_blocks(
                                    blks,
                                    &format!("auto-part-intro-{}", part.id),
                                    &ctx,
                                    &mut previews,
                                    &work.id,
                                    &part.id,
                                )
                            })
                            .unwrap_or_default();
                        let part_slug = part_slugs
                            .get(&part.id)
                            .cloned()
                            .unwrap_or_else(|| part.id.clone());
                        let part_title_inlines =
                            math_expander.expand_inline_v3_opt(parse_title_inlines_v3(
                                &part.title,
                                &format!("books/{}/{part_slug}/index.md", work.slug),
                                0,
                            ));
                        parts_v3.push(PartIrV3 {
                            id: part.id.clone(),
                            slug: part_slug,
                            title: part.title.clone(),
                            title_inlines: part_title_inlines,
                            number: part_num,
                            intro_blocks: p_intro,
                            chapters: chs_v3,
                        });
                    } else if !is_appendix_part {
                        flat_chapters_v3.extend(chs_v3);
                    }
                }

                // Register bibliography previews & search items
                register_bib_previews_and_graph(
                    &work.id,
                    "references",
                    &bib_v3.book_entries,
                    &mut previews,
                    &mut graph_nodes,
                    &mut search_items,
                );
                for (ch_id, entries) in &bib_v3.chapter_entries {
                    register_bib_previews_and_graph(
                        &work.id,
                        ch_id,
                        entries,
                        &mut previews,
                        &mut graph_nodes,
                        &mut search_items,
                    );
                }

                let (book_word_count, book_reading_minutes) = parts_v3
                    .iter()
                    .flat_map(|p| p.chapters.iter())
                    .chain(flat_chapters_v3.iter())
                    .chain(appendices_v3.iter())
                    .fold((0usize, 0usize), |(wc, mins), ch| {
                        (wc + ch.word_count, mins + ch.reading_minutes)
                    });

                let mut book_meta = work.meta.clone();
                book_meta.title_inlines =
                    math_expander.expand_inline_v3_opt(book_meta.title_inlines);
                works_v3.push(WorkIrV3::Book(BookWorkIrV3 {
                    id: work.id.clone(),
                    slug: work.slug.clone(),
                    meta: book_meta,
                    word_count: book_word_count,
                    reading_minutes: book_reading_minutes,
                    intro_blocks: intro_v3,
                    has_parts: *has_parts,
                    parts: parts_v3,
                    chapters: flat_chapters_v3,
                    appendices: appendices_v3,
                    bibliography: bib_v3.book_entries.clone(),
                }));
            }
            StagedWorkKind::Blog {
                source, options, ..
            } => {
                for tag in &work.meta.tags {
                    tag_map.entry(tag.clone()).or_default().push(TagTargetV3 {
                        kind: "blog".into(),
                        work_id: work.id.clone(),
                        page_id: "blog".into(),
                        title: work.meta.title.clone(),
                        book_title: None,
                        date: work.meta.date.clone(),
                    });
                }
                let sec = &resolved.book.parts[0].chapters[0].sections[0];
                let blocks_v3 =
                    convert_blocks(&sec.blocks, &sec.id, &ctx, &mut previews, &work.id, "blog");
                collect_block_backlinks(
                    &sec.blocks,
                    &sec.id,
                    &work.id,
                    "blog",
                    &work.meta.title,
                    &ctx,
                    &mut backlinks,
                );
                let toc = extract_toc_from_blocks(&blocks_v3);
                let (wc, mins) = count_words_in_blocks(&blocks_v3);
                let plain = plain_text_of_v3_blocks(&blocks_v3);
                search_items.push(SearchItemV3 {
                    id: format!("{}::blog", work.id),
                    work_id: work.id.clone(),
                    page_id: "blog".into(),
                    anchor: "top".into(),
                    kind: "blog".into(),
                    number: None,
                    title: work.meta.title.clone(),
                    text: plain,
                    context: None,
                    tags: work.meta.tags.clone(),
                });
                register_bib_previews_and_graph(
                    &work.id,
                    "blog",
                    &bib_v3.book_entries,
                    &mut previews,
                    &mut graph_nodes,
                    &mut search_items,
                );
                let mut blog_meta = work.meta.clone();
                blog_meta.title_inlines =
                    math_expander.expand_inline_v3_opt(blog_meta.title_inlines);
                works_v3.push(WorkIrV3::Blog(BlogWorkIrV3 {
                    options: options.clone(),
                    id: work.id.clone(),
                    slug: work.slug.clone(),
                    meta: blog_meta,
                    source: source.clone(),
                    word_count: wc,
                    reading_minutes: mins,
                    toc,
                    blocks: blocks_v3,
                    bibliography: bib_v3.book_entries.clone(),
                }));
            }
            StagedWorkKind::About { .. } => {}
        }

        // Merge work graph nodes and edges into global GraphV3 (logical IDs, ZERO `.html` hrefs).
        merge_work_graph(
            work,
            resolved,
            &global_symbols,
            &mut graph_nodes,
            &mut graph_edges,
        );
    }

    // Convert optional About page
    let about_v3 = resolved_about.map(|(about, resolved, bib_v3)| {
        let ctx = ConvertCtx {
            work_id: &about.id,
            numbers: &resolved.numbers,
            refs_by_occ: resolved
                .refs
                .iter()
                .map(|r| (r.occurrence.as_str(), r))
                .collect(),
            bib_v3,
            global_symbols: &global_symbols,
            local_to_qualified: &local_to_qualified,
            math_expander: &math_expander,
        };
        let sec = &resolved.book.parts[0].chapters[0].sections[0];
        let blocks_v3 = convert_blocks(
            &sec.blocks,
            &sec.id,
            &ctx,
            &mut previews,
            &about.id,
            "about",
        );
        collect_block_backlinks(
            &sec.blocks,
            &sec.id,
            &about.id,
            "about",
            &about.meta.title,
            &ctx,
            &mut backlinks,
        );
        let toc = extract_toc_from_blocks(&blocks_v3);
        let (wc, mins) = count_words_in_blocks(&blocks_v3);
        merge_work_graph(
            about,
            resolved,
            &global_symbols,
            &mut graph_nodes,
            &mut graph_edges,
        );
        let (source, explicit_title) = match &about.kind {
            StagedWorkKind::About {
                source,
                explicit_title,
            } => (source.clone(), explicit_title.clone()),
            _ => ("about/index.md".into(), None),
        };
        AboutIrV3 {
            title: explicit_title,
            title_inlines: math_expander.expand_inline_v3_opt(about.meta.title_inlines.clone()),
            source,
            word_count: wc,
            reading_minutes: mins,
            toc,
            blocks: blocks_v3,
            bibliography: bib_v3.book_entries.clone(),
        }
    });

    // Compute in/out degrees (excluding `contains`) on GraphV3 nodes.
    let mut in_deg: BTreeMap<String, usize> = BTreeMap::new();
    let mut out_deg: BTreeMap<String, usize> = BTreeMap::new();
    let mut edges_v3: Vec<GraphEdgeV3> = Vec::with_capacity(graph_edges.len());
    for ((from, to, kind), count) in graph_edges {
        if kind != "contains" {
            *out_deg.entry(from.clone()).or_default() += 1;
            *in_deg.entry(to.clone()).or_default() += 1;
        }
        edges_v3.push(GraphEdgeV3 {
            from,
            to,
            kind,
            count,
        });
    }
    let nodes_v3: Vec<GraphNodeV3> = graph_nodes
        .into_values()
        .map(|mut n| {
            n.in_degree = in_deg.get(&n.id).copied().unwrap_or(0);
            n.out_degree = out_deg.get(&n.id).copied().unwrap_or(0);
            n
        })
        .collect();

    // Sort search items deterministically by id.
    search_items.sort_by(|a, b| a.id.cmp(&b.id));
    search_items.dedup_by(|a, b| a.id == b.id);

    // Sort backlinks deterministically.
    for items in backlinks.values_mut() {
        items.sort_by(|a, b| {
            a.work_id
                .cmp(&b.work_id)
                .then(a.page_id.cmp(&b.page_id))
                .then(a.source_id.cmp(&b.source_id))
        });
    }

    // Build deterministic tag index.
    let tags: Vec<TagIndexEntryV3> = tag_map
        .into_iter()
        .map(|(tag, mut targets)| {
            targets.sort_by(|a, b| {
                a.work_id
                    .cmp(&b.work_id)
                    .then(a.page_id.cmp(&b.page_id))
                    .then(a.title.cmp(&b.title))
            });
            let slug = format!("tag-{}", &sha256_hex(tag.as_bytes())[..8]);
            TagIndexEntryV3 { tag, slug, targets }
        })
        .collect();

    let site_ir = SiteIrV3 {
        schema_version: IR_V3_SCHEMA_VERSION,
        engine_version: env!("CARGO_PKG_VERSION").to_owned(),
        config_hash: config_hash.to_owned(),
        works: works_v3,
        about: about_v3,
        tags,
        symbols: global_symbols,
        backlinks: backlinks.clone(),
        previews,
    };
    let graph = GraphV3 {
        schema_version: IR_V3_SCHEMA_VERSION,
        max_local_nodes,
        nodes: nodes_v3,
        edges: edges_v3,
        backlinks,
    };
    let search = SearchIndexV3 {
        schema_version: IR_V3_SCHEMA_VERSION,
        items: search_items,
    };
    diags.extend(math_expander.into_diags());
    (site_ir, graph, search)
}

struct MathExpanderCtx<'a> {
    project_root: &'a Path,
    canon_root: &'a Path,
    macros: &'a CompiledMathMacros,
    diags: RefCell<Vec<EngineDiagnosticV3>>,
    sources: RefCell<BTreeMap<String, Option<SourceFile>>>,
}

impl<'a> MathExpanderCtx<'a> {
    fn new(project_root: &'a Path, canon_root: &'a Path, macros: &'a CompiledMathMacros) -> Self {
        Self {
            project_root,
            canon_root,
            macros,
            diags: RefCell::new(Vec::new()),
            sources: RefCell::new(BTreeMap::new()),
        }
    }

    fn expand_tex(&self, tex: &str, span: &SourceSpan) -> String {
        if self.macros.is_empty() {
            return tex.to_owned();
        }
        match self.macros.expand(tex) {
            Ok(expanded) => expanded,
            Err(err) => {
                let primary = self.resolve_span_location(span);
                self.diags
                    .borrow_mut()
                    .push(macro_expand_error_diag(err, primary));
                tex.to_owned()
            }
        }
    }

    fn expand_inline_v3(&self, inlines: &mut [InlineIrV3]) {
        if self.macros.is_empty() {
            return;
        }
        for inline in inlines {
            match inline {
                InlineIrV3::Math { tex, span } => {
                    *tex = self.expand_tex(tex, span);
                }
                InlineIrV3::Emphasis { children }
                | InlineIrV3::Strong { children }
                | InlineIrV3::Strikethrough { children }
                | InlineIrV3::Link { children, .. } => {
                    self.expand_inline_v3(children);
                }
                _ => {}
            }
        }
    }

    fn expand_inline_v3_opt(&self, inlines: Option<Vec<InlineIrV3>>) -> Option<Vec<InlineIrV3>> {
        inlines.map(|mut items| {
            self.expand_inline_v3(&mut items);
            items
        })
    }

    fn resolve_span_location(&self, span: &SourceSpan) -> Option<SourceLocationV3> {
        if span.source.is_empty() {
            return None;
        }
        let mut cache = self.sources.borrow_mut();
        let src_opt = cache.entry(span.source.clone()).or_insert_with(|| {
            read_safe_utf8(self.project_root, self.canon_root, &span.source)
                .ok()
                .map(|text| SourceFile::new(&span.source, text))
        });
        let position = src_opt.as_ref().and_then(|src| src.position(span.start));
        Some(SourceLocationV3 {
            file: span.source.clone(),
            start: span.start,
            end: span.end,
            position,
            cell: span.cell.clone(),
        })
    }

    fn into_diags(self) -> Vec<EngineDiagnosticV3> {
        self.diags.into_inner()
    }
}

fn macro_config_error_diag(err: MacroConfigError) -> EngineDiagnosticV3 {
    match err {
        MacroConfigError::InvalidName { raw } => make_diag(
            "E0002",
            Severity::Error,
            "invalid_math_macro_name",
            BTreeMap::from([("name".into(), raw.clone())]),
            format!(
                "Invalid math macro name `{raw}`: expected an ASCII control word (letters A-Z/a-z, with optional single leading `\\`)"
            ),
            None,
            Vec::new(),
        ),
        MacroConfigError::DuplicateName { name } => make_diag(
            "E0002",
            Severity::Error,
            "duplicate_math_macro_name",
            BTreeMap::from([("name".into(), name.clone())]),
            format!(
                "Duplicate math macro definition for `\\{name}` (e.g. both `{name}` and `\\{name}` were specified)"
            ),
            None,
            Vec::new(),
        ),
        MacroConfigError::InvalidBody { name, detail } => make_diag(
            "E0002",
            Severity::Error,
            "invalid_math_macro_body",
            BTreeMap::from([
                ("name".into(), name.clone()),
                ("detail".into(), detail.clone()),
            ]),
            format!("Invalid math macro body for `\\{name}`: {detail}"),
            None,
            Vec::new(),
        ),
        MacroConfigError::Cycle { cycle } => {
            let formatted = cycle
                .iter()
                .map(|n| format!("\\{n}"))
                .collect::<Vec<_>>()
                .join(" -> ");
            make_diag(
                "E0002",
                Severity::Error,
                "math_macro_cycle",
                BTreeMap::from([("cycle".into(), formatted.clone())]),
                format!("Cyclic math macro definition detected: {formatted}"),
                None,
                Vec::new(),
            )
        }
    }
}

fn macro_expand_error_diag(
    err: MacroExpandError,
    primary: Option<SourceLocationV3>,
) -> EngineDiagnosticV3 {
    match err {
        MacroExpandError::MissingArgument {
            name,
            expected,
            found,
        } => make_diag(
            "E0107",
            Severity::Error,
            "math_macro_missing_argument",
            BTreeMap::from([
                ("name".into(), name.clone()),
                ("expected".into(), expected.to_string()),
                ("found".into(), found.to_string()),
            ]),
            format!(
                "Math macro `\\{name}` expects {expected} argument(s), but only {found} provided"
            ),
            primary,
            Vec::new(),
        ),
        MacroExpandError::UnclosedArgument { name } => make_diag(
            "E0107",
            Severity::Error,
            "math_macro_unclosed_argument",
            BTreeMap::from([("name".into(), name.clone())]),
            format!("Unclosed `{{...}}` argument while expanding math macro `\\{name}`"),
            primary,
            Vec::new(),
        ),
        MacroExpandError::ExpansionLimitExceeded { limit } => make_diag(
            "E0107",
            Severity::Error,
            "math_macro_expansion_limit",
            BTreeMap::from([("limit".into(), limit.to_string())]),
            format!(
                "Math macro expansion exceeded limit ({limit} expansions); check for recursive macro arguments"
            ),
            primary,
            Vec::new(),
        ),
    }
}

struct ConvertCtx<'a> {
    work_id: &'a str,
    numbers: &'a BTreeMap<String, String>,
    refs_by_occ: BTreeMap<&'a str, &'a ResolvedRef>,
    bib_v3: &'a BibV3Resolution,
    global_symbols: &'a BTreeMap<String, SymbolEntryV3>,
    local_to_qualified: &'a BTreeMap<(String, String), SymbolEntryV3>,
    math_expander: &'a MathExpanderCtx<'a>,
}

#[allow(clippy::too_many_arguments)]
fn convert_chapter(
    ch: &ChapterIr,
    ch_num: Option<String>,
    extra: Option<&ChapterExtra>,
    work_id: &str,
    book_title: &str,
    bib_v3: &BibV3Resolution,
    ctx: &ConvertCtx<'_>,
    previews: &mut BTreeMap<String, PreviewIrV3>,
    backlinks: &mut BTreeMap<String, Vec<BacklinkItemV3>>,
) -> (ChapterIrV3, Vec<SearchItemV3>) {
    let mut intro_blocks = Vec::new();
    let mut sections_v3 = Vec::new();
    let mut toc = Vec::new();
    let mut search_items = Vec::new();
    let mut all_text_parts = Vec::new();

    for sec in &ch.sections {
        let blocks_v3 = convert_blocks(&sec.blocks, &sec.id, ctx, previews, work_id, &ch.id);
        collect_block_backlinks(
            &sec.blocks,
            &sec.id,
            work_id,
            &ch.id,
            &sec.title,
            ctx,
            backlinks,
        );
        let sec_plain = plain_text_of_v3_blocks(&blocks_v3);
        if !sec_plain.is_empty() {
            all_text_parts.push(sec_plain.clone());
        }

        if sec.is_intro() {
            intro_blocks.extend(blocks_v3);
        } else {
            let sec_num = ctx.numbers.get(&format!("sec:{}", sec.id)).cloned();
            let sec_title_inlines = if sec.title_inlines.is_empty() {
                None
            } else {
                let mut ref_ord = 0usize;
                let mut cite_ord = 0usize;
                let converted = convert_inlines(
                    &sec.title_inlines,
                    &sec.id,
                    &mut ref_ord,
                    &mut cite_ord,
                    ctx,
                );
                rich_v3_inlines_opt(&converted)
            };
            toc.push(TocItemV3 {
                anchor: sec.id.clone(),
                level: 2,
                number: sec_num.clone(),
                title: sec.title.clone(),
                title_inlines: sec_title_inlines.clone(),
            });
            for sub in extract_toc_from_blocks(&blocks_v3) {
                if sub.level >= 3 && sub.level <= 4 {
                    toc.push(sub);
                }
            }
            search_items.push(SearchItemV3 {
                id: format!("{work_id}::{}", sec.id),
                work_id: work_id.to_owned(),
                page_id: ch.id.clone(),
                anchor: sec.id.clone(),
                kind: "section".into(),
                number: sec_num.clone(),
                title: sec.title.clone(),
                text: sec_plain,
                context: Some(format!("{book_title} / {}", ch.title)),
                tags: extra.map(|e| e.tags.clone()).unwrap_or_default(),
            });
            sections_v3.push(SectionIrV3 {
                id: sec.id.clone(),
                title: sec.title.clone(),
                title_inlines: sec_title_inlines,
                number: sec_num,
                level: 2,
                blocks: blocks_v3,
            });
        }
    }

    // Also add chapter search entry.
    let chapter_plain = all_text_parts.join("\n");
    let (wc, mins) = count_words_str(&chapter_plain);
    search_items.push(SearchItemV3 {
        id: format!("{work_id}::{}", ch.id),
        work_id: work_id.to_owned(),
        page_id: ch.id.clone(),
        anchor: ch.id.clone(),
        kind: "chapter".into(),
        number: ch_num.clone(),
        title: ch.title.clone(),
        text: chapter_plain,
        context: Some(book_title.to_owned()),
        tags: extra.map(|e| e.tags.clone()).unwrap_or_default(),
    });

    // Add explicit block symbols in this chapter to search index.
    for sec in &sections_v3 {
        collect_block_search_items(
            &sec.blocks,
            work_id,
            &ch.id,
            &format!("{book_title} / {}", ch.title),
            &mut search_items,
        );
    }

    let ch_v3 = ChapterIrV3 {
        id: ch.id.clone(),
        slug: extra
            .map(|e| e.slug.clone())
            .unwrap_or_else(|| ch.id.clone()),
        title: ch.title.clone(),
        title_inlines: ctx
            .math_expander
            .expand_inline_v3_opt(extra.and_then(|e| e.title_inlines.clone())),
        number: ch_num,
        source: extra.map(|e| e.source.clone()).unwrap_or_else(|| {
            ch.sections
                .first()
                .map(|s| s.source.clone())
                .unwrap_or_default()
        }),
        source_kind: extra
            .map(|e| e.source_kind.clone())
            .unwrap_or(SourceKindV3::Markdown),
        tags: extra
            .map(|e| e.tags.clone())
            .unwrap_or_else(|| ch.tags.clone()),
        summary: extra.and_then(|e| e.summary.clone()),
        word_count: wc,
        reading_minutes: mins,
        intro_blocks,
        sections: sections_v3,
        toc,
        bibliography: bib_v3
            .chapter_entries
            .get(&ch.id)
            .cloned()
            .unwrap_or_default(),
    };
    (ch_v3, search_items)
}

fn convert_blocks(
    blocks: &[BlockIr],
    section_id: &str,
    ctx: &ConvertCtx<'_>,
    previews: &mut BTreeMap<String, PreviewIrV3>,
    work_id: &str,
    page_id: &str,
) -> Vec<BlockIrV3> {
    let mut ref_ord = 0usize;
    let mut cite_ord = 0usize;
    convert_blocks_inner(
        blocks,
        section_id,
        &mut ref_ord,
        &mut cite_ord,
        ctx,
        previews,
        work_id,
        page_id,
    )
}

#[allow(clippy::too_many_arguments)]
fn convert_blocks_inner(
    blocks: &[BlockIr],
    section_id: &str,
    ref_ord: &mut usize,
    cite_ord: &mut usize,
    ctx: &ConvertCtx<'_>,
    previews: &mut BTreeMap<String, PreviewIrV3>,
    work_id: &str,
    page_id: &str,
) -> Vec<BlockIrV3> {
    let mut out = Vec::with_capacity(blocks.len());
    for blk in blocks {
        let converted = convert_single_block(
            blk, section_id, ref_ord, cite_ord, ctx, previews, work_id, page_id,
        );
        if let Some(id) = &blk.meta.id {
            let qid = format!("{work_id}::{id}");
            let number = ctx.numbers.get(&blk.meta.key).cloned();
            let kind = block_kind_name(&blk.value);
            previews.insert(
                qid.clone(),
                PreviewIrV3 {
                    id: qid,
                    kind: kind.to_owned(),
                    number,
                    title: blk.meta.title.clone(),
                    work_id: work_id.to_owned(),
                    page_id: page_id.to_owned(),
                    anchor: id.clone(),
                    blocks: vec![converted.clone()],
                },
            );
        }
        out.push(converted);
    }
    out
}

#[allow(clippy::too_many_arguments)]
fn convert_single_block(
    blk: &BlockIr,
    section_id: &str,
    ref_ord: &mut usize,
    cite_ord: &mut usize,
    ctx: &ConvertCtx<'_>,
    previews: &mut BTreeMap<String, PreviewIrV3>,
    work_id: &str,
    page_id: &str,
) -> BlockIrV3 {
    let mut meta = convert_meta(&blk.meta, ctx);
    match &blk.value {
        BlockKind::Paragraph { children } => BlockIrV3::Paragraph {
            inlines: convert_inlines(children, section_id, ref_ord, cite_ord, ctx),
        },
        BlockKind::Heading { level, children } => BlockIrV3::Heading {
            meta,
            level: *level,
            inlines: convert_inlines(children, section_id, ref_ord, cite_ord, ctx),
        },
        BlockKind::Environment { env, title, body } => {
            if !title.is_empty() {
                meta.title = Some(convert_inlines(title, section_id, ref_ord, cite_ord, ctx));
            }
            BlockIrV3::Environment {
                meta,
                env: env.clone(),
                body: convert_blocks_inner(
                    body, section_id, ref_ord, cite_ord, ctx, previews, work_id, page_id,
                ),
            }
        }
        BlockKind::Callout {
            callout_kind,
            title,
            fold,
            children,
        } => BlockIrV3::Callout {
            meta,
            callout_kind: *callout_kind,
            fold: *fold,
            title: convert_inlines(title, section_id, ref_ord, cite_ord, ctx),
            body: convert_blocks_inner(
                children, section_id, ref_ord, cite_ord, ctx, previews, work_id, page_id,
            ),
        },
        BlockKind::Tabs {
            sync,
            default_index,
            items,
        } => BlockIrV3::Tabs {
            meta,
            sync: sync.clone(),
            default_index: *default_index,
            items: items
                .iter()
                .map(|tab| TabItemV3 {
                    key: tab.key.clone(),
                    title: convert_inlines(&tab.title, section_id, ref_ord, cite_ord, ctx),
                    blocks: convert_blocks_inner(
                        &tab.children,
                        section_id,
                        ref_ord,
                        cite_ord,
                        ctx,
                        previews,
                        work_id,
                        page_id,
                    ),
                })
                .collect(),
        },
        BlockKind::Equation { tex, title } => {
            if !title.is_empty() {
                meta.title = Some(convert_inlines(title, section_id, ref_ord, cite_ord, ctx));
            }
            BlockIrV3::Equation {
                meta,
                tex: ctx.math_expander.expand_tex(tex, &blk.meta.span),
            }
        }
        BlockKind::Table {
            caption,
            align,
            header,
            rows,
        } => BlockIrV3::Table {
            meta,
            caption: convert_inlines(caption, section_id, ref_ord, cite_ord, ctx),
            alignments: align.clone(),
            header: header
                .iter()
                .map(|c| convert_inlines(c, section_id, ref_ord, cite_ord, ctx))
                .collect(),
            rows: rows
                .iter()
                .map(|r| {
                    r.iter()
                        .map(|c| convert_inlines(c, section_id, ref_ord, cite_ord, ctx))
                        .collect()
                })
                .collect(),
        },
        BlockKind::Figure {
            embed,
            asset,
            alt,
            caption,
            layout,
        } => {
            if let Some(w) = layout.width {
                meta.attrs
                    .insert("width".into(), AttrValueV3::String(format!("{w}%")));
            }
            if let Some(al) = layout.align {
                let s = match al {
                    FigureAlign::Left => "left",
                    FigureAlign::Center => "center",
                    FigureAlign::Right => "right",
                };
                meta.attrs
                    .insert("align".into(), AttrValueV3::String(s.to_owned()));
            }
            let embed_v3 = embed.as_ref().map(|e| match e {
                Embed::Video { poster } => MediaEmbedV3::Video {
                    poster_asset_id: poster.as_deref().map(strip_assets_prefix),
                },
                Embed::Remote { provider, id } => MediaEmbedV3::Remote {
                    provider: *provider,
                    id: id.clone(),
                },
            });
            BlockIrV3::Figure {
                meta,
                asset_id: (!matches!(embed, Some(Embed::Remote { .. })))
                    .then(|| strip_assets_prefix(asset)),
                alt: alt.clone(),
                caption: convert_inlines(caption, section_id, ref_ord, cite_ord, ctx),
                embed: embed_v3,
            }
        }
        BlockKind::FigureGroup {
            caption,
            layout,
            figures,
        } => BlockIrV3::FigureGroup {
            meta,
            caption: convert_inlines(caption, section_id, ref_ord, cite_ord, ctx),
            columns: layout.columns.join(" "),
            areas: layout.areas.clone(),
            gap_px: Some(u32::from(layout.gap_px)),
            figures: figures
                .iter()
                .map(|f| {
                    let mut fm = convert_meta(&f.meta, ctx);
                    if let Some(area) = &f.layout.area {
                        fm.attrs
                            .insert("area".into(), AttrValueV3::String(area.clone()));
                    }
                    SubFigureV3 {
                        meta: fm,
                        asset_id: strip_assets_prefix(&f.asset),
                        alt: f.alt.clone(),
                        caption: convert_inlines(&f.caption, section_id, ref_ord, cite_ord, ctx),
                    }
                })
                .collect(),
        },
        BlockKind::Code { language, text } => BlockIrV3::Code {
            meta,
            language: if language.is_empty() {
                None
            } else {
                Some(language.clone())
            },
            code: text.clone(),
            from_notebook: blk.meta.span.cell.is_some(),
        },
        BlockKind::Output { stream, text } => {
            let stream_name = match stream {
                OutputKind::Stream => "stdout",
                OutputKind::Stderr => "stderr",
                OutputKind::Text => "plain",
                OutputKind::Raw => "raw",
            };
            BlockIrV3::Output {
                meta,
                outputs: vec![SanitizedOutputV3::Text {
                    stream: stream_name.into(),
                    text: text.clone(),
                }],
            }
        }
        BlockKind::List { start, items } => BlockIrV3::List {
            ordered: start.is_some(),
            start: start.unwrap_or(1),
            items: items
                .iter()
                .map(|item_blocks| ListItemV3 {
                    checked: item_blocks.first().and_then(|first| {
                        let BlockKind::Paragraph { children } = &first.value else {
                            return None;
                        };
                        match children.first()?.value {
                            InlineKind::TaskMarker { checked } => Some(checked),
                            _ => None,
                        }
                    }),
                    blocks: convert_blocks_inner(
                        item_blocks,
                        section_id,
                        ref_ord,
                        cite_ord,
                        ctx,
                        previews,
                        work_id,
                        page_id,
                    ),
                })
                .collect(),
        },
        BlockKind::Quote { children } => BlockIrV3::Quote {
            body: convert_blocks_inner(
                children, section_id, ref_ord, cite_ord, ctx, previews, work_id, page_id,
            ),
        },
        BlockKind::Footnote { name, children } => BlockIrV3::Footnote {
            id: name.clone(),
            body: convert_blocks_inner(
                children, section_id, ref_ord, cite_ord, ctx, previews, work_id, page_id,
            ),
        },
        BlockKind::Bibliography => BlockIrV3::BibliographySlot,
        BlockKind::ThematicBreak => BlockIrV3::ThematicBreak,
    }
}

fn convert_meta(m: &Meta, ctx: &ConvertCtx<'_>) -> BlockMetaV3 {
    let anchor =
        m.id.clone()
            .unwrap_or_else(|| format!("auto-{}", m.key.replace(':', "-")));
    let mut attrs = BTreeMap::new();
    for (k, v) in &m.custom_attrs {
        let av = match v {
            AttrValue::String(s) => AttrValueV3::String(s.clone()),
            AttrValue::Bool(b) => AttrValueV3::Bool(*b),
            AttrValue::Int(i) => AttrValueV3::Int(*i),
        };
        attrs.insert(k.clone(), av);
    }
    let relations = m
        .relations
        .iter()
        .map(|r| {
            let target = if r.target.contains("::") {
                r.target.clone()
            } else {
                format!("{}::{}", ctx.work_id, r.target)
            };
            RelationEdgeV3 {
                kind: r.kind.clone(),
                target,
            }
        })
        .collect();
    BlockMetaV3 {
        key: m.key.clone(),
        id: m.id.clone(),
        anchor,
        number: ctx.numbers.get(&m.key).cloned(),
        numbered: m.numbered,
        title: m
            .title
            .as_ref()
            .map(|t| vec![InlineIrV3::Text { value: t.clone() }]),
        span: m.span.clone(),
        attrs,
        relations,
    }
}

fn convert_inlines(
    inlines: &[Inline],
    section_id: &str,
    ref_ord: &mut usize,
    cite_ord: &mut usize,
    ctx: &ConvertCtx<'_>,
) -> Vec<InlineIrV3> {
    let mut out = Vec::with_capacity(inlines.len());
    for inline in inlines {
        match &inline.value {
            InlineKind::Markup { text } => out.push(InlineIrV3::Markup {
                value: text.clone(),
            }),
            InlineKind::Text { text } => out.push(InlineIrV3::Text {
                value: text.clone(),
            }),
            InlineKind::Code { text } => out.push(InlineIrV3::Code {
                value: text.clone(),
            }),
            InlineKind::Math { tex } => out.push(InlineIrV3::Math {
                tex: ctx.math_expander.expand_tex(tex, &inline.span),
                span: inline.span.clone(),
            }),
            InlineKind::Emphasis { children } => out.push(InlineIrV3::Emphasis {
                children: convert_inlines(children, section_id, ref_ord, cite_ord, ctx),
            }),
            InlineKind::Strong { children } => out.push(InlineIrV3::Strong {
                children: convert_inlines(children, section_id, ref_ord, cite_ord, ctx),
            }),
            InlineKind::Strike { children } => out.push(InlineIrV3::Strikethrough {
                children: convert_inlines(children, section_id, ref_ord, cite_ord, ctx),
            }),
            InlineKind::Link {
                destination,
                title,
                children,
            } => {
                let external = destination.starts_with("http://")
                    || destination.starts_with("https://")
                    || destination.starts_with("mailto:");
                out.push(InlineIrV3::Link {
                    href: destination.clone(),
                    external,
                    title: if title.is_empty() {
                        None
                    } else {
                        Some(title.clone())
                    },
                    children: convert_inlines(children, section_id, ref_ord, cite_ord, ctx),
                });
            }
            InlineKind::Image {
                destination,
                children,
                ..
            } => out.push(InlineIrV3::InlineImage {
                asset_id: strip_assets_prefix(destination),
                alt: plain_inline_text(children),
            }),
            InlineKind::FootnoteRef { name } => {
                out.push(InlineIrV3::FootnoteRef { id: name.clone() })
            }
            InlineKind::SoftBreak => out.push(InlineIrV3::SoftBreak),
            InlineKind::HardBreak => out.push(InlineIrV3::HardBreak),
            InlineKind::TaskMarker { .. } => {}
            InlineKind::Reference { raw } => {
                let occ = format!("{section_id}:ref:{}", *ref_ord);
                *ref_ord += 1;
                let parsed = texel_parser::refs::parse_reference(raw, &inline.span).ok();
                let format_str = parsed
                    .as_ref()
                    .map(|p| match p.format {
                        RefFormat::Default => "default",
                        RefFormat::Number => "number",
                    })
                    .unwrap_or("default")
                    .to_owned();
                let custom_text = parsed.as_ref().and_then(|p| p.text.clone());

                let resolved_items: BTreeMap<&str, &ResolvedRefItem> = ctx
                    .refs_by_occ
                    .get(occ.as_str())
                    .map(|r| r.items.iter().map(|it| (it.target.as_str(), it)).collect())
                    .unwrap_or_default();

                let mut items = Vec::new();
                if let Some(p) = &parsed {
                    for target in &p.targets {
                        if let Some(item) = resolved_items.get(target.as_str()) {
                            let sym_entry = ctx.global_symbols.get(&item.target).or_else(|| {
                                ctx.local_to_qualified
                                    .get(&(ctx.work_id.to_owned(), item.target.clone()))
                            });
                            if let Some(sym) = sym_entry {
                                items.push(ResolvedRefItemV3 {
                                    target_id: sym.id.clone(),
                                    target_work: sym.work_id.clone(),
                                    target_page: sym.page_id.clone(),
                                    target_anchor: sym.anchor.clone(),
                                    target_kind: sym.kind.clone(),
                                    number: sym.number.clone(),
                                    title: sym.title.clone(),
                                    availability: match item.availability {
                                        Availability::Published => "linked".into(),
                                        Availability::PreviewOnly => "preview_only".into(),
                                    },
                                });
                                continue;
                            }
                        }
                        items.push(ResolvedRefItemV3 {
                            target_id: target.clone(),
                            target_work: ctx.work_id.to_owned(),
                            target_page: String::new(),
                            target_anchor: String::new(),
                            target_kind: "unresolved".into(),
                            number: None,
                            title: None,
                            availability: "unresolved".into(),
                        });
                    }
                } else if let Some(resolved_ref) = ctx.refs_by_occ.get(occ.as_str()) {
                    for item in &resolved_ref.items {
                        let sym_entry = ctx.global_symbols.get(&item.target).or_else(|| {
                            ctx.local_to_qualified
                                .get(&(ctx.work_id.to_owned(), item.target.clone()))
                        });
                        if let Some(sym) = sym_entry {
                            items.push(ResolvedRefItemV3 {
                                target_id: sym.id.clone(),
                                target_work: sym.work_id.clone(),
                                target_page: sym.page_id.clone(),
                                target_anchor: sym.anchor.clone(),
                                target_kind: sym.kind.clone(),
                                number: sym.number.clone(),
                                title: sym.title.clone(),
                                availability: match item.availability {
                                    Availability::Published => "linked".into(),
                                    Availability::PreviewOnly => "preview_only".into(),
                                },
                            });
                        }
                    }
                }
                out.push(InlineIrV3::Ref {
                    items,
                    format: format_str,
                    custom_text,
                });
            }
            InlineKind::Citation { raw } => {
                let occ = format!("{section_id}:cite:{}", *cite_ord);
                *cite_ord += 1;
                if let Some(cite) = ctx.bib_v3.citations.get(&occ) {
                    out.push(InlineIrV3::Citation {
                        locators: cite.locators.clone(),
                        keys: cite.keys.clone(),
                        anchors: cite.anchors.clone(),
                        rendered: cite.spans.clone(),
                    });
                } else {
                    let fallback_keys: Vec<String> =
                        match texel_parser::citations::parse_citation(raw, &inline.span) {
                            Ok(parsed) if !parsed.is_empty() => {
                                parsed.into_iter().map(|i| i.key).collect()
                            }
                            _ => vec![raw.trim().to_owned()],
                        };
                    let label = format!("[? {}]", fallback_keys.join(", "));
                    out.push(InlineIrV3::Citation {
                        locators: Vec::new(),
                        keys: fallback_keys,
                        anchors: Vec::new(),
                        rendered: vec![StyledSpanV3 {
                            text: label,
                            bold: false,
                            italic: false,
                            superscript: false,
                            subscript: false,
                            small_caps: false,
                            href: None,
                        }],
                    });
                }
            }
        }
    }
    out
}

fn collect_block_backlinks(
    blocks: &[BlockIr],
    section_id: &str,
    work_id: &str,
    page_id: &str,
    source_title: &str,
    ctx: &ConvertCtx<'_>,
    backlinks: &mut BTreeMap<String, Vec<BacklinkItemV3>>,
) {
    let mut ref_ord = 0usize;
    let mut cite_ord = 0usize;
    let mut dummy_previews = BTreeMap::new();
    for blk in blocks {
        let start_ref = ref_ord;
        let v3 = convert_single_block(
            blk,
            section_id,
            &mut ref_ord,
            &mut cite_ord,
            ctx,
            &mut dummy_previews,
            work_id,
            page_id,
        );
        for idx in start_ref..ref_ord {
            let occ = format!("{section_id}:ref:{idx}");
            if let Some(r) = ctx.refs_by_occ.get(occ.as_str()) {
                for item in &r.items {
                    let qtarget = if item.target.contains("::") {
                        item.target.clone()
                    } else {
                        format!("{work_id}::{}", item.target)
                    };
                    let source_anchor =
                        blk.meta.id.clone().unwrap_or_else(|| section_id.to_owned());
                    let source_id = format!("{work_id}::{source_anchor}");
                    let list = backlinks.entry(qtarget).or_default();
                    if !list
                        .iter()
                        .any(|b| b.source_id == source_id && b.page_id == page_id)
                    {
                        list.push(BacklinkItemV3 {
                            source_id,
                            work_id: work_id.to_owned(),
                            page_id: page_id.to_owned(),
                            anchor: source_anchor,
                            source_title: Some(source_title.to_owned()),
                            excerpt: vec![v3.clone()],
                        });
                    }
                }
            }
        }
    }
}

fn merge_work_graph(
    work: &StagedWork,
    resolved: &ResolvedBook,
    global_symbols: &BTreeMap<String, SymbolEntryV3>,
    nodes: &mut BTreeMap<String, GraphNodeV3>,
    edges: &mut BTreeMap<(String, String, String), usize>,
) {
    for n in &resolved.graph.nodes {
        let qid = if n.id.contains("::") || n.id.starts_with("bib:") {
            n.id.clone()
        } else {
            format!("{}::{}", work.id, n.id)
        };
        if let Some(sym) = global_symbols.get(&qid) {
            nodes.entry(qid.clone()).or_insert_with(|| GraphNodeV3 {
                id: qid,
                work_id: sym.work_id.clone(),
                page_id: sym.page_id.clone(),
                anchor: sym.anchor.clone(),
                kind: sym.kind.clone(),
                title: sym.title.clone(),
                number: sym.number.clone(),
                group: GraphGroupV3 {
                    part: n
                        .part
                        .as_ref()
                        .filter(|p| p.as_str() != BODY_PART && p.as_str() != POST_PART)
                        .cloned(),
                    chapter: n
                        .chapter
                        .as_ref()
                        .filter(|c| c.as_str() != "ch-texel-post" && c.as_str() != "ch-texel-about")
                        .cloned(),
                },
                in_degree: 0,
                out_degree: 0,
            });
        }
    }
    for e in &resolved.graph.edges {
        let from = qualify_graph_id(&work.id, &e.from);
        let to = qualify_graph_id(&work.id, &e.to);
        if nodes.contains_key(&from) && nodes.contains_key(&to) {
            *edges.entry((from, to, e.kind.clone())).or_default() += e.count;
        }
    }
}

fn qualify_graph_id(work_id: &str, id: &str) -> String {
    if id.contains("::") || id.starts_with("bib:") {
        id.to_owned()
    } else {
        format!("{work_id}::{id}")
    }
}

fn register_bib_previews_and_graph(
    work_id: &str,
    page_id: &str,
    entries: &[BibliographyEntryV3],
    previews: &mut BTreeMap<String, PreviewIrV3>,
    graph_nodes: &mut BTreeMap<String, GraphNodeV3>,
    search_items: &mut Vec<SearchItemV3>,
) {
    for entry in entries {
        let bib_id = format!("bib:{}", entry.key);
        previews
            .entry(bib_id.clone())
            .or_insert_with(|| PreviewIrV3 {
                id: bib_id.clone(),
                kind: "bibliography".into(),
                number: None,
                title: Some(entry.key.clone()),
                work_id: work_id.to_owned(),
                page_id: page_id.to_owned(),
                anchor: entry.anchor.clone(),
                blocks: vec![BlockIrV3::Paragraph {
                    inlines: vec![InlineIrV3::Text {
                        value: entry.plain_text.clone(),
                    }],
                }],
            });
        graph_nodes
            .entry(bib_id.clone())
            .or_insert_with(|| GraphNodeV3 {
                id: bib_id.clone(),
                work_id: work_id.to_owned(),
                page_id: page_id.to_owned(),
                anchor: entry.anchor.clone(),
                kind: "bibliography".into(),
                title: Some(entry.plain_text.clone()),
                number: None,
                group: GraphGroupV3::default(),
                in_degree: 0,
                out_degree: 0,
            });
        search_items.push(SearchItemV3 {
            id: bib_id,
            work_id: work_id.to_owned(),
            page_id: page_id.to_owned(),
            anchor: entry.anchor.clone(),
            kind: "bibliography".into(),
            number: None,
            title: entry.key.clone(),
            text: entry.plain_text.clone(),
            context: None,
            tags: Vec::new(),
        });
    }
}

// ---------------------------------------------------------------------------
// Atomic Staging Emit & Assets Manifest
// ---------------------------------------------------------------------------

fn build_assets_manifest(assets: &AssetStore) -> AssetsManifestV3 {
    let mut map = BTreeMap::new();
    for (id, bytes) in &assets.files {
        let ext = id.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
        let sha256 = id.split('.').next().unwrap_or("").to_owned();
        let mime = mime_for_ext(&ext).to_owned();
        map.insert(
            id.clone(),
            AssetManifestEntryV3 {
                id: id.clone(),
                path: format!("assets/{id}"),
                sha256,
                ext,
                mime,
                bytes: bytes.len(),
            },
        );
    }
    AssetsManifestV3 {
        schema_version: IR_V3_SCHEMA_VERSION,
        assets: map,
    }
}

fn emit_ir_atomically(
    out_dir: &Path,
    site_ir: &SiteIrV3,
    graph: &GraphV3,
    search: &SearchIndexV3,
    diagnostics: &DiagnosticsReportV3,
    assets_manifest: &AssetsManifestV3,
    assets: &AssetStore,
) -> Result<(), Box<EngineDiagnosticV3>> {
    let parent = out_dir.parent().unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(parent).map_err(|e| Box::new(io_err("create_out_parent_failed", &e)))?;
    let name = out_dir.file_name().and_then(|n| n.to_str()).unwrap_or("ir");
    let pid = std::process::id();
    let staging = parent.join(format!(".{name}.texel-staging-{pid}"));
    let backup = parent.join(format!(".{name}.texel-backup-{pid}"));
    let _ = fs::remove_dir_all(&staging);
    let _ = fs::remove_dir_all(&backup);
    fs::create_dir_all(&staging).map_err(|e| Box::new(io_err("create_staging_failed", &e)))?;

    let write_json = |fname: &str, bytes: Vec<u8>| -> Result<(), Box<EngineDiagnosticV3>> {
        fs::write(staging.join(fname), bytes).map_err(|e| Box::new(io_err("write_ir_failed", &e)))
    };
    write_json(
        "site-ir.json",
        serde_json::to_vec_pretty(site_ir).map_err(|e| Box::new(ser_err(&e)))?,
    )?;
    write_json(
        "graph.json",
        serde_json::to_vec_pretty(graph).map_err(|e| Box::new(ser_err(&e)))?,
    )?;
    write_json(
        "search.json",
        serde_json::to_vec_pretty(search).map_err(|e| Box::new(ser_err(&e)))?,
    )?;
    write_json(
        "diagnostics.json",
        serde_json::to_vec_pretty(diagnostics).map_err(|e| Box::new(ser_err(&e)))?,
    )?;
    write_json(
        "assets-manifest.json",
        serde_json::to_vec_pretty(assets_manifest).map_err(|e| Box::new(ser_err(&e)))?,
    )?;

    if !assets.files.is_empty() {
        let assets_dir = staging.join("assets");
        fs::create_dir_all(&assets_dir)
            .map_err(|e| Box::new(io_err("create_assets_dir_failed", &e)))?;
        for (id, bytes) in &assets.files {
            fs::write(assets_dir.join(id), bytes)
                .map_err(|e| Box::new(io_err("write_asset_failed", &e)))?;
        }
    }

    // Atomic swap with rollback protection.
    let had_prev = out_dir.exists();
    if had_prev && let Err(e) = fs::rename(out_dir, &backup) {
        let _ = fs::remove_dir_all(&staging);
        return Err(Box::new(io_err("backup_out_dir_failed", &e)));
    }
    if let Err(e) = fs::rename(&staging, out_dir) {
        if had_prev {
            let _ = fs::rename(&backup, out_dir);
        }
        let _ = fs::remove_dir_all(&staging);
        return Err(Box::new(io_err("publish_out_dir_failed", &e)));
    }
    if had_prev {
        let _ = fs::remove_dir_all(&backup);
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Helpers: validation, diagnostics, word count, TOC, text extraction
// ---------------------------------------------------------------------------

fn validate_out_ir_dir(
    project_root: &Path,
    canon_root: &Path,
    out_dir: &Path,
) -> Result<(), Box<EngineDiagnosticV3>> {
    if let Ok(meta) = fs::symlink_metadata(out_dir)
        && is_symlink_or_reparse(&meta)
    {
        return Err(Box::new(make_diag(
            "E0003",
            Severity::Error,
            "symlink_output_dir",
            BTreeMap::new(),
            "Output IR directory cannot be a symbolic link or reparse point".into(),
            None,
            Vec::new(),
        )));
    }
    let abs_out = if out_dir.is_absolute() {
        out_dir.to_path_buf()
    } else {
        project_root.join(out_dir)
    };
    let rel_out = abs_out
        .strip_prefix(project_root)
        .or_else(|_| abs_out.strip_prefix(canon_root))
        .ok()
        .map(|p| {
            p.components()
                .map(|c| c.as_os_str().to_string_lossy().into_owned())
                .collect::<Vec<_>>()
                .join("/")
        });
    if let Some(rel) = rel_out {
        for p in ["blogs", "books", "about", "about.md"] {
            if canon_root.join(p).exists() && paths_overlap(&rel, p) {
                return Err(Box::new(make_diag(
                    "E0003",
                    Severity::Error,
                    "output_overlaps_source",
                    BTreeMap::from([("source".into(), p.to_owned())]),
                    format!("Output IR directory overlaps protected source path `{p}`"),
                    None,
                    Vec::new(),
                )));
            }
        }
    }
    Ok(())
}

fn list_child_dirs_safe(
    project_root: &Path,
    _canon_root: &Path,
    rel_dir: &str,
) -> Result<Vec<String>, Box<EngineDiagnosticV3>> {
    let resolved = resolve_no_symlink(project_root, rel_dir)
        .map_err(|d| Box::new(from_core_diag(&d, "invalid_source_dir", BTreeMap::new())))?;
    let mut slugs = Vec::new();
    let mut seen_lower = BTreeSet::new();
    let rd = fs::read_dir(&resolved).map_err(|e| Box::new(io_err("read_dir_failed", &e)))?;
    for entry in rd {
        let entry = entry.map_err(|e| Box::new(io_err("read_dir_failed", &e)))?;
        let path = entry.path();
        if let Ok(meta) = fs::symlink_metadata(&path)
            && is_symlink_or_reparse(&meta)
        {
            return Err(Box::new(make_diag(
                "E0002",
                Severity::Error,
                "symlink_not_allowed",
                BTreeMap::from([(
                    "path".into(),
                    format!("{rel_dir}/{}", entry.file_name().to_string_lossy()),
                )]),
                format!("Symbolic link or junction is not allowed under `{rel_dir}`"),
                None,
                Vec::new(),
            )));
        }
        if path.is_dir() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') {
                continue;
            }
            if !seen_lower.insert(name.to_ascii_lowercase()) {
                return Err(Box::new(make_diag(
                    "E0002",
                    Severity::Error,
                    "case_collision",
                    BTreeMap::from([("name".into(), name.clone())]),
                    format!("Case-colliding directory `{name}` under `{rel_dir}`"),
                    None,
                    Vec::new(),
                )));
            }
            slugs.push(name);
        }
    }
    slugs.sort();
    Ok(slugs)
}

fn extract_work_lang(
    fm: &ParsedFrontmatter,
    source: &SourceFile,
    fm_diags: &mut Vec<Diagnostic>,
    diags: &mut Vec<EngineDiagnosticV3>,
) -> Option<String> {
    let sc = fm.get_string("lang", source, fm_diags)?;
    let trimmed = sc.value.trim();
    if trimmed.is_empty() {
        diags.push(make_diag(
            "E0002",
            Severity::Error,
            "empty_frontmatter_field",
            BTreeMap::from([("field".into(), "lang".into())]),
            "Frontmatter `lang` cannot be empty".into(),
            Some(loc(source, sc.span.start, sc.span.end)),
            Vec::new(),
        ));
        return None;
    }
    let valid = trimmed
        .as_bytes()
        .first()
        .is_some_and(|b| b.is_ascii_alphabetic())
        && trimmed
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
    if !valid {
        diags.push(make_diag(
            "E0002",
            Severity::Error,
            "invalid_lang_tag",
            BTreeMap::from([
                ("field".into(), "lang".into()),
                ("value".into(), trimmed.to_owned()),
            ]),
            format!(
                "Invalid frontmatter `lang` tag `{trimmed}`; expected a BCP-47 locale tag like `zh-CN`, `en`, or `ja`"
            ),
            Some(loc(source, sc.span.start, sc.span.end)),
            Vec::new(),
        ));
        return None;
    }
    Some(trimmed.to_owned())
}

fn check_book_child_keys(
    fm: &ParsedFrontmatter,
    allowed: &[&str],
    source: &SourceFile,
    diags: &mut Vec<EngineDiagnosticV3>,
) {
    for (key, entry) in &fm.entries {
        if key == "lang" || key == "locale" {
            diags.push(make_diag(
                "E0002",
                Severity::Error,
                "intra_book_lang_forbidden",
                BTreeMap::from([
                    ("file".into(), source.id.clone()),
                    ("field".into(), key.clone()),
                ]),
                format!(
                    "A book must use a single language; `{key}` cannot be declared on `{}` — set `lang` on the book's `index.md` instead",
                    source.id
                ),
                Some(loc(source, entry.key_span.start, entry.key_span.end)),
                Vec::new(),
            ));
            continue;
        }
        if !allowed.contains(&key.as_str()) {
            let mut params = BTreeMap::from([("field".into(), key.clone())]);
            let suggestion = closest_key(key, allowed);
            let msg = if let Some(cand) = suggestion {
                params.insert("suggestion".into(), cand.to_owned());
                format!("Unknown frontmatter field `{key}`; did you mean `{cand}`?")
            } else {
                format!("Unknown frontmatter field `{key}`")
            };
            diags.push(make_diag(
                "E0002",
                Severity::Error,
                "unknown_frontmatter_key",
                params,
                msg,
                Some(loc(source, entry.key_span.start, entry.key_span.end)),
                Vec::new(),
            ));
        }
    }
}

fn check_unknown_keys(
    fm: &ParsedFrontmatter,
    allowed: &[&str],
    source: &SourceFile,
    diags: &mut Vec<EngineDiagnosticV3>,
) {
    for (key, entry) in &fm.entries {
        if !allowed.contains(&key.as_str()) {
            let mut params = BTreeMap::from([("field".into(), key.clone())]);
            let suggestion = closest_key(key, allowed);
            let msg = if let Some(cand) = suggestion {
                params.insert("suggestion".into(), cand.to_owned());
                format!("Unknown frontmatter field `{key}`; did you mean `{cand}`?")
            } else {
                format!("Unknown frontmatter field `{key}`")
            };
            diags.push(make_diag(
                "E0002",
                Severity::Error,
                "unknown_frontmatter_key",
                params,
                msg,
                Some(loc(source, entry.key_span.start, entry.key_span.end)),
                Vec::new(),
            ));
        }
    }
}

fn closest_key<'a>(needle: &str, allowed: &[&'a str]) -> Option<&'a str> {
    let n = needle.to_ascii_lowercase();
    let max_dist = if n.len() <= 3 { 1 } else { 2 };
    let mut best: Option<(&str, usize)> = None;
    let mut tied = false;
    for &cand in allowed {
        let d = edit_distance(&n, &cand.to_ascii_lowercase());
        if d <= max_dist {
            match best {
                None => best = Some((cand, d)),
                Some((_, bd)) if d < bd => {
                    best = Some((cand, d));
                    tied = false;
                }
                Some((_, bd)) if d == bd => tied = true,
                _ => {}
            }
        }
    }
    if tied { None } else { best.map(|(c, _)| c) }
}

fn edit_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut dp: Vec<usize> = (0..=b.len()).collect();
    for (i, &ca) in a.iter().enumerate() {
        let mut prev = dp[0];
        dp[0] = i + 1;
        for (j, &cb) in b.iter().enumerate() {
            let cost = usize::from(ca != cb);
            let cur = dp[j + 1];
            dp[j + 1] = (dp[j + 1] + 1).min(dp[j] + 1).min(prev + cost);
            prev = cur;
        }
    }
    dp[b.len()]
}

fn check_optional_index_h1<'a>(
    nodes: &'a [AstNode],
    title: &SpannedScalar,
    src: &SourceFile,
    diags: &mut Vec<EngineDiagnosticV3>,
) -> &'a [AstNode] {
    if let Some(AstNode {
        span,
        value: Block::Heading {
            level: 1, children, ..
        },
    }) = nodes.first()
    {
        let h1 = plain_inline_text(children).trim().to_owned();
        if !titles_match_inline(&title.value, children) {
            diags.push(make_diag(
                "E0105",
                Severity::Error,
                "title_mismatch",
                BTreeMap::from([
                    ("frontmatter_title".into(), title.value.trim().to_owned()),
                    ("heading_title".into(), h1.clone()),
                ]),
                format!(
                    "H1 heading `{h1}` does not match frontmatter title `{}`",
                    title.value.trim()
                ),
                Some(loc(src, span.start, span.end)),
                vec![RelatedLocationV3 {
                    key: "frontmatter_title_declared_here".into(),
                    params: BTreeMap::from([("title".into(), title.value.trim().to_owned())]),
                    fallback_message: format!(
                        "Frontmatter title `{}` declared here",
                        title.value.trim()
                    ),
                    location: loc(src, title.span.start, title.span.end),
                }],
            ));
        }
        return &nodes[1..];
    }
    nodes
}

fn canonical_inline_text(inlines: &[Inline]) -> String {
    let mut out = String::new();
    for inline in inlines {
        match &inline.value {
            InlineKind::Text { text } | InlineKind::Markup { text } => out.push_str(text),
            InlineKind::Code { text } => {
                out.push('`');
                out.push_str(text);
                out.push('`');
            }
            InlineKind::Math { tex } => {
                out.push('$');
                out.push_str(tex);
                out.push('$');
            }
            InlineKind::Emphasis { children }
            | InlineKind::Strong { children }
            | InlineKind::Strike { children }
            | InlineKind::Link { children, .. }
            | InlineKind::Image { children, .. } => {
                out.push_str(&canonical_inline_text(children));
            }
            InlineKind::SoftBreak | InlineKind::HardBreak => out.push(' '),
            InlineKind::Reference { raw } | InlineKind::Citation { raw } => out.push_str(raw),
            InlineKind::FootnoteRef { .. } | InlineKind::TaskMarker { .. } => {}
        }
    }
    out
}

fn titles_match_inline(frontmatter_raw: &str, heading_inlines: &[Inline]) -> bool {
    let fm_trimmed = frontmatter_raw.trim();
    let heading_canonical = canonical_inline_text(heading_inlines);
    if fm_trimmed == heading_canonical.trim() {
        return true;
    }
    let (fm_inlines, _) = texel_parser::parse_inline_fragment("", fm_trimmed, 0);
    if canonical_inline_text(&fm_inlines).trim() == heading_canonical.trim() {
        return true;
    }
    let has_math = heading_inlines
        .iter()
        .any(|i| matches!(i.value, InlineKind::Math { .. }));
    !has_math && fm_trimmed == plain_inline_text(heading_inlines).trim()
}

fn convert_title_inlines(inlines: &[Inline]) -> Vec<InlineIrV3> {
    let mut out = Vec::with_capacity(inlines.len());
    for inline in inlines {
        match &inline.value {
            InlineKind::Markup { text } => out.push(InlineIrV3::Markup {
                value: text.clone(),
            }),
            InlineKind::Text { text } => out.push(InlineIrV3::Text {
                value: text.clone(),
            }),
            InlineKind::Code { text } => out.push(InlineIrV3::Code {
                value: text.clone(),
            }),
            InlineKind::Math { tex } => out.push(InlineIrV3::Math {
                tex: tex.clone(),
                span: inline.span.clone(),
            }),
            InlineKind::Emphasis { children } => out.push(InlineIrV3::Emphasis {
                children: convert_title_inlines(children),
            }),
            InlineKind::Strong { children } => out.push(InlineIrV3::Strong {
                children: convert_title_inlines(children),
            }),
            InlineKind::Strike { children } => out.push(InlineIrV3::Strikethrough {
                children: convert_title_inlines(children),
            }),
            InlineKind::Link {
                destination,
                title,
                children,
            } => out.push(InlineIrV3::Link {
                href: destination.clone(),
                external: destination.starts_with("http://") || destination.starts_with("https://"),
                title: (!title.is_empty()).then(|| title.clone()),
                children: convert_title_inlines(children),
            }),
            InlineKind::SoftBreak => out.push(InlineIrV3::SoftBreak),
            InlineKind::HardBreak => out.push(InlineIrV3::HardBreak),
            InlineKind::Reference { raw } | InlineKind::Citation { raw } => {
                out.push(InlineIrV3::Text { value: raw.clone() });
            }
            InlineKind::Image { children, .. } => {
                out.push(InlineIrV3::Text {
                    value: plain_inline_text(children),
                });
            }
            InlineKind::FootnoteRef { .. } | InlineKind::TaskMarker { .. } => {}
        }
    }
    out
}

fn rich_v3_inlines_opt(inlines: &[InlineIrV3]) -> Option<Vec<InlineIrV3>> {
    inlines
        .iter()
        .any(|i| !matches!(i, InlineIrV3::Text { .. }))
        .then(|| inlines.to_vec())
}

fn inlines_to_title_v3(inlines: &[Inline]) -> Option<Vec<InlineIrV3>> {
    let converted = convert_title_inlines(inlines);
    rich_v3_inlines_opt(&converted)
}

fn parse_title_inlines_v3(
    raw: &str,
    source_id: &str,
    base_offset: usize,
) -> Option<Vec<InlineIrV3>> {
    let trimmed = raw.trim();
    if trimmed.is_empty()
        || (!trimmed.contains('$')
            && !trimmed.contains('`')
            && !trimmed.contains('*')
            && !trimmed.contains('_')
            && !trimmed.contains('~'))
    {
        return None;
    }
    let (inlines, _) = texel_parser::parse_inline_fragment(source_id, trimmed, base_offset);
    inlines_to_title_v3(&inlines)
}

fn reject_includes(_nodes: &[AstNode], _src: &SourceFile, _diags: &mut Vec<EngineDiagnosticV3>) {
    // `\include` is rejected directly in `texel-parser` with `E0106`.
}

fn register_work_id(
    id: &str,
    source_rel: &str,
    seen: &mut BTreeMap<String, String>,
    diags: &mut Vec<EngineDiagnosticV3>,
) {
    if let Some(prev) = seen.insert(id.to_owned(), source_rel.to_owned()) {
        diags.push(make_diag(
            "E0202",
            Severity::Error,
            "duplicate_work_id",
            BTreeMap::from([
                ("id".into(), id.to_owned()),
                ("first".into(), prev.clone()),
                ("second".into(), source_rel.to_owned()),
            ]),
            format!("Duplicate work ID `{id}` in `{source_rel}` (already declared in `{prev}`)"),
            Some(SourceLocationV3 {
                file: source_rel.to_owned(),
                start: 0,
                end: 0,
                position: Some(Position { line: 1, column: 1 }),
                cell: None,
            }),
            Vec::new(),
        ));
    }
}

fn validate_id_scalar(
    scalar: &SpannedScalar,
    src: &SourceFile,
    diags: &mut Vec<EngineDiagnosticV3>,
) -> Option<String> {
    let v = scalar.value.trim();
    if is_valid_id(v) {
        Some(v.to_owned())
    } else {
        diags.push(make_diag(
            "E0206",
            Severity::Error,
            "invalid_id",
            BTreeMap::from([("id".into(), v.to_owned())]),
            format!("Invalid identifier `{v}` (use lowercase ASCII letters, digits, `_`, `-`)"),
            Some(loc(src, scalar.span.start, scalar.span.end)),
            Vec::new(),
        ));
        None
    }
}

fn validate_slug_id(
    slug: &str,
    src: &SourceFile,
    diags: &mut Vec<EngineDiagnosticV3>,
) -> Option<String> {
    if is_valid_id(slug) {
        Some(slug.to_owned())
    } else {
        diags.push(make_diag(
            "E0206",
            Severity::Error,
            "invalid_id",
            BTreeMap::from([("id".into(), slug.to_owned())]),
            format!("Directory slug `{slug}` is not a valid ID; add an explicit frontmatter `id`"),
            Some(loc(src, 0, 0)),
            Vec::new(),
        ));
        None
    }
}

fn is_valid_id(s: &str) -> bool {
    let mut bytes = s.bytes();
    let Some(first) = bytes.next() else {
        return false;
    };
    first.is_ascii_lowercase()
        && bytes.all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-')
        && !s.starts_with("auto-")
}

fn sanitize_id_part(s: &str) -> String {
    let mut out = String::new();
    for ch in s.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
        } else if ch == '-' || ch == '_' {
            out.push(ch);
        } else {
            out.push('-');
        }
    }
    let trimmed = out.trim_matches('-');
    if trimmed.is_empty() {
        "item".into()
    } else {
        trimmed.to_owned()
    }
}

fn is_single_segment(s: &str) -> bool {
    !s.is_empty() && !s.contains('/') && !s.contains('\\') && s != "." && s != ".."
}

fn validate_dates(
    date: Option<&SpannedScalar>,
    updated: Option<&SpannedScalar>,
    src: &SourceFile,
    diags: &mut Vec<EngineDiagnosticV3>,
) {
    let mut valid_date = None;
    if let Some(d) = date {
        if is_valid_ymd(&d.value) {
            valid_date = Some(d.value.as_str());
        } else {
            diags.push(make_diag(
                "E0002",
                Severity::Error,
                "invalid_date",
                BTreeMap::from([("value".into(), d.value.clone())]),
                format!("Invalid date `{}`; expected YYYY-MM-DD", d.value),
                Some(loc(src, d.span.start, d.span.end)),
                Vec::new(),
            ));
        }
    }
    if let Some(u) = updated {
        if !is_valid_ymd(&u.value) {
            diags.push(make_diag(
                "E0002",
                Severity::Error,
                "invalid_date",
                BTreeMap::from([("value".into(), u.value.clone())]),
                format!("Invalid updated date `{}`; expected YYYY-MM-DD", u.value),
                Some(loc(src, u.span.start, u.span.end)),
                Vec::new(),
            ));
        } else if let Some(d) = valid_date
            && u.value.as_str() < d
        {
            diags.push(make_diag(
                "E0002",
                Severity::Error,
                "updated_before_date",
                BTreeMap::from([
                    ("updated".into(), u.value.clone()),
                    ("date".into(), d.to_owned()),
                ]),
                format!(
                    "`updated` ({}) cannot be earlier than `date` ({d})",
                    u.value
                ),
                Some(loc(src, u.span.start, u.span.end)),
                Vec::new(),
            ));
        }
    }
}

fn is_valid_ymd(s: &str) -> bool {
    let bytes = s.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return false;
    }
    let Ok(year) = s[0..4].parse::<u32>() else {
        return false;
    };
    let Ok(month) = s[5..7].parse::<u32>() else {
        return false;
    };
    let Ok(day) = s[8..10].parse::<u32>() else {
        return false;
    };
    if !(1..=12).contains(&month) || day == 0 {
        return false;
    }
    let is_leap = (year.is_multiple_of(4) && !year.is_multiple_of(100)) || year.is_multiple_of(400);
    let max_day = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap {
                29
            } else {
                28
            }
        }
        _ => return false,
    };
    day <= max_day
}

fn extract_tags(
    fm: &ParsedFrontmatter,
    src: &SourceFile,
    fm_diags: &mut Vec<Diagnostic>,
    diags: &mut Vec<EngineDiagnosticV3>,
) -> Vec<String> {
    let Some((items, _)) = fm.get_string_list("tags", false, src, fm_diags) else {
        return Vec::new();
    };
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for item in items {
        let t = item.value.trim();
        if t.is_empty() {
            diags.push(make_diag(
                "E0002",
                Severity::Error,
                "empty_tag",
                BTreeMap::new(),
                "Tags cannot contain blank entries".into(),
                Some(loc(src, item.span.start, item.span.end)),
                Vec::new(),
            ));
        } else if seen.insert(t.to_owned()) {
            out.push(t.to_owned());
        }
    }
    out
}

fn extract_bib_sources(
    fm: &ParsedFrontmatter,
    parent_dir_rel: &str,
    global_sources: &[String],
    src: &SourceFile,
    fm_diags: &mut Vec<Diagnostic>,
) -> Vec<String> {
    match fm.get_string_list("bibliography", true, src, fm_diags) {
        Some((items, _)) => items
            .into_iter()
            .map(|it| {
                let p = it.value.trim();
                if parent_dir_rel.is_empty() {
                    p.to_owned()
                } else {
                    format!("{parent_dir_rel}/{p}")
                }
            })
            .collect(),
        None => global_sources.to_vec(),
    }
}

fn peek_notebook_h1(raw_json: &str) -> Option<String> {
    let val: serde_json::Value = serde_json::from_str(raw_json).ok()?;
    let cells = val.get("cells")?.as_array()?;
    for cell in cells {
        if cell.get("cell_type").and_then(|v| v.as_str()) != Some("markdown") {
            continue;
        }
        let src = match cell.get("source") {
            Some(serde_json::Value::String(s)) => s.clone(),
            Some(serde_json::Value::Array(arr)) => {
                arr.iter().filter_map(|v| v.as_str()).collect::<String>()
            }
            _ => continue,
        };
        for line in src.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            if let Some(rest) = trimmed.strip_prefix("# ") {
                let title = rest.trim();
                if !title.is_empty() {
                    return Some(title.to_owned());
                }
            }
            return None;
        }
    }
    None
}

fn split_lowered_nb_sections(
    ch_id: &str,
    ch_rel: &str,
    ch_title: &str,
    blocks: Vec<BlockIr>,
) -> Vec<SectionIr> {
    let mut sections = Vec::new();
    let mut cur_id = format!("auto-intro-{ch_id}");
    let mut cur_title = ch_title.to_owned();
    let mut cur_title_inlines: Vec<Inline> = Vec::new();
    let mut cur_blocks = Vec::new();
    let mut ord = 0usize;

    for blk in blocks {
        if let BlockKind::Heading {
            level: 2, children, ..
        } = &blk.value
        {
            if !cur_id.starts_with("auto-intro-") || !cur_blocks.is_empty() {
                sections.push(SectionIr {
                    id: cur_id,
                    title: cur_title,
                    title_inlines: std::mem::take(&mut cur_title_inlines),
                    source: ch_rel.to_owned(),
                    heading_span: None,
                    blocks: std::mem::take(&mut cur_blocks),
                });
            }
            ord += 1;
            cur_id = blk
                .meta
                .id
                .clone()
                .unwrap_or_else(|| format!("sec-{ch_id}-{ord}"));
            cur_title = plain_inline_text(children).trim().to_owned();
            cur_title_inlines = children.clone();
        } else {
            cur_blocks.push(blk);
        }
    }
    if !cur_id.starts_with("auto-intro-") || !cur_blocks.is_empty() || sections.is_empty() {
        sections.push(SectionIr {
            id: cur_id,
            title: cur_title,
            title_inlines: cur_title_inlines,
            source: ch_rel.to_owned(),
            heading_span: None,
            blocks: cur_blocks,
        });
    }
    sections
}

fn build_internal_config(ec: &EngineConfig) -> Config {
    let mut cfg = Config {
        publication: None,
        schema_version: 2,
        project: ProjectConfig {
            title: "Texel".into(),
            language: "zh-CN".into(),
            output: "dist".into(),
        },
        math: MathConfig::default(),
        numbering: NumberingConfig::default(),
        bibliography: BibliographyConfig::default(),
        notebook: NotebookConfig::default(),
        theme: ThemeConfig::default(),
        graph: GraphConfig::default(),
        environments: BTreeMap::new(),
    };
    cfg.math.strict = ec.math.strict;
    cfg.math.macros = ec.math.macros.clone();
    cfg.numbering = ec.numbering.clone();
    cfg.bibliography.sources = ec.bibliography.sources.clone();
    cfg.bibliography.style = ec.bibliography.style.clone();
    cfg.bibliography.scope = ec.bibliography.scope;
    cfg.notebook = ec.notebook.clone();
    cfg.graph.max_local_nodes = ec.graph.max_local_nodes;
    for (name, spec) in &ec.environments {
        cfg.environments.insert(
            name.clone(),
            EnvironmentConfig {
                title: name.clone(),
                numbered: Some(spec.numbered),
                counter: spec.counter.clone(),
                style: None,
                attributes: spec.attributes.clone(),
            },
        );
    }
    cfg
}

fn compute_config_hash(ec: &EngineConfig) -> String {
    let mut normalized = ec.clone();
    // Concurrency tuning does not affect semantic output or IR determinism.
    normalized.notebook.max_concurrency = None;
    let bytes = serde_json::to_vec(&normalized).unwrap_or_default();
    sha256_hex(&bytes)
}

fn build_section_page_map(work: &StagedWork) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    match &work.kind {
        StagedWorkKind::Book { .. } => {
            for part in &work.book_ir.parts {
                for ch in &part.chapters {
                    for sec in &ch.sections {
                        map.insert(sec.id.clone(), ch.id.clone());
                    }
                }
            }
        }
        StagedWorkKind::Blog { .. } => {
            map.insert(POST_SECTION_ID.to_owned(), "blog".to_owned());
        }
        StagedWorkKind::About { .. } => {
            map.insert(POST_SECTION_ID.to_owned(), "about".to_owned());
        }
    }
    map
}

fn resolve_logical_page(
    work: &StagedWork,
    sym: &Symbol,
    page_map: &BTreeMap<String, String>,
) -> String {
    match &work.kind {
        StagedWorkKind::Blog { .. } => "blog".to_owned(),
        StagedWorkKind::About { .. } => "about".to_owned(),
        StagedWorkKind::Book { .. } => match sym.kind.as_str() {
            "part" => sym.id.clone(),
            "chapter" => sym.id.clone(),
            _ => sym
                .section
                .as_deref()
                .and_then(|s| page_map.get(s))
                .cloned()
                .unwrap_or_else(|| "index".to_owned()),
        },
    }
}

fn block_kind_name(kind: &BlockKind) -> &str {
    match kind {
        BlockKind::Environment { env, .. } => env.as_str(),
        BlockKind::Equation { .. } => "equation",
        BlockKind::Figure { embed, .. } => Embed::counter_kind(embed.as_ref()),
        BlockKind::FigureGroup { .. } => "figure_group",
        BlockKind::Table { .. } => "table",
        BlockKind::Callout { .. } => "callout",
        BlockKind::Tabs { .. } => "tabs",
        BlockKind::Heading { .. } => "heading",
        BlockKind::Code { .. } => "code",
        _ => "block",
    }
}

fn strip_assets_prefix(s: &str) -> String {
    s.strip_prefix("assets/").unwrap_or(s).to_owned()
}

fn mime_for_ext(ext: &str) -> &'static str {
    match ext {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "svg" => "image/svg+xml",
        "mp4" => "video/mp4",
        "webm" => "video/webm",
        _ => "application/octet-stream",
    }
}

fn extract_toc_from_blocks(blocks: &[BlockIrV3]) -> Vec<TocItemV3> {
    let mut out = Vec::new();
    for blk in blocks {
        if let BlockIrV3::Heading {
            meta,
            level,
            inlines,
        } = blk
            && (2..=4).contains(level)
        {
            out.push(TocItemV3 {
                anchor: meta.anchor.clone(),
                level: *level,
                number: meta.number.clone(),
                title: plain_text_of_v3_inlines(inlines),
                title_inlines: rich_v3_inlines_opt(inlines),
            });
        }
    }
    out
}

fn collect_block_search_items(
    blocks: &[BlockIrV3],
    work_id: &str,
    page_id: &str,
    context: &str,
    out: &mut Vec<SearchItemV3>,
) {
    for blk in blocks {
        match blk {
            BlockIrV3::Environment { meta, env, body } => {
                if let Some(id) = &meta.id {
                    out.push(SearchItemV3 {
                        id: format!("{work_id}::{id}"),
                        work_id: work_id.to_owned(),
                        page_id: page_id.to_owned(),
                        anchor: meta.anchor.clone(),
                        kind: env.clone(),
                        number: meta.number.clone(),
                        title: meta
                            .title
                            .as_deref()
                            .map(plain_text_of_v3_inlines)
                            .unwrap_or_else(|| id.clone()),
                        text: plain_text_of_v3_blocks(body),
                        context: Some(context.to_owned()),
                        tags: Vec::new(),
                    });
                }
                collect_block_search_items(body, work_id, page_id, context, out);
            }
            BlockIrV3::Equation { meta, tex } => {
                if let Some(id) = &meta.id {
                    out.push(SearchItemV3 {
                        id: format!("{work_id}::{id}"),
                        work_id: work_id.to_owned(),
                        page_id: page_id.to_owned(),
                        anchor: meta.anchor.clone(),
                        kind: "equation".into(),
                        number: meta.number.clone(),
                        title: meta
                            .title
                            .as_deref()
                            .map(plain_text_of_v3_inlines)
                            .unwrap_or_else(|| id.clone()),
                        text: tex.clone(),
                        context: Some(context.to_owned()),
                        tags: Vec::new(),
                    });
                }
            }
            BlockIrV3::Table { meta, caption, .. } => {
                if let Some(id) = &meta.id {
                    out.push(SearchItemV3 {
                        id: format!("{work_id}::{id}"),
                        work_id: work_id.to_owned(),
                        page_id: page_id.to_owned(),
                        anchor: meta.anchor.clone(),
                        kind: "table".into(),
                        number: meta.number.clone(),
                        title: plain_text_of_v3_inlines(caption),
                        text: plain_text_of_v3_inlines(caption),
                        context: Some(context.to_owned()),
                        tags: Vec::new(),
                    });
                }
            }
            BlockIrV3::Figure {
                meta,
                caption,
                alt,
                embed,
                ..
            } => {
                if let Some(id) = &meta.id {
                    let cap = plain_text_of_v3_inlines(caption);
                    out.push(SearchItemV3 {
                        id: format!("{work_id}::{id}"),
                        work_id: work_id.to_owned(),
                        page_id: page_id.to_owned(),
                        anchor: meta.anchor.clone(),
                        kind: match embed {
                            Some(MediaEmbedV3::Video { .. }) => "video",
                            Some(MediaEmbedV3::Remote { provider, .. }) => provider.counter_kind(),
                            None => "figure",
                        }
                        .into(),
                        number: meta.number.clone(),
                        title: if cap.is_empty() {
                            alt.clone()
                        } else {
                            cap.clone()
                        },
                        text: if cap.is_empty() { alt.clone() } else { cap },
                        context: Some(context.to_owned()),
                        tags: Vec::new(),
                    });
                }
            }
            _ => {}
        }
    }
}

fn plain_text_of_v3_blocks(blocks: &[BlockIrV3]) -> String {
    let mut parts = Vec::new();
    for blk in blocks {
        match blk {
            BlockIrV3::Paragraph { inlines } | BlockIrV3::Heading { inlines, .. } => {
                parts.push(plain_text_of_v3_inlines(inlines));
            }
            BlockIrV3::Environment { body, .. }
            | BlockIrV3::Callout { body, .. }
            | BlockIrV3::Quote { body }
            | BlockIrV3::Footnote { body, .. } => {
                parts.push(plain_text_of_v3_blocks(body));
            }
            BlockIrV3::List { items, .. } => {
                for it in items {
                    parts.push(plain_text_of_v3_blocks(&it.blocks));
                }
            }
            BlockIrV3::Tabs { items, .. } => {
                for tab in items {
                    parts.push(plain_text_of_v3_inlines(&tab.title));
                    parts.push(plain_text_of_v3_blocks(&tab.blocks));
                }
            }
            BlockIrV3::Table {
                caption,
                header,
                rows,
                ..
            } => {
                parts.push(plain_text_of_v3_inlines(caption));
                for c in header {
                    parts.push(plain_text_of_v3_inlines(c));
                }
                for r in rows {
                    for c in r {
                        parts.push(plain_text_of_v3_inlines(c));
                    }
                }
            }
            BlockIrV3::Equation { tex, .. } => parts.push(tex.clone()),
            BlockIrV3::Code { code, .. } => parts.push(code.clone()),
            BlockIrV3::Figure { caption, alt, .. } => {
                let c = plain_text_of_v3_inlines(caption);
                parts.push(if c.is_empty() { alt.clone() } else { c });
            }
            BlockIrV3::FigureGroup { caption, .. } => parts.push(plain_text_of_v3_inlines(caption)),
            BlockIrV3::Output { .. } | BlockIrV3::BibliographySlot | BlockIrV3::ThematicBreak => {}
        }
    }
    parts
        .into_iter()
        .filter(|s| !s.trim().is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

fn plain_text_of_v3_inlines(inlines: &[InlineIrV3]) -> String {
    let mut out = String::new();
    for i in inlines {
        match i {
            InlineIrV3::Text { value }
            | InlineIrV3::Code { value }
            | InlineIrV3::Markup { value } => out.push_str(value),
            InlineIrV3::Math { tex, .. } => out.push_str(tex),
            InlineIrV3::Emphasis { children }
            | InlineIrV3::Strong { children }
            | InlineIrV3::Strikethrough { children }
            | InlineIrV3::Link { children, .. } => {
                out.push_str(&plain_text_of_v3_inlines(children));
            }
            InlineIrV3::SoftBreak | InlineIrV3::HardBreak => out.push(' '),
            InlineIrV3::Ref {
                items, custom_text, ..
            } => {
                if let Some(t) = custom_text {
                    out.push_str(t);
                } else {
                    for (idx, it) in items.iter().enumerate() {
                        if idx > 0 {
                            out.push_str(", ");
                        }
                        if let Some(n) = &it.number {
                            out.push_str(n);
                        } else if let Some(t) = &it.title {
                            out.push_str(t);
                        } else {
                            out.push_str(&it.target_id);
                        }
                    }
                }
            }
            InlineIrV3::Citation { rendered, .. } => {
                for s in rendered {
                    out.push_str(&s.text);
                }
            }
            InlineIrV3::InlineImage { alt, .. } => out.push_str(alt),
            InlineIrV3::FootnoteRef { .. } => {}
        }
    }
    out
}

fn count_words_in_blocks(blocks: &[BlockIrV3]) -> (usize, usize) {
    count_words_str(&plain_text_of_v3_blocks(blocks))
}

fn count_words_str(text: &str) -> (usize, usize) {
    let mut cjk = 0usize;
    let mut latin = 0usize;
    let mut in_word = false;
    for ch in text.chars() {
        if is_cjk(ch) {
            cjk += 1;
            in_word = false;
        } else if ch.is_alphanumeric() {
            if !in_word {
                latin += 1;
                in_word = true;
            }
        } else {
            in_word = false;
        }
    }
    let words = cjk + latin;
    let minutes = (words / 220).max(1);
    (words, minutes)
}

fn is_cjk(ch: char) -> bool {
    matches!(
        ch as u32,
        0x3040..=0x30FF | 0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xAC00..=0xD7AF | 0xF900..=0xFAFF
    )
}

fn loc(src: &SourceFile, start: usize, end: usize) -> SourceLocationV3 {
    SourceLocationV3 {
        file: src.id.clone(),
        start,
        end,
        position: src.position(start),
        cell: None,
    }
}

fn make_diag(
    code: &str,
    severity: Severity,
    key: &str,
    params: BTreeMap<String, String>,
    fallback_message: String,
    primary: Option<SourceLocationV3>,
    related: Vec<RelatedLocationV3>,
) -> EngineDiagnosticV3 {
    EngineDiagnosticV3 {
        code: code.to_owned(),
        severity,
        key: key.to_owned(),
        params,
        fallback_message,
        primary,
        related,
    }
}

fn from_core_diag(
    d: &Diagnostic,
    key: &str,
    params: BTreeMap<String, String>,
) -> EngineDiagnosticV3 {
    let primary = d.primary.as_ref().map(|sp| SourceLocationV3 {
        file: sp.source.clone(),
        start: sp.start,
        end: sp.end,
        position: d.position.clone(),
        cell: sp.cell.clone(),
    });
    let related = d
        .related
        .iter()
        .enumerate()
        .map(|(i, sp)| RelatedLocationV3 {
            key: "related_location".into(),
            params: BTreeMap::new(),
            fallback_message: "Related location".into(),
            location: SourceLocationV3 {
                file: sp.source.clone(),
                start: sp.start,
                end: sp.end,
                position: d.related_positions.get(i).cloned(),
                cell: sp.cell.clone(),
            },
        })
        .collect();
    EngineDiagnosticV3 {
        code: d.code.clone(),
        severity: d.severity.clone(),
        key: key.to_owned(),
        params,
        fallback_message: d.message.clone(),
        primary,
        related,
    }
}

fn diag_key_for_code(code: &str) -> &'static str {
    match code {
        "E0002" => "config_error",
        "E0003" => "io_error",
        "E0101" => "unclosed_block",
        "E0102" => "duplicate_attribute",
        "E0103" => "invalid_attribute",
        "E0104" => "unsupported_nesting",
        "E0105" => "heading_mismatch",
        "E0106" => "include_removed_in_v2",
        "E0107" => "math_macro_error",
        "E0201" => "unresolved_reference",
        "E0202" => "duplicate_id",
        "E0204" => "invalid_proof_target",
        "E0205" => "unnumbered_ref_format",
        "E0206" => "invalid_id",
        "E0301" => "invalid_counter",
        "E0401" => "missing_bibliography_key",
        "E0402" => "duplicate_bibliography_key",
        "E0501" => "untrusted_notebook",
        "E0502" => "notebook_execution_failed",
        "E0505" => "notebook_output_too_large",
        "E0701" => "invalid_layout",
        "E0702" => "invalid_asset",
        "W0203" => "id_prefix_warning",
        "W0601" => "dependency_cycle",
        _ => "diagnostic",
    }
}

fn push_parse_diags(doc: &DocumentParseResult, out: &mut Vec<EngineDiagnosticV3>) {
    for d in &doc.parsed.diagnostics {
        out.push(from_core_diag(
            d,
            diag_key_for_code(&d.code),
            BTreeMap::new(),
        ));
    }
}

fn push_core_diags(diags: &[Diagnostic], out: &mut Vec<EngineDiagnosticV3>) {
    for d in diags {
        out.push(from_core_diag(
            d,
            diag_key_for_code(&d.code),
            BTreeMap::new(),
        ));
    }
}

fn convert_bib_diag(d: &Diagnostic) -> EngineDiagnosticV3 {
    let mut params = BTreeMap::new();
    if d.code == "E0401"
        && let Some(key) = &d.target
    {
        params.insert("key".into(), key.clone());
    }
    from_core_diag(d, diag_key_for_code(&d.code), params)
}

fn fuzzy_id_suggestion(target: &str, candidates: &[String]) -> Option<String> {
    let mut ranked: Vec<(usize, &str)> = candidates
        .iter()
        .map(|k| (levenshtein(target, k), k.as_str()))
        .filter(|(dist, _)| *dist <= 4)
        .collect();
    ranked.sort();
    ranked.dedup_by(|a, b| a.1 == b.1);
    let top: Vec<&str> = ranked.into_iter().take(3).map(|(_, id)| id).collect();
    if top.is_empty() {
        None
    } else {
        Some(top.join(", "))
    }
}

fn convert_resolve_diag(
    d: &Diagnostic,
    work_id: &str,
    candidate_ids: &[String],
    prev_history: Option<&SymbolHistorySnapshot>,
    current_snapshot: &SymbolHistorySnapshot,
    current_spans: &BTreeMap<String, SourceSpan>,
) -> EngineDiagnosticV3 {
    if d.code == "E0201"
        && let Some(target) = &d.target
    {
        let mut base = from_core_diag(d, "unresolved_reference", BTreeMap::new());
        if let Some(prev) = prev_history {
            match match_missing_target(work_id, target, prev, current_snapshot, current_spans) {
                HistoryMatch::Renamed {
                    new_display_id,
                    kind,
                    source,
                    new_span,
                    ..
                } => {
                    base.key = "unresolved_reference_renamed".into();
                    base.params = BTreeMap::from([
                        ("target".into(), target.clone()),
                        ("renamed_to".into(), new_display_id.clone()),
                        ("kind".into(), kind),
                        ("source".into(), source.clone()),
                    ]);
                    base.fallback_message = format!(
                        "Reference target `{target}` not found; history diff indicates it was likely renamed to `{new_display_id}` in {source}"
                    );
                    if let Some(sp) = new_span {
                        base.related.push(RelatedLocationV3 {
                            key: "symbol_renamed_here".into(),
                            params: BTreeMap::from([
                                ("old_id".into(), target.clone()),
                                ("new_id".into(), new_display_id.clone()),
                            ]),
                            fallback_message: format!(
                                "Likely renamed definition `{new_display_id}` is located here"
                            ),
                            location: SourceLocationV3 {
                                file: sp.source,
                                start: sp.start,
                                end: sp.end,
                                position: None,
                                cell: sp.cell,
                            },
                        });
                    }
                    return base;
                }
                HistoryMatch::AmbiguousRename {
                    candidates,
                    previous_source,
                } => {
                    let joined = candidates.join(", ");
                    base.key = "unresolved_reference_removed".into();
                    base.params = BTreeMap::from([
                        ("target".into(), target.clone()),
                        ("previous_source".into(), previous_source.clone()),
                        ("suggestion".into(), joined.clone()),
                    ]);
                    base.fallback_message = format!(
                        "Reference target `{target}` not found (previously defined in {previous_source}); possible renamed targets: `{joined}`"
                    );
                    return base;
                }
                HistoryMatch::Removed {
                    previous_source,
                    kind,
                } => {
                    base.key = "unresolved_reference_removed".into();
                    let mut params = BTreeMap::from([
                        ("target".into(), target.clone()),
                        ("previous_source".into(), previous_source.clone()),
                        ("kind".into(), kind),
                    ]);
                    if let Some(sugg) = fuzzy_id_suggestion(target, candidate_ids) {
                        params.insert("suggestion".into(), sugg.clone());
                        base.fallback_message = format!(
                            "Reference target `{target}` not found (previously defined in {previous_source}, now removed); did you mean `{sugg}`?"
                        );
                    } else {
                        base.fallback_message = format!(
                            "Reference target `{target}` not found (previously defined in {previous_source}, now removed)"
                        );
                    }
                    base.params = params;
                    return base;
                }
                HistoryMatch::Unknown => {}
            }
        }
        let mut params = BTreeMap::from([("target".into(), target.clone())]);
        if let Some(sugg) = fuzzy_id_suggestion(target, candidate_ids) {
            params.insert("suggestion".into(), sugg.clone());
            base.fallback_message =
                format!("Reference target `{target}` not found; did you mean `{sugg}`?");
        } else {
            base.fallback_message = format!("Reference target `{target}` not found");
        }
        base.params = params;
        return base;
    }
    from_core_diag(d, diag_key_for_code(&d.code), BTreeMap::new())
}

fn is_downgradable_in_loose_mode(diag: &EngineDiagnosticV3) -> bool {
    if diag.severity != Severity::Error {
        return false;
    }
    match diag.code.as_str() {
        "E0102" | "E0103" => true,
        "E0105" => matches!(
            diag.key.as_str(),
            "title_mismatch" | "missing_blog_h1" | "heading_mismatch" | "duplicate_chapter_h1"
        ),
        "E0107" => true,
        "E0201" | "E0204" | "E0205" => true,
        "E0401" => true,
        "E0002" => diag.key == "unknown_frontmatter_key",
        _ => false,
    }
}

fn apply_compiler_mode(diags: &mut [EngineDiagnosticV3], mode: CompilerMode) {
    if mode != CompilerMode::Loose {
        return;
    }
    for d in diags.iter_mut() {
        if is_downgradable_in_loose_mode(d) {
            d.severity = Severity::Warning;
        }
    }
}

fn populate_missing_positions(
    diags: &mut [EngineDiagnosticV3],
    project_root: &Path,
    canon_root: &Path,
) {
    let mut file_cache: BTreeMap<String, Option<SourceFile>> = BTreeMap::new();
    let resolve_loc = |loc: &mut SourceLocationV3,
                       cache: &mut BTreeMap<String, Option<SourceFile>>| {
        if loc.position.is_some() || loc.file.is_empty() || loc.cell.is_some() {
            return;
        }
        let src_opt = cache.entry(loc.file.clone()).or_insert_with(|| {
            read_safe_utf8(project_root, canon_root, &loc.file)
                .ok()
                .map(|text| SourceFile::new(&loc.file, text))
        });
        if let Some(src) = src_opt {
            let clamped = loc.start.min(src.text.len());
            loc.position = src.position(clamped);
        }
    };

    for diag in diags.iter_mut() {
        if let Some(primary) = diag.primary.as_mut() {
            resolve_loc(primary, &mut file_cache);
        }
        for rel in diag.related.iter_mut() {
            resolve_loc(&mut rel.location, &mut file_cache);
        }
    }
}

fn has_errors(diags: &[EngineDiagnosticV3]) -> bool {
    diags.iter().any(|d| d.severity == Severity::Error)
}

fn sort_diagnostics(diags: &mut Vec<EngineDiagnosticV3>) {
    diags.sort_by(|a, b| {
        let a_file = a.primary.as_ref().map(|p| p.file.as_str()).unwrap_or("");
        let b_file = b.primary.as_ref().map(|p| p.file.as_str()).unwrap_or("");
        let a_start = a.primary.as_ref().map(|p| p.start).unwrap_or(0);
        let b_start = b.primary.as_ref().map(|p| p.start).unwrap_or(0);
        a_file
            .cmp(b_file)
            .then(a_start.cmp(&b_start))
            .then(a.code.cmp(&b.code))
            .then(a.key.cmp(&b.key))
            .then(a.fallback_message.cmp(&b.fallback_message))
    });
    diags.dedup();
}

fn fail_report(
    config_error: bool,
    mut diagnostics: Vec<EngineDiagnosticV3>,
) -> EngineCompileReport {
    sort_diagnostics(&mut diagnostics);
    EngineCompileReport {
        ok: false,
        config_error,
        diagnostics: DiagnosticsReportV3 {
            schema_version: IR_V3_SCHEMA_VERSION,
            diagnostics,
        },
        site_ir: None,
        graph: None,
        search: None,
        assets_manifest: None,
    }
}

fn io_err(key: &str, e: &std::io::Error) -> EngineDiagnosticV3 {
    make_diag(
        "E0003",
        Severity::Error,
        key,
        BTreeMap::new(),
        format!("I/O error: {e}"),
        None,
        Vec::new(),
    )
}

fn ser_err(e: &serde_json::Error) -> EngineDiagnosticV3 {
    make_diag(
        "E0003",
        Severity::Error,
        "serialize_ir_failed",
        BTreeMap::new(),
        format!("Failed to serialize JSON IR: {e}"),
        None,
        Vec::new(),
    )
}

#[cfg(test)]
mod m41_work_lang_tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn make_temp_project(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir =
            std::env::temp_dir().join(format!("texel-m41-{label}-{}-{nanos}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write(root: &Path, rel: &str, content: &str) {
        let full = root.join(rel);
        if let Some(parent) = full.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(full, content).unwrap();
    }

    #[test]
    fn work_level_lang_is_preserved_for_books_and_blogs() {
        let root = make_temp_project("work-lang");
        write(
            &root,
            "books/en-book/index.md",
            "---\ntitle: English Book\nlang: en\nchapters:\n  - ch1.md\n---\n",
        );
        write(&root, "books/en-book/ch1.md", "# Limits\n\nBody.\n");
        write(
            &root,
            "books/default-book/index.md",
            "---\ntitle: Default Book\nchapters:\n  - ch1.md\n---\n",
        );
        write(&root, "books/default-book/ch1.md", "# Intro\n\nBody.\n");
        write(
            &root,
            "blogs/ja-post/index.md",
            "---\ntitle: 日本語記事\nlang: ja\n---\n\n# 日本語記事\n\n本文。\n",
        );

        let report = run_engine(&EngineCompileRequest {
            project_root: root.clone(),
            out_ir: None,
            config: EngineConfig::default(),
            execute: false,
            no_cache: true,
            jobs: None,
        });
        assert!(
            report.ok,
            "unexpected diagnostics: {:?}",
            report.diagnostics
        );
        let ir = report.site_ir.expect("site_ir");

        let mut langs: BTreeMap<String, Option<String>> = BTreeMap::new();
        for w in &ir.works {
            match w {
                WorkIrV3::Book(b) => {
                    langs.insert(b.id.clone(), b.meta.lang.clone());
                }
                WorkIrV3::Blog(p) => {
                    langs.insert(p.id.clone(), p.meta.lang.clone());
                }
            }
        }
        assert_eq!(langs.get("en-book"), Some(&Some("en".to_owned())));
        assert_eq!(langs.get("default-book"), Some(&None));
        assert_eq!(langs.get("ja-post"), Some(&Some("ja".to_owned())));

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn part_and_chapter_lang_or_locale_are_strictly_forbidden() {
        let root = make_temp_project("intra-book-lang");
        write(
            &root,
            "books/guide/index.md",
            "---\ntitle: Guide\nlang: zh-CN\nparts:\n  - p1\n---\n",
        );
        write(
            &root,
            "books/guide/p1/index.md",
            "---\ntitle: Part One\nlang: en\nchapters:\n  - ch1.md\n  - ch2.md\n---\n",
        );
        write(
            &root,
            "books/guide/p1/ch1.md",
            "---\nlang: ja\n---\n\n# Chapter One\n\nBody.\n",
        );
        write(
            &root,
            "books/guide/p1/ch2.md",
            "---\nlocale: en\n---\n\n# Chapter Two\n\nBody.\n",
        );

        let report = run_engine(&EngineCompileRequest {
            project_root: root.clone(),
            out_ir: None,
            config: EngineConfig::default(),
            execute: false,
            no_cache: true,
            jobs: None,
        });
        assert!(!report.ok, "expected intra-book lang to fail");
        let forbidden: Vec<_> = report
            .diagnostics
            .diagnostics
            .iter()
            .filter(|d| d.code == "E0002" && d.key == "intra_book_lang_forbidden")
            .collect();
        assert_eq!(
            forbidden.len(),
            3,
            "expected 3 intra_book_lang_forbidden errors (part + 2 chapters), got: {:?}",
            report.diagnostics.diagnostics
        );

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn empty_or_invalid_lang_tag_is_rejected() {
        let root = make_temp_project("invalid-lang");
        write(
            &root,
            "books/bad/index.md",
            "---\ntitle: Bad\nlang: \"zh/CN\"\nchapters:\n  - ch1.md\n---\n",
        );
        write(&root, "books/bad/ch1.md", "# Chapter\n\nBody.\n");
        write(
            &root,
            "blogs/empty/index.md",
            "---\ntitle: Empty\nlang: \"\"\n---\n\n# Empty\n\nBody.\n",
        );

        let report = run_engine(&EngineCompileRequest {
            project_root: root.clone(),
            out_ir: None,
            config: EngineConfig::default(),
            execute: false,
            no_cache: true,
            jobs: None,
        });
        assert!(!report.ok);
        let keys: BTreeSet<&str> = report
            .diagnostics
            .diagnostics
            .iter()
            .map(|d| d.key.as_str())
            .collect();
        assert!(keys.contains("invalid_lang_tag"), "got keys: {keys:?}");
        assert!(
            keys.contains("empty_frontmatter_field"),
            "got keys: {keys:?}"
        );

        let _ = fs::remove_dir_all(&root);
    }
}

#[cfg(test)]
mod m42_parallel_tests {
    use super::*;
    use crate::notebook_trust::{WorkerCellOutputs, WorkerOutput, read_cache, write_cache};
    use std::time::{SystemTime, UNIX_EPOCH};

    fn make_temp_project(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir =
            std::env::temp_dir().join(format!("texel-m42-{label}-{}-{nanos}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write(root: &Path, rel: &str, content: &str) {
        let full = root.join(rel);
        if let Some(parent) = full.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(full, content).unwrap();
    }

    fn collect_dir_bytes(dir: &Path) -> BTreeMap<String, Vec<u8>> {
        fn walk(base: &Path, cur: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
            let mut entries: Vec<_> = fs::read_dir(cur).unwrap().map(|e| e.unwrap()).collect();
            entries.sort_by_key(|e| e.file_name());
            for entry in entries {
                let p = entry.path();
                if p.is_dir() {
                    walk(base, &p, out);
                } else {
                    let rel = p
                        .strip_prefix(base)
                        .unwrap()
                        .to_string_lossy()
                        .replace('\\', "/");
                    out.insert(rel, fs::read(&p).unwrap());
                }
            }
        }
        let mut out = BTreeMap::new();
        walk(dir, dir, &mut out);
        out
    }

    #[test]
    fn parallel_jobs_1_vs_4_produces_byte_identical_ir_artifacts() {
        let root = make_temp_project("determinism");
        let svg = r#"<svg xmlns="http://www.w3.org/2000/svg" width="40" height="40"><circle cx="20" cy="20" r="15"/></svg>"#;

        // Book 1 with 2 parts, 12 markdown chapters, 2 notebooks, 1 appendix
        write(
            &root,
            "books/alpha/index.md",
            "---\nid: alpha\ntitle: Alpha Book\nlang: en\nparts:\n  - part-a\n  - part-b\nappendices:\n  - app.md\n---\n\nBook intro.\n",
        );
        let part_a_chs: Vec<String> = (1..=6).map(|i| format!("ch{i:02}.md")).collect();
        let mut part_b_chs: Vec<String> = (7..=12).map(|i| format!("ch{i:02}.md")).collect();
        part_b_chs.push("nb1.ipynb".into());
        part_b_chs.push("nb2.ipynb".into());
        write(
            &root,
            "books/alpha/part-a/index.md",
            &format!(
                "---\nid: part-a\ntitle: Part A\nchapters:\n{}\n---\n",
                part_a_chs
                    .iter()
                    .map(|c| format!("  - {c}"))
                    .collect::<Vec<_>>()
                    .join("\n")
            ),
        );
        write(
            &root,
            "books/alpha/part-b/index.md",
            &format!(
                "---\nid: part-b\ntitle: Part B\nchapters:\n{}\n---\n",
                part_b_chs
                    .iter()
                    .map(|c| format!("  - {c}"))
                    .collect::<Vec<_>>()
                    .join("\n")
            ),
        );
        write(&root, "books/alpha/part-a/assets/dot.svg", svg);
        for i in 1..=6 {
            let dep = if i > 1 {
                format!(" depends-on=\"thm-a{:02}\"", i - 1)
            } else {
                String::new()
            };
            write(
                &root,
                &format!("books/alpha/part-a/ch{i:02}.md"),
                &format!(
                    "---\nid: ch-a{i:02}\n---\n\n# Chapter A{i}\n\n## Sec {i} {{#sec-a{i:02}}}\n\n::: theorem {{#thm-a{i:02}{dep}}}\nValue $x_{i} = {i}$.\n:::\n\n![Dot](assets/dot.svg){{#fig-a{i:02}}}\n"
                ),
            );
        }
        for i in 7..=12 {
            write(
                &root,
                &format!("books/alpha/part-b/ch{i:02}.md"),
                &format!(
                    "---\nid: ch-b{i:02}\n---\n\n# Chapter B{i}\n\n## Sec {i} {{#sec-b{i:02}}}\n\nSee @thm-a01.\n"
                ),
            );
        }
        for n in 1..=2 {
            let nb = serde_json::json!({
                "nbformat": 4,
                "nbformat_minor": 5,
                "metadata": {},
                "cells": [
                    {"cell_type": "markdown", "id": format!("m{n}"), "metadata": {}, "source": format!("# Notebook {n}\n\n## Run {n}\n")},
                    {
                        "cell_type": "code",
                        "id": format!("c{n}"),
                        "metadata": {},
                        "execution_count": 1,
                        "source": format!("print({n} * 10)"),
                        "outputs": [
                            {"output_type": "stream", "name": "stdout", "text": format!("{}\n", n * 10)}
                        ]
                    }
                ]
            });
            write(
                &root,
                &format!("books/alpha/part-b/nb{n}.ipynb"),
                &serde_json::to_string_pretty(&nb).unwrap(),
            );
        }
        write(
            &root,
            "books/alpha/app.md",
            "---\nid: app-one\n---\n\n# Appendix One\n\nExtra.\n",
        );

        // 10 blogs referencing book theorems
        for b in 1..=10 {
            write(
                &root,
                &format!("blogs/post-{b:02}/index.md"),
                &format!(
                    "---\ntitle: Post {b:02}\ndate: 2026-05-{b:02}\ntags: [math, batch]\n---\n\n# Post {b:02}\n\nRef @ref(alpha::thm-a01).\n"
                ),
            );
        }

        let out_j1 = make_temp_project("out-j1");
        let out_j4 = make_temp_project("out-j4");

        let r1 = run_engine(&EngineCompileRequest {
            project_root: root.clone(),
            out_ir: Some(out_j1.clone()),
            config: EngineConfig::default(),
            execute: false,
            no_cache: true,
            jobs: Some(1),
        });
        assert!(r1.ok, "serial run failed: {:?}", r1.diagnostics);

        let mut cfg_par = EngineConfig::default();
        cfg_par.notebook.max_concurrency = Some(2);
        let r4 = run_engine(&EngineCompileRequest {
            project_root: root.clone(),
            out_ir: Some(out_j4.clone()),
            config: cfg_par,
            execute: false,
            no_cache: true,
            jobs: Some(4),
        });
        assert!(r4.ok, "parallel run failed: {:?}", r4.diagnostics);

        let files_j1 = collect_dir_bytes(&out_j1);
        let files_j4 = collect_dir_bytes(&out_j4);
        assert_eq!(
            files_j1.keys().collect::<Vec<_>>(),
            files_j4.keys().collect::<Vec<_>>(),
            "output file lists must match"
        );
        for (rel, b1) in &files_j1 {
            assert_eq!(
                b1, &files_j4[rel],
                "IR artifact `{rel}` differed between --jobs 1 and --jobs 4"
            );
        }

        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&out_j1);
        let _ = fs::remove_dir_all(&out_j4);
    }

    #[test]
    fn parallel_diagnostics_match_serial_under_errors() {
        let root = make_temp_project("diag-order");
        write(
            &root,
            "books/errbook/index.md",
            "---\ntitle: Err Book\nchapters:\n  - c1.md\n  - c2.md\n  - c3.md\n  - c4.md\n---\n",
        );
        write(
            &root,
            "books/errbook/c1.md",
            "---\nlang: en\n---\n\n# C1\n\n@missing-a\n",
        );
        write(&root, "books/errbook/c2.md", "# C2\n\n\\include{bad.md}\n");
        write(
            &root,
            "books/errbook/c3.md",
            "---\ntitle: Wrong\n---\n\n# Right\n",
        );
        write(
            &root,
            "books/errbook/c4.md",
            "---\nlocale: ja\n---\n\n# C4\n",
        );

        let r1 = run_engine(&EngineCompileRequest {
            project_root: root.clone(),
            out_ir: None,
            config: EngineConfig::default(),
            execute: false,
            no_cache: true,
            jobs: Some(1),
        });
        let r4 = run_engine(&EngineCompileRequest {
            project_root: root.clone(),
            out_ir: None,
            config: EngineConfig::default(),
            execute: false,
            no_cache: true,
            jobs: Some(4),
        });
        assert!(!r1.ok && !r4.ok);
        assert_eq!(r1.diagnostics, r4.diagnostics);

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn concurrent_notebook_cache_writes_are_atomic_and_valid() {
        let root = make_temp_project("cache-atomic");
        let sample = vec![WorkerCellOutputs {
            cell_id: "cell-1".into(),
            outputs: vec![WorkerOutput {
                output_type: "stream".into(),
                name: Some("stdout".into()),
                text: Some("42\n".into()),
                data: None,
                ename: None,
                evalue: None,
                traceback: None,
            }],
        }];
        let key = "0123456789abcdef";
        std::thread::scope(|s| {
            for _ in 0..8 {
                let root_ref = &root;
                let sample_ref = &sample;
                s.spawn(move || {
                    for _ in 0..5 {
                        write_cache(root_ref, key, sample_ref);
                        let _ = read_cache(root_ref, key);
                    }
                });
            }
        });
        let loaded = read_cache(&root, key).expect("cache entry must remain readable and valid");
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].cell_id, "cell-1");
        let _ = fs::remove_dir_all(&root);
    }
}

#[cfg(test)]
mod m43_tabs_tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    fn make_temp_project(tag: &str) -> PathBuf {
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("texel-m43-{tag}-{}-{id}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write(root: &Path, rel: &str, content: &str) {
        let full = root.join(rel);
        if let Some(parent) = full.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(full, content).unwrap();
    }

    #[test]
    fn tabs_block_compiles_with_nested_math_code_refs_cites_and_sync() {
        let root = make_temp_project("valid");
        let out_ir = make_temp_project("valid-ir");
        write(
            &root,
            "refs.bib",
            "@book{knuth,\n  author = {Donald E. Knuth},\n  title = {The TeXbook},\n  year = {1984}\n}\n",
        );
        write(
            &root,
            "books/demo/index.md",
            "---\ntitle: Tabs Demo\nchapters:\n  - ch1.md\n---\n",
        );
        write(
            &root,
            "books/demo/ch1.md",
            "# Multi-Tab Chapter\n\n\
See hidden equation @eq-tab-rs and citation in tabs.\n\n\
:::: tabs {#tabs-lang sync=\"lang\" default=\"rs\"}\n\
::: tab {title=\"Python\" key=\"py\"}\n\
```python\n\
print(42)\n\
```\n\
:::\n\
::: tab {title=\"Rust\" key=\"rs\"}\n\
$$\n\
E = mc^2\n\
$$ {#eq-tab-rs}\n\n\
Cited work [@knuth].\n\
:::\n\
::::\n\n\
:::: tabs {default=1}\n\
::: tab {title=\"First\"}\n\
Alpha\n\
:::\n\
::: tab {title=\"Second\"}\n\
Beta\n\
:::\n\
::::\n",
        );

        let mut cfg = EngineConfig::default();
        cfg.bibliography.sources = vec!["refs.bib".into()];
        let out = run_engine(&EngineCompileRequest {
            project_root: root.clone(),
            out_ir: Some(out_ir.clone()),
            config: cfg,
            execute: false,
            no_cache: true,
            jobs: Some(1),
        });
        assert!(
            out.ok,
            "expected clean build, diagnostics: {:?}",
            out.diagnostics
        );

        let site_ir: SiteIrV3 =
            serde_json::from_str(&fs::read_to_string(out_ir.join("site-ir.json")).unwrap())
                .unwrap();
        assert!(
            site_ir.symbols.contains_key("demo::eq-tab-rs"),
            "equation inside tab must be registered in symbol table"
        );
        assert!(
            site_ir.previews.contains_key("demo::eq-tab-rs"),
            "equation inside tab must have a preview entry"
        );

        let book = match &site_ir.works[0] {
            WorkIrV3::Book(b) => b,
            _ => panic!("expected book"),
        };
        let intro_blocks = &book.chapters[0].intro_blocks;
        let tabs_blocks: Vec<_> = intro_blocks
            .iter()
            .filter_map(|b| match b {
                BlockIrV3::Tabs {
                    meta,
                    sync,
                    default_index,
                    items,
                } => Some((meta, sync, *default_index, items)),
                _ => None,
            })
            .collect();
        assert_eq!(tabs_blocks.len(), 2);
        assert_eq!(tabs_blocks[0].0.id.as_deref(), Some("tabs-lang"));
        assert_eq!(tabs_blocks[0].1.as_deref(), Some("lang"));
        assert_eq!(
            tabs_blocks[0].2, 1,
            "default=\"rs\" should resolve to index 1"
        );
        assert_eq!(tabs_blocks[0].3.len(), 2);
        assert_eq!(tabs_blocks[0].3[0].key, "py");
        assert_eq!(tabs_blocks[0].3[1].key, "rs");

        assert_eq!(tabs_blocks[1].1, &None);
        assert_eq!(
            tabs_blocks[1].2, 1,
            "zero-based default=1 should resolve to index 1"
        );

        let search_json = fs::read_to_string(out_ir.join("search.json")).unwrap();
        assert!(search_json.contains("Alpha"));
        assert!(search_json.contains("Beta"));

        // Second run must be byte-identical.
        let out_ir2 = make_temp_project("valid-ir2");
        let mut cfg2 = EngineConfig::default();
        cfg2.bibliography.sources = vec!["refs.bib".into()];
        let out2 = run_engine(&EngineCompileRequest {
            project_root: root.clone(),
            out_ir: Some(out_ir2.clone()),
            config: cfg2,
            execute: false,
            no_cache: true,
            jobs: Some(1),
        });
        assert!(out2.ok);
        assert_eq!(
            fs::read(out_ir.join("site-ir.json")).unwrap(),
            fs::read(out_ir2.join("site-ir.json")).unwrap()
        );

        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&out_ir);
        let _ = fs::remove_dir_all(&out_ir2);
    }

    #[test]
    fn tabs_validation_errors_emit_e0103() {
        let cases: &[(&str, &str)] = &[
            ("empty-tabs", ":::: tabs\n::::\n"),
            (
                "non-tab-child",
                ":::: tabs\nLoose paragraph.\n::: tab {title=\"A\"}\nBody\n:::\n::::\n",
            ),
            ("standalone-tab", "::: tab {title=\"Orphan\"}\nBody\n:::\n"),
            ("missing-title", ":::: tabs\n::: tab\nBody\n:::\n::::\n"),
            (
                "empty-title",
                ":::: tabs\n::: tab {title=\"   \"}\nBody\n:::\n::::\n",
            ),
            (
                "default-out-of-range",
                ":::: tabs {default=3}\n::: tab {title=\"A\"}\n1\n:::\n::: tab {title=\"B\"}\n2\n:::\n::::\n",
            ),
            (
                "default-equal-to-length",
                ":::: tabs {default=1}\n::: tab {title=\"A\"}\n1\n:::\n::::\n",
            ),
            (
                "default-unknown-key",
                ":::: tabs {default=\"missing\"}\n::: tab {title=\"A\" key=\"a\"}\n1\n:::\n::::\n",
            ),
            (
                "empty-sync",
                ":::: tabs {sync=\"\"}\n::: tab {title=\"A\"}\n1\n:::\n::::\n",
            ),
        ];

        for (name, snippet) in cases {
            let root = make_temp_project(name);
            write(
                &root,
                "blogs/post/index.md",
                &format!("---\ntitle: Case {name}\n---\n\n# Case {name}\n\n{snippet}"),
            );
            let res = run_engine(&EngineCompileRequest {
                project_root: root.clone(),
                out_ir: None,
                config: EngineConfig::default(),
                execute: false,
                no_cache: true,
                jobs: Some(1),
            });
            assert!(
                !res.ok,
                "case `{name}` should fail validation but succeeded"
            );
            assert!(
                res.diagnostics
                    .diagnostics
                    .iter()
                    .any(|d| d.code == "E0103"),
                "case `{name}` expected E0103 diagnostic, got: {:?}",
                res.diagnostics
            );
            let _ = fs::remove_dir_all(&root);
        }
    }

    #[test]
    fn inline_math_in_environment_and_heading_titles_parses_to_math_inlines() {
        let root = make_temp_project("math-titles");
        write(
            &root,
            "books/measure/index.md",
            "---\ntitle: '测度论与 $\\sigma$-代数'\nchapters:\n  - ch1.md\n---\n\n# 测度论与 $\\sigma$-代数\n\n简介。\n",
        );
        write(
            &root,
            "books/measure/ch1.md",
            "---\ntitle: '生成的 $\\sigma$-代数'\n---\n\n# 生成的 $\\sigma$-代数\n\n## Borel $\\sigma$-代数\n\n### $\\sigma$-有限测度\n\n::: definition {#def-sigma title=\"生成的 $\\\\sigma$-代数与 Borel $\\\\sigma$-代数\"}\n设 $\\mathcal{C}$ 为子集族。\n:::\n",
        );
        write(
            &root,
            "blogs/sigma/index.md",
            "---\ntitle: '关于 $\\sigma$-代数'\ndate: 2026-05-01\n---\n\n# 关于 $\\sigma$-代数\n\n正文。\n",
        );

        let res = run_engine(&EngineCompileRequest {
            project_root: root.clone(),
            out_ir: None,
            config: EngineConfig::default(),
            execute: false,
            no_cache: true,
            jobs: Some(1),
        });
        assert!(res.ok, "expected clean compile, got: {:?}", res.diagnostics);
        let ir = res.site_ir.expect("site_ir");
        let book = ir
            .works
            .iter()
            .find_map(|w| match w {
                WorkIrV3::Book(b) => Some(b),
                _ => None,
            })
            .expect("book");
        let has_sigma = |inlines: &[InlineIrV3]| {
            inlines
                .iter()
                .any(|i| matches!(i, InlineIrV3::Math { tex, .. } if tex == "\\sigma"))
        };
        assert!(
            book.meta.title_inlines.as_deref().is_some_and(has_sigma),
            "expected Math(\\sigma) in book title_inlines, got: {:?}",
            book.meta.title_inlines
        );
        let ch = &book.chapters[0];
        assert!(
            ch.title_inlines.as_deref().is_some_and(has_sigma),
            "expected Math(\\sigma) in chapter title_inlines, got: {:?}",
            ch.title_inlines
        );
        let sec = &ch.sections[0];
        assert!(
            sec.title_inlines.as_deref().is_some_and(has_sigma),
            "expected Math(\\sigma) in section title_inlines, got: {:?}",
            sec.title_inlines
        );
        assert!(
            ch.toc.len() == 2
                && ch
                    .toc
                    .iter()
                    .all(|t| t.title_inlines.as_deref().is_some_and(has_sigma)),
            "expected Math(\\sigma) in all TOC title_inlines, got: {:?}",
            ch.toc
        );
        let env_title = sec
            .blocks
            .iter()
            .find_map(|b| match b {
                BlockIrV3::Environment { meta, .. } => meta.title.as_ref(),
                _ => None,
            })
            .expect("env title");
        assert!(
            has_sigma(env_title),
            "expected Math(\\sigma) in environment title, got: {env_title:?}"
        );
        let blog = ir
            .works
            .iter()
            .find_map(|w| match w {
                WorkIrV3::Blog(b) => Some(b),
                _ => None,
            })
            .expect("blog");
        assert!(
            blog.meta.title_inlines.as_deref().is_some_and(has_sigma),
            "expected Math(\\sigma) in blog title_inlines, got: {:?}",
            blog.meta.title_inlines
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn expands_math_macros_at_compile_time_across_all_ir_locations() {
        let root = make_temp_project("math-macros-expand");
        write(
            &root,
            "books/analysis/index.md",
            "---\ntitle: '实数集 $\\RR$ 导论'\nchapters:\n  - ch1.md\n---\n\n# 实数集 $\\RR$ 导论\n\n前言中的 $\\eps > 0$。\n",
        );
        write(
            &root,
            "books/analysis/ch1.md",
            "---\ntitle: '范数 $\\norm{x}$ 与 $\\RR$'\n---\n\n# 范数 $\\norm{x}$ 与 $\\RR$\n\n## 内积 $\\ip{x}{y}$\n\n::: definition {#def-norm title=\"范数 $\\\\norm{x}$\"}\n对任意 $x \\in \\RR$，定义 $\\normsq{x} = \\ip{x}{x}$。\n:::\n\n$$\n\\norm{x} = \\sqrt{\\ip{x}{x}} + \\eps\n$$ {#eq-norm}\n",
        );
        write(
            &root,
            "blogs/notes/index.md",
            "---\ntitle: '关于 $\\RR$'\ndate: 2026-05-02\n---\n\n# 关于 $\\RR$\n\n文章中的 $\\norm{v}$。\n",
        );

        let mut cfg = EngineConfig::default();
        cfg.math.macros = BTreeMap::from([
            ("RR".into(), r"\mathbb{R}".into()),
            ("eps".into(), r"\varepsilon".into()),
            ("norm".into(), r"\left\lVert #1 \right\rVert".into()),
            ("ip".into(), r"\langle #1, #2 \rangle".into()),
            ("normsq".into(), r"\norm{#1}^2".into()),
        ]);

        let res = run_engine(&EngineCompileRequest {
            project_root: root.clone(),
            out_ir: None,
            config: cfg,
            execute: false,
            no_cache: true,
            jobs: Some(1),
        });
        assert!(res.ok, "expected clean compile, got: {:?}", res.diagnostics);
        let ir = res.site_ir.expect("site_ir");
        let search = res.search.expect("search");

        let book = ir
            .works
            .iter()
            .find_map(|w| match w {
                WorkIrV3::Book(b) => Some(b),
                _ => None,
            })
            .expect("book");
        let has_math = |inlines: &[InlineIrV3], target: &str| {
            inlines
                .iter()
                .any(|i| matches!(i, InlineIrV3::Math { tex, .. } if tex == target))
        };
        assert!(
            book.meta
                .title_inlines
                .as_deref()
                .is_some_and(|i| has_math(i, r"\mathbb{R}"))
        );
        let ch = &book.chapters[0];
        assert!(
            ch.title_inlines
                .as_deref()
                .is_some_and(|i| has_math(i, r"\left\lVert x \right\rVert"))
        );
        let sec = &ch.sections[0];
        assert!(
            sec.title_inlines
                .as_deref()
                .is_some_and(|i| has_math(i, r"\langle x, y \rangle"))
        );
        let eq_tex = sec
            .blocks
            .iter()
            .find_map(|b| match b {
                BlockIrV3::Equation { tex, .. } => Some(tex.as_str()),
                _ => None,
            })
            .expect("equation");
        assert_eq!(
            eq_tex.trim(),
            r"\left\lVert x \right\rVert = \sqrt{\langle x, x \rangle} + \varepsilon"
        );
        // Preview & search index also receive expanded TeX.
        let eq_preview = ir.previews.get("analysis::eq-norm").expect("eq preview");
        assert!(matches!(
            eq_preview.blocks.first(),
            Some(BlockIrV3::Equation { tex, .. }) if tex.contains(r"\left\lVert x \right\rVert")
        ));
        assert!(
            search
                .items
                .iter()
                .any(|it| it.id == "analysis::eq-norm" && it.text.contains(r"\varepsilon"))
        );

        let blog = ir
            .works
            .iter()
            .find_map(|w| match w {
                WorkIrV3::Blog(b) => Some(b),
                _ => None,
            })
            .expect("blog");
        assert!(
            blog.meta
                .title_inlines
                .as_deref()
                .is_some_and(|i| has_math(i, r"\mathbb{R}"))
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_invalid_and_cyclic_math_macros_and_missing_args() {
        let root = make_temp_project("math-macros-errors");
        write(
            &root,
            "blogs/bad/index.md",
            "---\ntitle: '测试'\ndate: 2026-05-03\n---\n\n# 测试\n\n缺少参数 $\\ip{x}$。\n",
        );

        // 1. Cyclic macro config -> E0002 (config_error = true)
        let mut cyc_cfg = EngineConfig::default();
        cyc_cfg.math.macros =
            BTreeMap::from([("A".into(), r"\B".into()), ("B".into(), r"\A".into())]);
        let cyc_res = run_engine(&EngineCompileRequest {
            project_root: root.clone(),
            out_ir: None,
            config: cyc_cfg,
            execute: false,
            no_cache: true,
            jobs: Some(1),
        });
        assert!(!cyc_res.ok);
        assert!(cyc_res.config_error);
        assert!(
            cyc_res
                .diagnostics
                .diagnostics
                .iter()
                .any(|d| d.code == "E0002" && d.key == "math_macro_cycle")
        );

        // 2. Missing argument during expansion -> E0107 with source location
        let mut missing_cfg = EngineConfig::default();
        missing_cfg.math.macros = BTreeMap::from([("ip".into(), r"\langle #1, #2 \rangle".into())]);
        let missing_res = run_engine(&EngineCompileRequest {
            project_root: root.clone(),
            out_ir: None,
            config: missing_cfg,
            execute: false,
            no_cache: true,
            jobs: Some(1),
        });
        assert!(!missing_res.ok);
        assert!(!missing_res.config_error);
        let diag = missing_res
            .diagnostics
            .diagnostics
            .iter()
            .find(|d| d.code == "E0107" && d.key == "math_macro_missing_argument")
            .expect("missing argument diagnostic");
        let primary = diag.primary.as_ref().expect("primary location");
        assert_eq!(primary.file, "blogs/bad/index.md");
        assert!(primary.position.is_some());

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn history_diff_detects_renamed_and_removed_equation_ids_deterministically() {
        let root = make_temp_project("history-diff");
        write(
            &root,
            "books/analysis/index.md",
            "---\ntitle: '分析'\nchapters:\n  - ch1.md\n  - ch2.md\n---\n",
        );
        write(
            &root,
            "books/analysis/ch1.md",
            "# 第一章\n\n## 恒等式\n\n$$\ne^{i\\pi} + 1 = 0\n$$ {#eq-euler}\n",
        );
        write(
            &root,
            "books/analysis/ch2.md",
            "# 第二章\n\n见 @ref(eq-euler)。\n",
        );
        write(
            &root,
            "blogs/note/index.md",
            "---\ntitle: '随笔'\ndate: 2026-06-01\n---\n\n# 随笔\n\n跨作品引用 @ref(analysis::eq-euler)。\n",
        );

        // 1. Initial successful compile writes `.texel/cache/symbol-history.json` with zero host paths.
        let r1 = run_engine(&EngineCompileRequest {
            project_root: root.clone(),
            out_ir: None,
            config: EngineConfig::default(),
            execute: false,
            no_cache: false,
            jobs: Some(1),
        });
        assert!(r1.ok, "initial compile failed: {:?}", r1.diagnostics);
        let hist_path = root.join(".texel/cache/symbol-history.json");
        assert!(
            hist_path.exists(),
            "expected symbol history snapshot at {}",
            hist_path.display()
        );
        let hist_raw = fs::read_to_string(&hist_path).expect("read history");
        assert!(
            !hist_raw.contains(&root.to_string_lossy().to_string()),
            "history cache must not leak private absolute host paths"
        );

        // 2. Rename equation ID to a completely unrelated identifier (Levenshtein >> 4) without updating refs.
        write(
            &root,
            "books/analysis/ch1.md",
            "# 第一章\n\n## 恒等式\n\n$$\ne^{i\\pi} + 1 = 0\n$$ {#eq-fundamental-bridge-identity}\n",
        );
        let r2 = run_engine(&EngineCompileRequest {
            project_root: root.clone(),
            out_ir: None,
            config: EngineConfig::default(),
            execute: false,
            no_cache: false,
            jobs: Some(1),
        });
        assert!(!r2.ok);
        let local_diag = r2
            .diagnostics
            .diagnostics
            .iter()
            .find(|d| {
                d.code == "E0201"
                    && d.primary
                        .as_ref()
                        .is_some_and(|p| p.file == "books/analysis/ch2.md")
            })
            .expect("local unresolved ref diag");
        assert_eq!(local_diag.key, "unresolved_reference_renamed");
        assert_eq!(
            local_diag.params.get("target").map(String::as_str),
            Some("eq-euler")
        );
        assert_eq!(
            local_diag.params.get("renamed_to").map(String::as_str),
            Some("eq-fundamental-bridge-identity")
        );
        assert_eq!(
            local_diag.params.get("source").map(String::as_str),
            Some("books/analysis/ch1.md")
        );
        assert!(
            local_diag
                .primary
                .as_ref()
                .and_then(|p| p.position.as_ref())
                .is_some()
        );
        let rel = local_diag
            .related
            .iter()
            .find(|r| r.key == "symbol_renamed_here")
            .expect("expected related location pointing to renamed symbol");
        assert_eq!(rel.location.file, "books/analysis/ch1.md");
        assert!(rel.location.position.is_some());

        let cross_diag = r2
            .diagnostics
            .diagnostics
            .iter()
            .find(|d| {
                d.code == "E0201"
                    && d.primary
                        .as_ref()
                        .is_some_and(|p| p.file == "blogs/note/index.md")
            })
            .expect("cross-work unresolved ref diag");
        assert_eq!(cross_diag.key, "unresolved_reference_renamed");
        assert_eq!(
            cross_diag.params.get("renamed_to").map(String::as_str),
            Some("analysis::eq-fundamental-bridge-identity")
        );

        // 3. Failed compile preserves previous baseline so re-running still reports the rename hint.
        let r3 = run_engine(&EngineCompileRequest {
            project_root: root.clone(),
            out_ir: None,
            config: EngineConfig::default(),
            execute: false,
            no_cache: false,
            jobs: Some(1),
        });
        assert!(!r3.ok);
        assert!(
            r3.diagnostics
                .diagnostics
                .iter()
                .any(|d| d.key == "unresolved_reference_renamed"
                    && d.params.get("renamed_to").map(String::as_str)
                        == Some("eq-fundamental-bridge-identity"))
        );

        // 4. `--no-cache` bypasses history lookup.
        let r_nocache = run_engine(&EngineCompileRequest {
            project_root: root.clone(),
            out_ir: None,
            config: EngineConfig::default(),
            execute: false,
            no_cache: true,
            jobs: Some(1),
        });
        assert!(!r_nocache.ok);
        assert!(
            r_nocache
                .diagnostics
                .diagnostics
                .iter()
                .all(|d| d.key == "unresolved_reference")
        );

        // 5. Deleting the equation entirely reports `unresolved_reference_removed`.
        write(
            &root,
            "books/analysis/ch1.md",
            "# 第一章\n\n## 恒等式\n\n已删除。\n",
        );
        let r_removed = run_engine(&EngineCompileRequest {
            project_root: root.clone(),
            out_ir: None,
            config: EngineConfig::default(),
            execute: false,
            no_cache: false,
            jobs: Some(1),
        });
        assert!(!r_removed.ok);
        let rem_diag = r_removed
            .diagnostics
            .diagnostics
            .iter()
            .find(|d| d.code == "E0201")
            .expect("removed ref diag");
        assert_eq!(rem_diag.key, "unresolved_reference_removed");
        assert_eq!(
            rem_diag.params.get("previous_source").map(String::as_str),
            Some("books/analysis/ch1.md")
        );

        // 6. IR byte-level determinism: with history vs `--no-cache` emit identical `site-ir.json`.
        write(
            &root,
            "books/analysis/ch1.md",
            "# 第一章\n\n## 恒等式\n\n$$\ne^{i\\pi} + 1 = 0\n$$ {#eq-fundamental-bridge-identity}\n",
        );
        write(
            &root,
            "books/analysis/ch2.md",
            "# 第二章\n\n见 @ref(eq-fundamental-bridge-identity)。\n",
        );
        write(
            &root,
            "blogs/note/index.md",
            "---\ntitle: '随笔'\ndate: 2026-06-01\n---\n\n# 随笔\n\n跨作品引用 @ref(analysis::eq-fundamental-bridge-identity)。\n",
        );
        let out_a = root.join(".texel/ir-a");
        let out_b = root.join(".texel/ir-b");
        let ok_a = run_engine(&EngineCompileRequest {
            project_root: root.clone(),
            out_ir: Some(out_a.clone()),
            config: EngineConfig::default(),
            execute: false,
            no_cache: false,
            jobs: Some(1),
        });
        let ok_b = run_engine(&EngineCompileRequest {
            project_root: root.clone(),
            out_ir: Some(out_b.clone()),
            config: EngineConfig::default(),
            execute: false,
            no_cache: true,
            jobs: Some(1),
        });
        assert!(ok_a.ok && ok_b.ok);
        assert_eq!(
            fs::read(out_a.join("site-ir.json")).unwrap(),
            fs::read(out_b.join("site-ir.json")).unwrap(),
            "site-ir.json must remain byte-for-byte deterministic regardless of history cache"
        );

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn compiler_modes_strict_vs_loose_and_hard_errors() {
        let root = make_temp_project("compiler-modes");
        write(
            &root,
            "refs.bib",
            "@book{knuth1984,\n  author = {Donald E. Knuth},\n  title = {The TeXbook},\n  year = {1984},\n}\n",
        );
        write(
            &root,
            "blogs/draft/index.md",
            "---\ntitle: '草稿标题'\ndate: 2026-06-02\nextra_legacy: true\n---\n\n# 另一个标题\n\n$$\na^2 + b^2 = c^2\n$$ {#eq-pythagoras}\n\n引用 @ref(eq-missing)、合法文献 [@knuth1984]、缺失文献 [@missing2026]、缺参宏 $\\ip{x}$。\n",
        );

        let mut strict_cfg = EngineConfig::default();
        strict_cfg.bibliography.sources = vec!["refs.bib".into()];
        strict_cfg.math.macros = BTreeMap::from([("ip".into(), r"\langle #1, #2 \rangle".into())]);
        strict_cfg.compiler.mode = CompilerMode::Strict;

        let strict_res = run_engine(&EngineCompileRequest {
            project_root: root.clone(),
            out_ir: None,
            config: strict_cfg.clone(),
            execute: false,
            no_cache: true,
            jobs: Some(1),
        });
        assert!(!strict_res.ok, "strict mode must fail on authoring errors");
        assert!(
            strict_res
                .diagnostics
                .diagnostics
                .iter()
                .any(|d| d.severity == Severity::Error && d.code == "E0105")
        );

        let mut loose_cfg = strict_cfg;
        loose_cfg.compiler.mode = CompilerMode::Loose;
        let loose_res = run_engine(&EngineCompileRequest {
            project_root: root.clone(),
            out_ir: None,
            config: loose_cfg.clone(),
            execute: false,
            no_cache: true,
            jobs: Some(1),
        });
        assert!(
            loose_res.ok,
            "loose mode should succeed with warnings: {:?}",
            loose_res.diagnostics
        );
        let diags = &loose_res.diagnostics.diagnostics;
        assert!(diags.iter().all(|d| d.severity == Severity::Warning));
        for expected_code in ["E0002", "E0105", "E0201", "E0401", "E0107"] {
            assert!(
                diags.iter().any(|d| d.code == expected_code),
                "expected downgraded warning {expected_code} in {diags:?}"
            );
        }

        // Verify fallback IR nodes in loose mode: unresolved ref & fallback citation + valid bibliography
        let ir = loose_res.site_ir.expect("site_ir in loose mode");
        let blog = ir
            .works
            .iter()
            .find_map(|w| match w {
                WorkIrV3::Blog(b) => Some(b),
                _ => None,
            })
            .expect("blog");
        assert!(
            !blog.bibliography.is_empty(),
            "valid citation @cite(knuth1984) should still produce bibliography in loose mode"
        );
        let para_inlines: Vec<&InlineIrV3> = blog
            .blocks
            .iter()
            .filter_map(|b| match b {
                BlockIrV3::Paragraph { inlines } => Some(inlines.iter()),
                _ => None,
            })
            .flatten()
            .collect();
        assert!(para_inlines.iter().any(|i| matches!(
            i,
            InlineIrV3::Ref { items, .. }
                if items.iter().any(|it| it.target_id == "eq-missing" && it.availability == "unresolved")
        )));
        assert!(para_inlines.iter().any(|i| matches!(
            i,
            InlineIrV3::Citation { keys, anchors, .. }
                if keys == &vec!["missing2026".to_string()] && anchors.is_empty()
        )));

        // Hard structural error (unclosed block E0101) must STILL fail in loose mode!
        write(
            &root,
            "blogs/broken/index.md",
            "---\ntitle: '坏块'\ndate: 2026-06-03\n---\n\n# 坏块\n\n::: theorem {#thm-unclosed}\n没有闭合\n",
        );
        let hard_res = run_engine(&EngineCompileRequest {
            project_root: root.clone(),
            out_ir: None,
            config: loose_cfg,
            execute: false,
            no_cache: true,
            jobs: Some(1),
        });
        assert!(
            !hard_res.ok,
            "hard syntax/structural error E0101 must never be downgraded in loose mode"
        );
        assert!(
            hard_res
                .diagnostics
                .diagnostics
                .iter()
                .any(|d| d.severity == Severity::Error && d.code == "E0101")
        );

        let _ = fs::remove_dir_all(&root);
    }
}
