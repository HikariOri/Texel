//! Texel CLI for authoring, checking, publishing and previewing projects.

mod author;
mod format;
use clap::error::ErrorKind;
use clap::{Args, Parser, Subcommand, ValueEnum};
use serde_json::json;
use std::collections::BTreeSet;
use std::io::Write as _;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use texel_compiler::fs_safe::{check_root_dir, read_safe_utf8};
use texel_compiler::{
    BuildMode, BuildReport, BuildRequest, BuildStatus, Compiler, PreviewServer, WatchOptions,
    init_project, query_backlinks, query_local_graph, run_watch, trust_notebook,
};
use texel_core::tr;
use texel_core::{Diagnostic, MathMode, Severity};
use texel_render_html::HtmlBackend;

#[derive(Debug, Args, Clone)]
struct Selection {
    /// Select one book by ID (v2)
    #[arg(long, conflicts_with_all = ["blog", "all_blogs"])]
    book: Option<String>,
    /// Select an article by ID, repeat for more articles (v2)
    #[arg(long, conflicts_with = "all_blogs")]
    blog: Vec<String>,
    /// Select the entire article collection (v2)
    #[arg(long)]
    all_blogs: bool,
    /// Override the output directory relative to the project root (v2)
    #[arg(long)]
    output: Option<String>,
}
impl From<Selection> for texel_compiler::BuildSelection {
    fn from(s: Selection) -> Self {
        Self {
            book: s.book,
            articles: s.blog,
            all_blogs: s.all_blogs,
            output: s.output,
        }
    }
}
#[derive(Debug, Parser)]
#[command(
    name = "texel",
    version,
    about = "Compile structured math notes (Markdown + Jupyter) into a static HTML site"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// Preview Chinese prose spacing in a Markdown file, or check or write it
    Format(format::FormatArgs),
    /// Create a project, book or blog
    Create(author::Create),
    /// Register a work or add book content
    Add(author::Add),
    /// Create a new Texel project in an empty or non-existent directory
    Init(InitArgs),
    /// Explicitly trust a notebook path for `--execute`
    Trust(TrustArgs),
    /// Parse, number, resolve references, and validate without writing output
    Check(CompileArgs),
    /// Build static HTML site into `project.output`
    Build(CompileArgs),
    /// Query the compiled knowledge graph and backlinks
    Graph(GraphArgs),
    /// Watch source files and incrementally rebuild on changes
    Watch(WatchArgs),
    /// Start a local loopback preview server
    Serve(ServeArgs),
}

#[derive(Debug, Args)]
struct InitArgs {
    /// Target directory (defaults to current directory)
    #[arg(value_name = "PATH")]
    path: Option<PathBuf>,

    /// Emit machine-readable JSON output
    #[arg(long)]
    json: bool,
}

#[derive(Debug, Args)]
struct TrustArgs {
    /// Notebook path relative to the project root
    #[arg(value_name = "NOTEBOOK_REL_PATH")]
    notebook: String,

    /// Project root directory
    #[arg(long, value_name = "PATH", default_value = ".")]
    project: PathBuf,

    /// Emit machine-readable JSON output
    #[arg(long)]
    json: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
enum CliMathMode {
    Dynamic,
    Static,
}

impl From<CliMathMode> for MathMode {
    fn from(m: CliMathMode) -> Self {
        match m {
            CliMathMode::Dynamic => MathMode::Dynamic,
            CliMathMode::Static => MathMode::Static,
        }
    }
}

#[derive(Debug, Args)]
struct CompileArgs {
    #[command(flatten)]
    selection: Selection,
    /// Project root directory
    #[arg(long, value_name = "PATH", default_value = ".")]
    project: PathBuf,

    /// Execute trusted Jupyter notebooks before rendering
    #[arg(long)]
    execute: bool,

    /// Bypass incremental and notebook execution caches
    #[arg(long)]
    no_cache: bool,

    /// Override `math.renderer` (e.g. `katex` or `mathjax`)
    #[arg(long, value_name = "RENDERER")]
    renderer: Option<String>,

    /// Override `math.mode` (`dynamic` client rendering or `static` build-time precompilation)
    #[arg(long, value_enum)]
    math_mode: Option<CliMathMode>,

