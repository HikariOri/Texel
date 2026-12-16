//! Check, publish and preview Texel projects.
//!
//! Start with [`BuildRequest::simple`] and [`Compiler::run`]. Inspect the returned
//! [`BuildReport`] for diagnostics and a single work's resolved data or a collection
//! index. Both models expose a graph for [`query_local_graph`] and [`query_backlinks`].
//!
//! For local preview, [`run_watch`] rebuilds changed sources and [`PreviewServer`]
//! serves an output directory. These are separate operations.

mod assets;
mod bib;
mod chapters;
mod diagnostics;
/// Pure-data Texel v2 compilation engine (`ADR 0050`).
pub mod engine_v2;
pub mod fs_safe;
mod graph;
mod incremental;
mod lower;
mod math_static;
mod notebook;
mod notebook_proc;
mod notebook_trust;
mod number;
mod publication;
mod publish;
pub use publication::{BuildSelection, output_path};
mod resolve;
pub mod serve;
pub mod watch;

pub use graph::{all_backlinks_by_target, query_backlinks, query_local_graph};
pub use notebook::trust_notebook;
pub use serve::PreviewServer;
pub use watch::{WatchOptions, run_watch};
mod format;
pub use format::format_markdown;

use crate::assets::AssetStore;
use crate::diagnostics::ManifestKind;
use crate::fs_safe::{
    check_root_dir, is_symlink_or_reparse, paths_overlap, read_safe_utf8, sha256_hex,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use texel_core::tr;
use texel_core::*;

/// Requested endpoint of the compilation pipeline.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuildMode {
    /// Validate and resolve without publishing. Caches may still be written.
    Check,
    /// Validate, render and publish the selected output.
    Build,
}

/// Snapshot sent to the progress callback during a build.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BuildProgress {
    /// Caller-supplied job identifier.
    pub job_id: u64,
    /// Caller-supplied revision for distinguishing successive builds.
    pub generation: u64,
    /// Name of the active compiler phase.
    pub phase: String,
    /// Progress within this phase.
    pub current: usize,
    /// Total units reported for this phase.
    pub total: usize,
}

/// Options for a single compiler invocation. Start with [`Self::simple`].
#[derive(Clone)]
pub struct BuildRequest {
    /// Directory containing `texel.toml`.
    pub project_root: PathBuf,
    /// Whether to stop before publishing.
    pub mode: BuildMode,
    /// Request execution of trusted notebooks. Defaults to false.
    pub execute: bool,
    /// Bypass compiler cache reuse.
    pub no_cache: bool,
    /// Override the math renderer with `katex` or `mathjax`.
    pub renderer_override: Option<String>,
    /// Override browser or build-time typesetting.
    pub math_mode_override: Option<MathMode>,
    /// Work selection and optional output override for a v2 project.
    pub selection: BuildSelection,
    /// Override the built-in reader theme.
    pub theme_override: Option<String>,
    /// Caller identifier copied to progress events.
    pub job_id: u64,
    /// Revision supplied with progress events.
    pub generation: u64,
    /// Set the shared flag to request cooperative cancellation.
    pub cancel: Option<Arc<AtomicBool>>,
    /// Synchronous callback for phase progress.
    pub progress: Option<Arc<dyn Fn(BuildProgress) + Send + Sync>>,
}

impl BuildRequest {
    /// Create a request for `project_root` in `mode` with caches enabled, execution
    /// disabled, no overrides and no progress or cancellation hooks.
    ///
    /// A request cancelled before the call returns without reading the project.
    ///
    /// ```
    /// use std::sync::{Arc, atomic::AtomicBool};
    /// use texel_compiler::{BuildMode, BuildRequest, BuildStatus, Compiler};
    /// use texel_render_html::HtmlBackend;
    ///
    /// let mut request = BuildRequest::simple("notes".into(), BuildMode::Check);
    /// request.cancel = Some(Arc::new(AtomicBool::new(true)));
    /// let report = Compiler::run(&request, &HtmlBackend);
    /// assert_eq!(report.status, BuildStatus::Cancelled);
    /// assert!(report.manifest.is_none());
    /// ```
    pub fn simple(project_root: PathBuf, mode: BuildMode) -> Self {
        Self {
            project_root,
            mode,
            execute: false,
            no_cache: false,
            renderer_override: None,
            math_mode_override: None,
            theme_override: None,
            selection: BuildSelection::default(),
            job_id: 0,
            generation: 0,
            cancel: None,
            progress: None,
        }
    }

    fn is_cancelled(&self) -> bool {
        self.cancel
            .as_ref()
            .is_some_and(|flag| flag.load(Ordering::Relaxed))
    }

    fn emit_progress(&self, phase: &str, current: usize, total: usize) {
        if let Some(cb) = &self.progress {
            cb(BuildProgress {
                job_id: self.job_id,
                generation: self.generation,
                phase: phase.to_owned(),
                current,
                total,
            });
        }
    }
}

/// Terminal state of a compiler invocation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BuildStatus {
    /// The requested check or publication completed.
    Ok,
    /// A blocking diagnostic prevented completion.
    Failed,
    /// The compiler observed a cancellation request.
    Cancelled,
}

/// Counts accumulated while processing a build request.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BuildStats {
    /// Sections processed, excluding synthetic chapter introductions.
    pub sections: usize,
    /// Blocks counted while compiling the input.
    pub blocks: usize,
    /// Blocking findings reported.
    pub errors: usize,
    /// Non-blocking findings reported.
    pub warnings: usize,
    /// Sources recovered from the parse cache.
    #[serde(default)]
    pub parse_cache_hits: usize,
    /// Output pages reused from a previous render.
    #[serde(default)]
    pub reused_pages: usize,
    /// Output pages freshly rendered.
    #[serde(default)]
    pub rendered_pages: usize,
}

/// Outcome of [`Compiler::run`]. Inspect `status` before consuming optional results.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BuildReport {
    /// How the invocation finished.
    pub status: BuildStatus,
    /// Errors and warnings for this invocation.
    pub diagnostics: Vec<Diagnostic>,
    /// Collection index when building a project with a landing page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project: Option<Box<ProjectIr>>,
    /// Single-work semantic tree when available.
    pub ir: Option<BookIr>,
    /// Resolved single-work data, including the graph and search index.
    pub resolved: Option<ResolvedBook>,
    /// Files and hashes from a successful publication. Absent in check mode.
    pub manifest: Option<Manifest>,
    /// Compilation and cache counters.
    pub stats: BuildStats,
    /// True when failure is a CLI/configuration error (exit code 2).
    #[serde(skip)]
    pub is_config_error: bool,
}

fn project_publish_lock(canon_root: &Path) -> Arc<Mutex<()>> {
    static LOCKS: OnceLock<Mutex<BTreeMap<PathBuf, Arc<Mutex<()>>>>> = OnceLock::new();
    let table = LOCKS.get_or_init(|| Mutex::new(BTreeMap::new()));
    let mut guard = table
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    Arc::clone(
        guard
            .entry(canon_root.to_path_buf())
            .or_insert_with(|| Arc::new(Mutex::new(()))),
    )
}

/// Stateless entry point for checking and publishing Texel projects.
pub struct Compiler;