    /// Override `theme.name` (`academic`, `default`, `github`, `newsprint`, `night`, `pixyll`, `whitey`)
    #[arg(long, value_name = "THEME")]
    theme: Option<String>,

    /// Emit machine-readable JSON output
    #[arg(long)]
    json: bool,
}

#[derive(Debug, Args)]
struct GraphArgs {
    /// Project root directory
    #[arg(long, value_name = "PATH", default_value = ".")]
    project: PathBuf,

    /// Center local subgraph on node ID
    #[arg(long, value_name = "ID")]
    focus: Option<String>,

    /// Local subgraph traversal depth (1, 2, or 3)
    #[arg(long, default_value_t = 2, value_parser = parse_depth)]
    depth: usize,

    /// Maximum number of nodes in local subgraph (>= 1)
    #[arg(long, value_name = "N", value_parser = parse_positive_usize)]
    max_nodes: Option<usize>,

    /// Filter visible node kinds (comma-separated or repeatable)
    #[arg(long = "kind", value_name = "KIND", value_delimiter = ',')]
    kinds: Vec<String>,

    /// Filter visible edge relations (comma-separated or repeatable)
    #[arg(long = "relation", value_name = "REL", value_delimiter = ',')]
    relations: Vec<String>,

    /// Include structural `contains` edges
    #[arg(long)]
    include_contains: bool,

    /// Query backlinks targeting node ID
    #[arg(long, value_name = "ID")]
    backlinks: Option<String>,

    /// Emit machine-readable JSON output
    #[arg(long)]
    json: bool,
}

#[derive(Debug, Args)]
struct WatchArgs {
    #[command(flatten)]
    selection: Selection,
    /// Project root directory
    #[arg(long, value_name = "PATH", default_value = ".")]
    project: PathBuf,

    /// Debounce interval in milliseconds
    #[arg(long, value_name = "MS", default_value_t = 300)]
    debounce_ms: u64,

    /// Override `math.renderer` (e.g. `katex` or `mathjax`)
    #[arg(long, value_name = "RENDERER")]
    renderer: Option<String>,

    /// Override `math.mode` (`dynamic` or `static`)
    #[arg(long, value_enum)]
    math_mode: Option<CliMathMode>,

    /// Override `theme.name` (`academic`, `default`, `github`, `newsprint`, `night`, `pixyll`, `whitey`)
    #[arg(long, value_name = "THEME")]
    theme: Option<String>,

    /// Bypass incremental and notebook execution caches
    #[arg(long)]
    no_cache: bool,

    /// Run a single build cycle and exit
    #[arg(long)]
    once: bool,

    /// Exit after N build cycles (>= 1)
    #[arg(long, value_name = "N", value_parser = parse_positive_usize)]
    max_cycles: Option<usize>,

    /// Emit machine-readable JSON output (one JSON object per line)
    #[arg(long)]
    json: bool,
}

#[derive(Debug, Args)]
struct ServeArgs {
    #[command(flatten)]
    selection: Selection,
    /// Project root directory
    #[arg(long, value_name = "PATH", default_value = ".")]
    project: PathBuf,

    /// Loopback bind address (`127.0.0.1`, `localhost`, or `::1`)
    #[arg(long, default_value = "127.0.0.1", value_parser = parse_loopback_host)]
    host: String,

    /// Listen port (0–65535)
    #[arg(long, default_value_t = 8765)]
    port: u16,

    /// Watch source files and rebuild while serving
    #[arg(long)]
    watch: bool,

    /// Override `math.renderer` (e.g. `katex` or `mathjax`)
    #[arg(long, value_name = "RENDERER")]
    renderer: Option<String>,

    /// Override `math.mode` (`dynamic` or `static`)
    #[arg(long, value_enum)]
    math_mode: Option<CliMathMode>,

    /// Override `theme.name` (`academic`, `default`, `github`, `newsprint`, `night`, `pixyll`, `whitey`)
    #[arg(long, value_name = "THEME")]
    theme: Option<String>,

    /// Emit machine-readable JSON output
    #[arg(long)]
    json: bool,
}

fn parse_depth(raw: &str) -> Result<usize, String> {
    match raw.parse::<usize>() {
        Ok(d) if (1..=3).contains(&d) => Ok(d),
        _ => Err(tr!(
            "--depth 必须为 1、2 或 3",
            "--depth must be 1, 2 or 3",
            "--depth には 1、2、3 のいずれかを指定してください"
        )
        .to_owned()),
    }
}

fn parse_positive_usize(raw: &str) -> Result<usize, String> {
    match raw.parse::<usize>() {
        Ok(n) if n >= 1 => Ok(n),
        _ => Err(tr!(
            "必须为正整数（>= 1）",
            "Expected a positive integer (>= 1)",
            "正の整数（1 以上）を指定してください"
        )
        .to_owned()),
    }
}

fn parse_loopback_host(raw: &str) -> Result<String, String> {
    if raw == "127.0.0.1" || raw == "localhost" || raw == "::1" {
        Ok(raw.to_owned())
    } else {
        Err(tr!(
            "serve 仅允许绑定本地回环地址（127.0.0.1 / localhost / ::1）",
            "serve can only bind to a loopback address (127.0.0.1 / localhost / ::1)",
            "serve に指定できるのはループバックアドレス（127.0.0.1 / localhost / ::1）のみです"
        )
        .to_owned())
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    run_cli(&args)
}

fn run_cli(args: &[String]) -> ExitCode {
    let argv = std::iter::once("texel".to_owned()).chain(args.iter().cloned());
    let cli = match Cli::try_parse_from(argv) {
        Ok(cli) => cli,
        Err(err) => return handle_clap_error(args, err),
    };

    match cli.command {
        Commands::Create(a) => author::finish(a.run()),
        Commands::Format(a) => format::run(a),
        Commands::Add(a) => author::finish(a.run()),
        Commands::Init(a) => handle_init(a),
        Commands::Trust(a) => handle_trust(a),
        Commands::Check(a) => handle_compile("check", BuildMode::Check, a),
        Commands::Build(a) => handle_compile("build", BuildMode::Build, a),
        Commands::Graph(a) => handle_graph(a),
        Commands::Watch(a) => handle_watch(a),
        Commands::Serve(a) => handle_serve(a),
    }
}

fn handle_clap_error(args: &[String], err: clap::Error) -> ExitCode {
    match err.kind() {
        ErrorKind::DisplayHelp | ErrorKind::DisplayVersion => {
            let _ = err.print();
            ExitCode::SUCCESS
        }
        kind => {
            let as_json = args.iter().any(|a| a == "--json");
            let cmd = args
                .first()
                .filter(|a| !a.starts_with('-'))
                .map(String::as_str)
                .unwrap_or("texel");
            let summary = match kind {
                ErrorKind::UnknownArgument => {
                    tr!("未知命令行参数", "Unknown argument", "未知の引数です")
                }
                ErrorKind::InvalidSubcommand => {
                    tr!("未知子命令", "Unknown subcommand", "未知のサブコマンドです")
                }
                ErrorKind::MissingRequiredArgument => tr!(
                    "缺少必填参数",
                    "Missing required argument",
                    "必須の引数がありません"
                ),
                ErrorKind::ArgumentConflict => tr!(
                    "命令行参数冲突",
                    "Conflicting arguments",
                    "引数が競合しています"
                ),
                _ => tr!(
                    "命令行参数有误",
                    "Invalid command line",
                    "コマンドライン引数が無効です"
                ),
            };
            // Keep clap's exact argument spellings, suggestions and usage.
            let msg = format!("{summary}\n{}", err.render().to_string().trim());
            emit_simple_error(cmd, &Diagnostic::error("E0002", msg, None), as_json);
            ExitCode::from(2)
        }
    }
}

fn handle_init(args: InitArgs) -> ExitCode {
    let dir = args.path.unwrap_or_else(|| PathBuf::from("."));
    match init_project(&dir) {
        Ok(()) => {
            if args.json {
                let payload = json!({
                    "schema_version": 1,
                    "command": "init",
                    "status": "ok",
                    "diagnostics": [],
                    "manifest": null,
                    "stats": { "sections": 1, "blocks": 0, "errors": 0, "warnings": 0 }
                });
                println!(
                    "{}",
                    serde_json::to_string_pretty(&payload).unwrap_or_default()
                );
            } else {
                println!("Initialized Texel M1 project.");
            }
            ExitCode::SUCCESS
        }
        Err(diag) => {
            let exit_code = if diag.code == "E0002" { 2 } else { 1 };
            emit_simple_error("init", &diag, args.json);
            ExitCode::from(exit_code)
        }
    }
}

fn handle_trust(args: TrustArgs) -> ExitCode {
    match trust_notebook(&args.project, &args.notebook) {
        Ok(()) => {
            if args.json {
                let payload = json!({
                    "schema_version": 1,
                    "command": "trust",
                    "status": "ok",
                    "notebook": args.notebook,
                    "diagnostics": [],
                    "manifest": null,
                    "stats": { "sections": 0, "blocks": 0, "errors": 0, "warnings": 0 }
                });
                println!(
                    "{}",
                    serde_json::to_string_pretty(&payload).unwrap_or_default()
                );
            } else {
                println!(
                    "Trusted notebook: {} (note: explicit trust is not a sandbox)",
                    args.notebook
                );
            }
            ExitCode::SUCCESS
        }
        Err(diag) => {
            let exit_code = if diag.code == "E0002" { 2 } else { 1 };
            emit_simple_error("trust", &diag, args.json);
            ExitCode::from(exit_code)
        }
    }
}

fn handle_compile(command: &str, mode: BuildMode, args: CompileArgs) -> ExitCode {
    let request = BuildRequest {
        project_root: args.project,
        mode,
        execute: args.execute,
        no_cache: args.no_cache,
        renderer_override: args.renderer,
        math_mode_override: args.math_mode.map(MathMode::from),
        selection: args.selection.clone().into(),
        theme_override: args.theme,
        job_id: 1,
        generation: 1,
        cancel: None,
        progress: None,
    };
    let report = Compiler::run(&request, &HtmlBackend);
    emit_report(command, &report, args.json);

    match report.status {
        BuildStatus::Ok => ExitCode::SUCCESS,
        BuildStatus::Cancelled => ExitCode::from(130),
        BuildStatus::Failed => {
            if report.is_config_error {
                ExitCode::from(2)
            } else {
                ExitCode::from(1)
            }
        }
    }
}

fn handle_watch(args: WatchArgs) -> ExitCode {
    let max_cycles = if args.once { Some(1) } else { args.max_cycles };
    let as_json = args.json;

    let options = WatchOptions {
        project_root: args.project,
        debounce_ms: args.debounce_ms,
        renderer_override: args.renderer,
        math_mode_override: args.math_mode.map(MathMode::from),
        selection: args.selection.clone().into(),
        theme_override: args.theme,
        no_cache: args.no_cache,
        max_cycles,
        cancel: None,
    };

    let last = run_watch(&options, &HtmlBackend, |cycle, report| {
        if as_json {
            let line = json!({
                "schema_version": 1,
                "command": "watch",
                "cycle": cycle,
                "status": report.status,
                "diagnostics": report.diagnostics,
                "manifest": report.manifest,
                "stats": report.stats,
            });
            println!("{}", serde_json::to_string(&line).unwrap_or_default());
            let _ = std::io::stdout().flush();
        } else {
            for diag in &report.diagnostics {
                print_diagnostic(diag);
            }
            println!(
                "watch[#{cycle}]: {:?} ({} sections, {} reused, {} rendered, {} warnings)",
                report.status,
                report.stats.sections,
                report.stats.reused_pages,
                report.stats.rendered_pages,
                report.stats.warnings
            );
            let _ = std::io::stdout().flush();
        }
    });

    match last.status {
        BuildStatus::Ok => ExitCode::SUCCESS,
        BuildStatus::Cancelled => ExitCode::from(130),
        BuildStatus::Failed => {
            if last.is_config_error {
                ExitCode::from(2)
            } else {
                ExitCode::from(1)
            }
        }
    }
}

fn handle_serve(args: ServeArgs) -> ExitCode {
    let as_json = args.json;
    let req = BuildRequest {
        project_root: args.project.clone(),
        mode: BuildMode::Build,
        execute: false,
        no_cache: false,
        renderer_override: args.renderer.clone(),
        math_mode_override: args.math_mode.map(MathMode::from),
        selection: args.selection.clone().into(),
        theme_override: args.theme.clone(),
        job_id: 1,
        generation: 1,
        cancel: None,
        progress: None,
    };
    let report = Compiler::run(&req, &HtmlBackend);
    if report.status != BuildStatus::Ok {
        emit_report("serve", &report, as_json);
        return if report.is_config_error {
            ExitCode::from(2)
        } else {
            ExitCode::from(1)
        };
    }

    let canon_root = match check_root_dir(&args.project) {
        Ok(p) => p,
        Err(d) => {
            emit_simple_error("serve", &d, as_json);
            return ExitCode::from(1);
        }
    };
    let cfg_raw = match read_safe_utf8(&args.project, &canon_root, "texel.toml") {
        Ok(s) => s,
        Err(d) => {
            emit_simple_error("serve", &d, as_json);
            return ExitCode::from(2);
        }
    };
    let dist_dir = match texel_compiler::output_path(&cfg_raw, &req.selection) {
        Ok(path) => args.project.join(path),
        Err(d) => {
            emit_simple_error("serve", &d, as_json);
            return ExitCode::from(2);
        }
    };
    let server = match PreviewServer::start(dist_dir, &args.host, args.port) {
        Ok(s) => s,
        Err(d) => {
            emit_simple_error("serve", &d, as_json);
            return ExitCode::from(1);
        }
    };

    if as_json {
        let ready = json!({
            "schema_version": 1,
            "command": "serve",
            "status": "serving",
            "url": server.url(),
            "port": server.port(),
            "watch": args.watch,
        });
        println!("{}", serde_json::to_string(&ready).unwrap_or_default());
        let _ = std::io::stdout().flush();
    } else {
        println!("Serving Texel preview at {}", server.url());
        let _ = std::io::stdout().flush();
    }

    if args.watch {
        let cancel = Arc::new(AtomicBool::new(false));
        let watch_opts = WatchOptions {
            project_root: args.project,
            debounce_ms: 300,
            renderer_override: args.renderer,
            math_mode_override: args.math_mode.map(MathMode::from),
            selection: args.selection.clone().into(),
            theme_override: args.theme,
            no_cache: false,
            max_cycles: None,
            cancel: Some(cancel),
        };
        run_watch(&watch_opts, &HtmlBackend, |_cycle, _rep| {});
    } else {
        loop {
            std::thread::sleep(std::time::Duration::from_secs(60));
        }
    }
    drop(server);
    ExitCode::SUCCESS
}

fn handle_graph(args: GraphArgs) -> ExitCode {
    let as_json = args.json;
    let node_kinds: BTreeSet<String> = args
        .kinds
        .iter()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect();
    let edge_kinds: BTreeSet<String> = args
        .relations
        .iter()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect();

    let request = BuildRequest::simple(args.project, BuildMode::Check);
    let report = Compiler::run(&request, &HtmlBackend);
    if report.status == BuildStatus::Failed {
        emit_report("graph", &report, as_json);
        return if report.is_config_error {
            ExitCode::from(2)
        } else {
            ExitCode::from(1)
        };
    }

    let Some(graph) = report
        .project
        .as_ref()
        .map(|p| &p.graph)
        .or_else(|| report.resolved.as_ref().map(|b| &b.graph))
    else {
        let diag = Diagnostic::error(
            "E0003",
            tr!(
                "内部错误：缺少 ResolvedBook",
                "Internal error, missing ResolvedBook",
                "内部エラーです。ResolvedBook がありません"
            ),
            None,
        );
        emit_simple_error("graph", &diag, as_json);
        return ExitCode::from(1);
    };

    let selected_graph = if let Some(focus_id) = &args.focus {
        let limit = args.max_nodes.unwrap_or(graph.max_local_nodes);
        match query_local_graph(
            graph,
            focus_id,
            args.depth,
            limit,
            (!node_kinds.is_empty()).then_some(&node_kinds),
            (!edge_kinds.is_empty()).then_some(&edge_kinds),
            args.include_contains,
        ) {
            Ok(g) => g,
            Err(diag) => {
                let code = if diag.code == "E0002" { 2 } else { 1 };
                emit_simple_error("graph", &diag, as_json);
                return ExitCode::from(code);
            }
        }
    } else {
        graph.clone()
    };

    let backlinks = if let Some(target) = &args.backlinks {
        match query_backlinks(graph, target, args.include_contains) {
            Ok(list) => Some(list),
            Err(diag) => {
                let code = if diag.code == "E0002" { 2 } else { 1 };
                emit_simple_error("graph", &diag, as_json);
                return ExitCode::from(code);
            }
        }
    } else {
        None
    };

    if as_json {
        let payload = json!({
            "schema_version": 1,
            "command": "graph",
            "status": "ok",
            "diagnostics": report.diagnostics,
            "graph": selected_graph,
            "backlinks": backlinks,
            "stats": report.stats,
        });
        println!(
            "{}",
            serde_json::to_string_pretty(&payload).unwrap_or_default()
        );
    } else {
        for diag in &report.diagnostics {
            print_diagnostic(diag);
        }
        if let Some(list) = backlinks {
            let payload = json!({
                "schema_version": 1,
                "target": args.backlinks,
                "backlinks": list,
            });
            println!(
                "{}",
                serde_json::to_string_pretty(&payload).unwrap_or_default()
            );
        } else {
            println!(
                "{}",
                serde_json::to_string_pretty(&selected_graph).unwrap_or_default()
            );
        }
    }
    ExitCode::SUCCESS
}

fn emit_report(command: &str, report: &BuildReport, as_json: bool) {
    if as_json {
        let payload = json!({
            "schema_version": 1,
            "command": command,
            "status": report.status,
            "diagnostics": report.diagnostics,
            "manifest": report.manifest,
            "stats": report.stats,
        });
        println!(
            "{}",
            serde_json::to_string_pretty(&payload).unwrap_or_default()
        );
        return;
    }

    for diag in &report.diagnostics {
        print_diagnostic(diag);
    }
    if report.status == BuildStatus::Ok {
        println!(
            "{command}: ok ({} sections, {} blocks, {} warnings)",
            report.stats.sections, report.stats.blocks, report.stats.warnings
        );
    }
}

fn emit_simple_error(command: &str, diag: &Diagnostic, as_json: bool) {
    if as_json {
        let payload = json!({
            "schema_version": 1,
            "command": command,
            "status": "failed",
            "diagnostics": [diag],
            "manifest": null,
            "stats": { "sections": 0, "blocks": 0, "errors": 1, "warnings": 0 }
        });
        println!(
            "{}",
            serde_json::to_string_pretty(&payload).unwrap_or_default()
        );
    } else {
        print_diagnostic(diag);
    }
}

fn print_diagnostic(diag: &Diagnostic) {
    let level = match diag.severity {
        Severity::Error => "error",
        Severity::Warning => "warning",
    };
    if let Some(span) = &diag.primary {
        if let Some(pos) = &diag.position {
            eprintln!(
                "{level}[{}]: {} ({}:{}:{})",
                diag.code, diag.message, span.source, pos.line, pos.column
            );
        } else {
            eprintln!(
                "{level}[{}]: {} ({}:{}..{})",
                diag.code, diag.message, span.source, span.start, span.end
            );
        }
    } else {
        eprintln!("{level}[{}]: {}", diag.code, diag.message);
    }
    for (i, rel) in diag.related.iter().enumerate() {
        let label = tr!("关联位置", "Related location", "関連箇所");
        if let Some(pos) = diag.related_positions.get(i) {
            eprintln!("  note: {label} {}:{}:{}", rel.source, pos.line, pos.column);
        } else {
            eprintln!(
                "  note: {label} {} ({}..{})",
                rel.source, rel.start, rel.end
            );
        }
    }
    if let Some(hint) = &diag.hint {
        eprintln!("  hint: {hint}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    fn parse(args: &[&str]) -> Result<Cli, clap::Error> {
        Cli::try_parse_from(std::iter::once("texel").chain(args.iter().copied()))
    }

    #[test]
    fn verify_clap_command_definition() {
        Cli::command().debug_assert();
    }

    #[test]
    fn collection_requires_blog_even_when_another_kind_is_present() {
        for kind in ["--book", "--project"] {
            assert!(parse(&["create", "test", kind, "--collection"]).is_err());
        }
        assert!(parse(&["create", "test", "--blog", "--collection"]).is_ok());
    }

    #[test]
    fn parse_subcommands_and_equals_syntax() {
        let init = parse(&["init", "my-notes", "--json"]).expect("init");
        assert!(matches!(
            init.command,
            Commands::Init(InitArgs {
                path: Some(ref p),
                json: true
            }) if p == &PathBuf::from("my-notes")
        ));

        let trust = parse(&["trust", "notes/a.ipynb", "--project=proj"]).expect("trust");
        assert!(matches!(
            trust.command,
            Commands::Trust(TrustArgs {
                ref notebook,
                ref project,
                json: false
            }) if notebook == "notes/a.ipynb" && project == &PathBuf::from("proj")
        ));

        let build = parse(&[
            "build",
            "--project=demo",
            "--renderer=mathjax",
            "--execute",
            "--no-cache",
            "--json",
        ])
        .expect("build");
        assert!(matches!(
            build.command,
            Commands::Build(CompileArgs {
                selection: _, ref project,
                execute: true,
                no_cache: true,
                renderer: Some(ref r),
                math_mode: None,
                theme: None,
                json: true
            }) if project == &PathBuf::from("demo") && r == "mathjax"
        ));

        let build_static =
            parse(&["build", "--math-mode", "static", "--theme=newsprint"]).expect("build static");
        assert!(matches!(
            build_static.command,
            Commands::Build(CompileArgs {
                math_mode: Some(CliMathMode::Static),
                theme: Some(ref t),
                ..
            }) if t == "newsprint"
        ));

        let graph = parse(&[
            "graph",
            "--focus",
            "thm-ftc",
            "--depth",
            "3",
            "--max-nodes",
            "50",
            "--kind",
            "theorem,definition",
            "--relation",
            "depends_on,references",
            "--include-contains",
            "--backlinks",
            "def-continuity",
        ])
        .expect("graph");
        match graph.command {
            Commands::Graph(g) => {
                assert_eq!(g.focus.as_deref(), Some("thm-ftc"));
                assert_eq!(g.depth, 3);
                assert_eq!(g.max_nodes, Some(50));
                assert_eq!(g.kinds, vec!["theorem", "definition"]);
                assert_eq!(g.relations, vec!["depends_on", "references"]);
                assert!(g.include_contains);
                assert_eq!(g.backlinks.as_deref(), Some("def-continuity"));
            }
            other => panic!("unexpected command: {other:?}"),
        }

        let watch = parse(&[
            "watch",
            "--debounce-ms",
            "150",
            "--max-cycles",
            "2",
            "--no-cache",
        ])
        .expect("watch");
        assert!(matches!(
            watch.command,
            Commands::Watch(WatchArgs {
                debounce_ms: 150,
                max_cycles: Some(2),
                no_cache: true,
                once: false,
                ..
            })
        ));

        let serve =
            parse(&["serve", "--host", "localhost", "--port", "9000", "--watch"]).expect("serve");
        assert!(matches!(
            serve.command,
            Commands::Serve(ServeArgs {
                ref host,
                port: 9000,
                watch: true,
                ..
            }) if host == "localhost"
        ));
    }

    #[test]
    fn reject_invalid_arguments() {
        assert!(parse(&["graph", "--depth", "0"]).is_err());
        assert!(parse(&["graph", "--depth", "4"]).is_err());
        assert!(parse(&["graph", "--max-nodes", "0"]).is_err());
        assert!(parse(&["watch", "--max-cycles", "0"]).is_err());
        assert!(parse(&["serve", "--host", "0.0.0.0"]).is_err());
        assert!(parse(&["serve", "--port", "70000"]).is_err());
        assert!(parse(&["trust"]).is_err());
        assert!(parse(&["build", "--math-mode", "hybrid"]).is_err());
        assert!(parse(&["nonexistent-subcmd"]).is_err());
    }

    #[test]
    fn exit_codes_for_help_version_and_errors() {
        assert_eq!(run_cli(&["--help".into()]), ExitCode::SUCCESS);
        assert_eq!(run_cli(&["--version".into()]), ExitCode::SUCCESS);
        assert_eq!(
            run_cli(&["build".into(), "--help".into()]),
            ExitCode::SUCCESS
        );
        assert_eq!(run_cli(&[]), ExitCode::from(2));
        assert_eq!(
            run_cli(&["nonexistent".into(), "--json".into()]),
            ExitCode::from(2)
        );
        assert_eq!(
            run_cli(&[
                "serve".into(),
                "--host".into(),
                "0.0.0.0".into(),
                "--json".into()
            ]),
            ExitCode::from(2)
        );
    }
}