impl Compiler {
    /// Compile the project described by `request` using `backend` for output.
    /// The call blocks until completion. Errors and cancellation are reported in
    /// [`BuildReport::status`] together with any diagnostics. A successful check
    /// returns semantic data without publishing the output directory.
    ///
    /// # Example
    ///
    /// Check a fresh project, query a symbol, then publish the same input.
    ///
    /// ```
    /// use texel_compiler::{BuildMode, BuildRequest, BuildStatus, Compiler, init_project};
    /// use texel_render_html::HtmlBackend;
    ///
    /// let root = std::env::temp_dir().join(format!("texel-doc-{}", std::process::id()));
    /// std::fs::create_dir(&root).unwrap();
    /// init_project(&root).unwrap();
    /// let mut request = BuildRequest::simple(root.clone(), BuildMode::Check);
    /// let check = Compiler::run(&request, &HtmlBackend);
    /// assert_eq!(check.status, BuildStatus::Ok);
    /// assert!(check.manifest.is_none());
    /// assert!(check.resolved.unwrap().symbols.contains_key("thm-sample"));
    /// # assert!(!root.join("dist").exists());
    ///
    /// request.mode = BuildMode::Build;
    /// let build = Compiler::run(&request, &HtmlBackend);
    /// assert_eq!(build.status, BuildStatus::Ok);
    /// assert!(build.manifest.is_some());
    /// # assert!(root.join("dist/html/index.html").is_file());
    /// std::fs::remove_dir_all(root).unwrap();
    /// ```
    pub fn run(request: &BuildRequest, backend: &dyn OutputBackend) -> BuildReport {
        if request.is_cancelled() {
            return cancelled_report();
        }
        request.emit_progress("load", 0, 1);

        if let Some(renderer) = &request.renderer_override
            && renderer != "katex"
            && renderer != "mathjax"
        {
            return config_failure(Diagnostic::error(
                "E0002",
                tr!(
                    format,
                    "未知 renderer 参数：{renderer}（仅支持 katex 或 mathjax）",
                    "Unknown renderer {renderer}. Use katex or mathjax.",
                    "未知の renderer 値 {renderer} です。katex または mathjax を指定してください"
                ),
                None,
            ));
        }
        if let Some(theme) = &request.theme_override
            && !is_supported_theme(theme)
        {
            return config_failure(Diagnostic::error(
                "E0002",
                tr!(
                    format,
                    "未知 theme 参数：{theme}（内置主题：{}）",
                    "Unknown theme {theme} (built-in themes include {})",
                    "未知のテーマ {theme} です（組み込みテーマは {}）",
                    BUILTIN_THEMES.join(" / ")
                ),
                None,
            ));
        }

        let canon_root = match check_root_dir(&request.project_root) {
            Ok(p) => p,
            Err(d) => return runtime_failure(vec![*d]),
        };

        let config_raw = match read_safe_utf8(&request.project_root, &canon_root, "texel.toml") {
            Ok(s) => s,
            Err(d) => return config_failure(*d),
        };
        if publication::is_v2(&config_raw) {
            return publication::run(request, backend, &canon_root, &config_raw).unwrap_or_else(
                |d| {
                    if d.code == "E0002" {
                        config_failure(*d)
                    } else {
                        runtime_failure(vec![*d])
                    }
                },
            );
        }
        if request.selection != BuildSelection::default() {
            return config_failure(Diagnostic::error(
                "E0002",
                tr!(
                    "作品选择需要 v2 项目",
                    "Work selection requires a v2 project",
                    "作品の選択には v2 プロジェクトが必要です"
                ),
                None,
            ));
        }
        let mut config = match parse_config(&config_raw) {
            Ok(c) => c,
            Err(d) => {
                return config_failure(*ManifestKind::ProjectV1.explain(
                    "texel.toml",
                    &config_raw,
                    d,
                ));
            }
        };
        if let Some(renderer) = &request.renderer_override {
            config.math.renderer = renderer.clone();
        }
        if let Some(math_mode) = request.math_mode_override {
            config.math.mode = math_mode;
        }
        if let Some(theme) = &request.theme_override {
            config.theme.name = theme.clone();
        }
        let manifest_source = match read_safe_utf8(&request.project_root, &canon_root, "book.toml")
        {
            Ok(s) => SourceFile::new("book.toml", s),
            Err(d) => return config_failure(*d),
        };
        let book_raw = &manifest_source.text;
        let book_cfg = match parse_book(book_raw) {
            Ok(b) => b,
            Err(d) => {
                return config_failure(*ManifestKind::BookV1.explain("book.toml", book_raw, d));
            }
        };

        let Prepared {
            book_ir,
            mut diagnostics,
            source_files,
            asset_store,
            section_count,
            block_count,
            page_ids,
            parse_cache_hits,
        } = match prepare(
            request,
            &canon_root,
            &config,
            &book_cfg,
            &manifest_source,
            chapters::Outlines::default(),
        ) {
            Ok(p) => p,
            Err(e) => return e,
        };
        let (mut resolved, resolve_diags) =
            resolve::resolve_book(book_ir.clone(), &config, &request.project_root, &canon_root);
        diagnostics.extend(resolve_diags);

        for d in &mut diagnostics {
            if d.position.is_none()
                && let Some(span) = &d.primary
                && let Some(sf) = source_files.get(&span.source)
            {
                d.position = sf.position(span.start);
            }
        }
        sort_diagnostics(&mut diagnostics);
        request.emit_progress("resolve_graph", 1, 1);

        let errors = diagnostics
            .iter()
            .filter(|d| d.severity == Severity::Error)
            .count();
        let warnings = diagnostics
            .iter()
            .filter(|d| d.severity == Severity::Warning)
            .count();

        let stats = BuildStats {
            sections: section_count,
            blocks: block_count,
            errors,
            warnings,
            parse_cache_hits,
            reused_pages: 0,
            rendered_pages: 0,
        };

        if errors > 0 {
            return BuildReport {
                status: BuildStatus::Failed,
                diagnostics,
                project: None,
                ir: Some(book_ir),
                resolved: Some(resolved),
                manifest: None,
                stats,
                is_config_error: false,
            };
        }

        if request.mode == BuildMode::Check {
            return BuildReport {
                status: BuildStatus::Ok,
                diagnostics,
                project: None,
                ir: Some(book_ir),
                resolved: Some(resolved),
                manifest: None,
                stats,
                is_config_error: false,
            };
        }

        if request.is_cancelled() {
            return cancelled_report();
        }
        if config.math.mode == MathMode::Static {
            request.emit_progress("precompile_math", 0, 1);
            match math_static::precompile_book_math(
                &request.project_root,
                &resolved.book,
                &config,
                request.no_cache,
                request.cancel.as_deref(),
            ) {
                Ok(precompiled) => {
                    resolved.precompiled_math = precompiled;
                }
                Err(mut math_diags) => {
                    let is_config_error = math_diags.iter().any(|d| d.code == "E0002");
                    for d in &mut math_diags {
                        if d.position.is_none()
                            && let Some(span) = &d.primary
                            && let Some(sf) = source_files.get(&span.source)
                        {
                            d.position = sf.position(span.start);
                        }
                    }
                    let added_errors = math_diags
                        .iter()
                        .filter(|d| d.severity == Severity::Error)
                        .count();
                    diagnostics.extend(math_diags);
                    sort_diagnostics(&mut diagnostics);
                    return BuildReport {
                        status: BuildStatus::Failed,
                        diagnostics,
                        project: None,
                        ir: Some(book_ir),
                        resolved: Some(resolved),
                        manifest: None,
                        stats: BuildStats {
                            errors: errors + added_errors,
                            ..stats
                        },
                        is_config_error,
                    };
                }
            }
            request.emit_progress("precompile_math", 1, 1);
        }

        if request.is_cancelled() {
            return cancelled_report();
        }
        request.emit_progress("render", 0, 1);

        let (prev_hashes, cached_bytes) = if request.no_cache {
            (BTreeMap::new(), BTreeMap::new())
        } else {
            incremental::load_render_cache(&request.project_root)
        };

        let render_out =
            match backend.render_incremental(&resolved, &config, &prev_hashes, &cached_bytes) {
                Ok(out) => out,
                Err(d) => {
                    diagnostics.push(*d);
                    sort_diagnostics(&mut diagnostics);
                    return BuildReport {
                        status: BuildStatus::Failed,
                        diagnostics,
                        project: None,
                        ir: Some(book_ir),
                        resolved: Some(resolved),
                        manifest: None,
                        stats: BuildStats {
                            errors: errors + 1,
                            ..stats
                        },
                        is_config_error: false,
                    };
                }
            };
        request.emit_progress("render", 1, 1);

        let mut artifacts = render_out.artifacts;
        let final_stats = BuildStats {
            reused_pages: render_out.reused_pages,
            rendered_pages: render_out.rendered_pages,
            ..stats
        };

        artifacts.extend(asset_store.into_artifacts());
        for (name, bytes_res) in [
            ("ir.json", to_pretty_json_bytes(&resolved.book)),
            ("resolved.json", to_pretty_json_bytes(&resolved)),
            ("symbols.json", to_pretty_json_bytes(&resolved.symbols)),
            ("graph.json", to_pretty_json_bytes(&resolved.graph)),
            ("search.json", to_pretty_json_bytes(&resolved.search)),
        ] {
            let Ok(bytes) = bytes_res else {
                return runtime_failure(vec![Diagnostic::error(
                    "E0003",
                    tr!(
                        format,
                        "序列化 {name} 失败",
                        "Cannot serialize {name}",
                        "{name} をシリアライズできません"
                    ),
                    None,
                )]);
            };
            artifacts.push(Artifact {
                path: name.into(),
                bytes,
            });
        }
        artifacts.sort_by(|a, b| a.path.cmp(&b.path));

        if let Err(d) = publish::verify_artifacts(&artifacts) {
            diagnostics.push(*d);
            sort_diagnostics(&mut diagnostics);
            return BuildReport {
                status: BuildStatus::Failed,
                diagnostics,
                project: None,
                ir: Some(book_ir),
                resolved: Some(resolved),
                manifest: None,
                stats: BuildStats {
                    errors: errors + 1,
                    ..final_stats
                },
                is_config_error: false,
            };
        }

        if request.is_cancelled() {
            return cancelled_report();
        }
        request.emit_progress("emit", 0, 1);

        let config_hash = sha256_hex(
            format!(
                "renderer={}\ntexel.toml\n{config_raw}\n---\nbook.toml\n{book_raw}\n",
                config.math.renderer
            )
            .as_bytes(),
        );
        let manifest = publish::build_manifest(config_hash, &artifacts, page_ids);

        // Enforce single-publisher per project root.
        let lock = project_publish_lock(&canon_root);
        let _publish_guard = lock.lock().unwrap_or_else(|p| p.into_inner());
        if request.is_cancelled() {
            return cancelled_report();
        }

        if let Err(d) = publish::publish(
            &request.project_root,
            &config.project.output,
            &artifacts,
            &manifest,
        ) {
            diagnostics.push(*d);
            sort_diagnostics(&mut diagnostics);
            return BuildReport {
                status: BuildStatus::Failed,
                diagnostics,
                project: None,
                ir: Some(book_ir),
                resolved: Some(resolved),
                manifest: None,
                stats: BuildStats {
                    errors: errors + 1,
                    ..final_stats
                },
                is_config_error: false,
            };
        }

        if !request.no_cache {
            incremental::save_render_cache(
                &request.project_root,
                &render_out.page_hashes,
                &artifacts,
            );
        }
        request.emit_progress("emit", 1, 1);

        BuildReport {
            status: BuildStatus::Ok,
            diagnostics,
            project: None,
            ir: Some(book_ir),
            resolved: Some(resolved),
            manifest: Some(manifest),
            stats: final_stats,
            is_config_error: false,
        }
    }
}

fn cancelled_report() -> BuildReport {
    BuildReport {
        status: BuildStatus::Cancelled,
        diagnostics: Vec::new(),
        project: None,
        ir: None,
        resolved: None,
        manifest: None,
        stats: BuildStats::default(),
        is_config_error: false,
    }
}

fn to_pretty_json_bytes<T: Serialize>(value: &T) -> Result<Vec<u8>, serde_json::Error> {
    let mut s = serde_json::to_string_pretty(value)?;
    s.push('\n');
    Ok(s.into_bytes())
}

/// Create a v1 starter project in a new or empty `target_dir`, writing
/// `texel.toml`, `book.toml` and `notes/intro.md`.
///
/// # Errors
/// Returns `E0002` for a nonempty directory or `E0003` for an unsafe target or
/// filesystem failure. An interrupted write can leave a partial project.
pub fn init_project(target_dir: &Path) -> DiagResult<()> {
    let err = |code, msg| Box::new(Diagnostic::error(code, msg, None));
    match fs::symlink_metadata(target_dir) {
        Ok(meta) => {
            if is_symlink_or_reparse(&meta) || !meta.is_dir() {
                return Err(err(
                    "E0003",
                    tr!(
                        "init 目标不是普通目录（或为符号链接/重解析点）",
                        "The init target must be a regular directory without symbolic links or reparse points",
                        "init の対象にはシンボリックリンクや再解析ポイントを含まない通常のディレクトリを指定してください"
                    ),
                ));
            }
            let mut entries = fs::read_dir(target_dir).map_err(|_| {
                err(
                    "E0003",
                    tr!(
                        "无法读取 init 目标目录",
                        "Cannot read the init target directory",
                        "init の対象ディレクトリを読み込めません"
                    ),
                )
            })?;
            if entries.next().is_some() {
                return Err(err(
                    "E0002",
                    tr!(
                        "init 只允许新建目录或空目录，拒绝覆盖已有内容",
                        "init only accepts a new or empty directory. Existing files will not be overwritten.",
                        "init には新規または空のディレクトリを指定してください。既存の内容は上書きしません"
                    ),
                ));
            }
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            fs::create_dir_all(target_dir).map_err(|_| {
                err(
                    "E0003",
                    tr!(
                        "无法创建 init 目标目录",
                        "Cannot create the init target directory",
                        "init の対象ディレクトリを作成できません"
                    ),
                )
            })?;
        }
        Err(_) => {
            return Err(err(
                "E0003",
                tr!(
                    "无法检查 init 目标目录",
                    "Cannot inspect the init target directory",
                    "init の対象ディレクトリを確認できません"
                ),
            ));
        }
    }

    let notes_dir = target_dir.join("notes");
    fs::create_dir_all(&notes_dir).map_err(|_| {
        err(
            "E0003",
            tr!(
                "无法创建 notes 目录",
                "Cannot create the notes directory",
                "notes ディレクトリを作成できません"
            ),
        )
    })?;

    let texel_toml = concat!(
        "schema_version = 1\n",
        "\n",
        "[project]\n",
        "title = \"Texel 示例\"\n",
        "language = \"zh-CN\"\n",
        "output = \"dist/html\"\n",
        "\n",
        "[math]\n",
        "renderer = \"mathjax\"\n",
        "strict = true\n",
        "\n",
        "[math.macros]\n",
        "RR = \"\\\\mathbb{R}\"\n",
        "\n",
        "[theme]\n",
        "name = \"default\"\n",
    );

    let book_toml = concat!(
        "schema_version = 1\n",
        "\n",
        "[[parts]]\n",
        "id = \"part-main\"\n",
        "title = \"正文\"\n",
        "\n",
        "[[parts.chapters]]\n",
        "id = \"ch-intro\"\n",
        "title = \"导论\"\n",
        "\n",
        "[[parts.chapters.sections]]\n",
        "id = \"sec-intro\"\n",
        "title = \"入门\"\n",
        "source = \"notes/intro.md\"\n",
    );

    let intro_md = concat!(
        "# 入门\n",
        "\n",
        "欢迎使用 Texel。行内公式示例：$x \\in \\RR$ 与 $\\|x\\|$。\n",
        "\n",
        ":::: theorem {#thm-sample title=\"示例定理\"}\n",
        "若 $f$ 在 $[a,b]$ 上连续且 $F'=f$，则\n",
        "\n",
        "$$\n",
        "\\int_a^b f(x)\\,dx = F(b) - F(a)\n",
        "$$ {#eq-sample}\n",
        "\n",
        "::: proof {of=\"thm-sample\"}\n",
        "证明正文。\n",
        ":::\n",
        "::::\n",
    );

    fs::write(target_dir.join("texel.toml"), texel_toml).map_err(|_| {
        err(
            "E0003",
            tr!(
                "写入 texel.toml 失败",
                "Cannot write texel.toml",
                "texel.toml に書き込めません"
            ),
        )
    })?;
    fs::write(target_dir.join("book.toml"), book_toml).map_err(|_| {
        err(
            "E0003",
            tr!(
                "写入 book.toml 失败",
                "Cannot write book.toml",
                "book.toml に書き込めません"
            ),
        )
    })?;
    fs::write(notes_dir.join("intro.md"), intro_md).map_err(|_| {
        err(
            "E0003",
            tr!(
                "写入 notes/intro.md 失败",
                "Cannot write notes/intro.md",
                "notes/intro.md に書き込めません"
            ),
        )
    })?;

    Ok(())
}

fn config_failure(diag: Diagnostic) -> BuildReport {
    BuildReport {
        status: BuildStatus::Failed,
        diagnostics: vec![diag],
        project: None,
        ir: None,
        resolved: None,
        manifest: None,
        stats: BuildStats {
            errors: 1,
            ..BuildStats::default()
        },
        is_config_error: true,
    }
}

fn runtime_failure(mut diagnostics: Vec<Diagnostic>) -> BuildReport {
    sort_diagnostics(&mut diagnostics);
    let errors = diagnostics
        .iter()
        .filter(|d| d.severity == Severity::Error)
        .count();
    BuildReport {
        status: BuildStatus::Failed,
        diagnostics,
        project: None,
        ir: None,
        resolved: None,
        manifest: None,
        stats: BuildStats {
            errors,
            ..BuildStats::default()
        },
        is_config_error: false,
    }
}

fn sort_diagnostics(diags: &mut [Diagnostic]) {
    diags.sort_by(|a, b| {
        let a_src = a.primary.as_ref().map_or("", |s| s.source.as_str());
        let b_src = b.primary.as_ref().map_or("", |s| s.source.as_str());
        let a_start = a.primary.as_ref().map_or(usize::MAX, |s| s.start);
        let b_start = b.primary.as_ref().map_or(usize::MAX, |s| s.start);
        // Stable sort keeps emission order for ties in every language.
        (a_src, a_start, &a.code).cmp(&(b_src, b_start, &b.code))
    });
}

fn read_markdown(
    request: &BuildRequest,
    canon: &Path,
    config: &Config,
    path: &str,
    hits: &mut usize,
) -> DiagResult<(SourceFile, ParseResult)> {
    let sf = SourceFile::new(path, read_safe_utf8(&request.project_root, canon, path)?);
    let key = incremental::compute_parse_cache_key(path, &sf.text, config);
    let parsed = if !request.no_cache
        && let Some(cached) = incremental::load_parse_cache(&request.project_root, &key)
    {
        *hits += 1;
        cached
    } else {
        let fresh = texel_parser::parse_with_envs(&sf, &config.environments);
        if !request.no_cache {
            incremental::save_parse_cache(&request.project_root, &key, &fresh);
        }
        fresh
    };
    Ok((sf, parsed))
}

struct Prepared {
    book_ir: BookIr,
    diagnostics: Vec<Diagnostic>,
    source_files: BTreeMap<String, SourceFile>,
    asset_store: AssetStore,
    section_count: usize,
    block_count: usize,
    page_ids: Vec<String>,
    parse_cache_hits: usize,
}
#[allow(clippy::result_large_err)]
fn prepare(
    request: &BuildRequest,
    canon_root: &Path,
    config: &Config,
    book_cfg: &BookConfig,
    manifest_source: &SourceFile,
    mut outlines: chapters::Outlines,
) -> Result<Prepared, BuildReport> {
    let style_overlaps = config
        .bibliography
        .style
        .as_deref()
        .filter(|s| s.ends_with(".csl"))
        .is_some_and(|s| paths_overlap(&config.project.output, s));
    if paths_overlap(&config.project.output, "texel.toml")
        || paths_overlap(&config.project.output, "book.toml")
        || paths_overlap(&config.project.output, ".texel")
        || style_overlaps
        || config
            .bibliography
            .sources
            .iter()
            .any(|b| paths_overlap(&config.project.output, b))
        || config
            .notebook
            .inputs
            .iter()
            .any(|i| paths_overlap(&config.project.output, i))
    {
        return Err(config_failure(Diagnostic::error(
            "E0002",
            tr!(
                "project.output 不得与配置、.texel、文献源、样式或 notebook.inputs 路径重叠",
                "project.output overlaps configuration, .texel, bibliography, style or notebook.inputs paths",
                "project.output が設定、.texel、参考文献、スタイル、または notebook.inputs のパスと重複しています"
            ),
            Some(SourceSpan::new("texel.toml", 0, 0)),
        )));
    }
    let mut total_sections = 0usize;
    for part in &book_cfg.parts {
        for chapter in &part.chapters {
            for section in &chapter.sections {
                total_sections += 1;
                if paths_overlap(&config.project.output, &section.source) {
                    return Err(config_failure(Diagnostic::error(
                        "E0002",
                        tr!(
                            format,
                            "project.output 不得与源文件路径重叠：{}",
                            "project.output overlaps a source path ({})",
                            "project.output がソースパスと重複しています（{}）",
                            section.source
                        ),
                        Some(SourceSpan::new("texel.toml", 0, 0)),
                    )));
                }
            }
        }
    }
    request.emit_progress("load", 1, 1);

    let mut source_files: BTreeMap<String, SourceFile> = BTreeMap::new();
    let mut diagnostics: Vec<Diagnostic> = Vec::new();
    let mut ir_parts: Vec<PartIr> = Vec::with_capacity(book_cfg.parts.len());
    let mut page_ids: Vec<String> = Vec::new();
    let mut asset_store = AssetStore::default();
    let mut source_count = 0usize;
    let mut block_count = 0usize;
    let mut parse_cache_hits = outlines.hits;

    for part in &book_cfg.parts {
        let mut ir_chapters = Vec::with_capacity(part.chapters.len());
        for chapter in &part.chapters {
            let mut ir_sections = Vec::with_capacity(chapter.sections.len());
            for section in &chapter.sections {
                if request.is_cancelled() {
                    return Err(cancelled_report());
                }
                request.emit_progress("prepare_parse", source_count, total_sections);
                source_count += 1;
                let fail = |d: Box<Diagnostic>| {
                    if d.code == "E0002" {
                        config_failure(*d)
                    } else {
                        runtime_failure(vec![*d])
                    }
                };
                let source_file = if section.source.ends_with(".ipynb") {
                    let source_text =
                        read_safe_utf8(&request.project_root, canon_root, &section.source)
                            .map_err(fail)?;
                    let (sec_ir, nb_diags) = notebook::compile_notebook_section(
                        section,
                        &source_text,
                        config,
                        &request.project_root,
                        canon_root,
                        request.execute,
                        request.no_cache,
                        &mut asset_store,
                        config.chapter_page(&part.id),
                    );
                    diagnostics.extend(nb_diags);
                    ir_sections.push(sec_ir);
                    SourceFile::new(section.source.clone(), source_text)
                } else {
                    let (source_file, parsed) = match outlines.loaded.remove(&section.source) {
                        Some(file) => file,
                        None => read_markdown(
                            request,
                            canon_root,
                            config,
                            &section.source,
                            &mut parse_cache_hits,
                        )
                        .map_err(fail)?,
                    };
                    diagnostics.extend(parsed.diagnostics);
                    let outline = outlines.by_source.get(&section.source);
                    let slices =
                        match chapters::split(outline, chapter, section, &parsed.ast.blocks) {
                            Ok(slices) => slices,
                            Err(err) => {
                                diagnostics.push(*err);
                                Vec::new()
                            }
                        };
                    for slice in slices {
                        let (sec_ir, lower_diags) = lower::lower_section(
                            slice,
                            config,
                            &request.project_root,
                            canon_root,
                            &mut asset_store,
                        );
                        diagnostics.extend(lower_diags);
                        ir_sections.push(sec_ir);
                    }
                    source_file
                };
                source_files.insert(section.source.clone(), source_file);
            }
            for s in &ir_sections {
                block_count += s.blocks.len();
                if !s.is_intro() {
                    page_ids.push(s.id.clone());
                }
            }
            ir_chapters.push(ChapterIr {
                id: chapter.id.clone(),
                title: chapter.title.clone(),
                tags: chapter.tags.clone(),
                sections: ir_sections,
            });
        }
        ir_parts.push(PartIr {
            id: part.id.clone(),
            title: part.title.clone(),
            chapters: ir_chapters,
        });
    }
    request.emit_progress("prepare_parse", total_sections, total_sections);

    if request.is_cancelled() {
        return Err(cancelled_report());
    }
    diagnostics::locate_titles(manifest_source, &mut diagnostics);
    // An invalid outline omits sections. Resolving that partial tree would
    // misreport references to them as missing and obscure the heading error.
    if !outlines.by_source.is_empty()
        && diagnostics
            .iter()
            .any(|d| matches!(d.code.as_str(), "E0105" | "E0106"))
    {
        for d in &mut diagnostics {
            if d.position.is_none()
                && let Some(span) = &d.primary
                && span.cell.is_none()
                && let Some(sf) = source_files.get(&span.source)
            {
                d.position = sf.position(span.start);
            }
        }
        return Err(runtime_failure(diagnostics));
    }
    request.emit_progress("resolve_graph", 0, 1);

    let book_ir = BookIr {
        schema_version: 1,
        parts: ir_parts,
    };
    Ok(Prepared {
        book_ir,
        diagnostics,
        source_files,
        asset_store,
        section_count: page_ids.len(),
        block_count,
        page_ids,
        parse_cache_hits,
    })
}
