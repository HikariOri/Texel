//! Pure-data `texel-engine` binary invoked by the Texel v2 Node.js CLI (ADR 0050).
//!
//! Contains zero HTML, CSS, frontend JS, or UI i18n logic. Emits deterministic JSON IR v3
//! (`site-ir.json`, `graph.json`, `search.json`, `diagnostics.json`, `assets-manifest.json`)
//! and content-hashed media assets.

use clap::{Parser, Subcommand};
use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Read};
use std::path::PathBuf;
use std::process::ExitCode;
use texel_compiler::engine_v2::{EngineCompileRequest, run_engine};
use texel_compiler::fs_safe::{check_root_dir, read_safe_utf8, resolve_no_symlink};
use texel_compiler::{format_markdown, trust_notebook};
use texel_core::ir_v3::{
    CompilerMode, DiagnosticsReportV3, EngineConfig, EngineDiagnosticV3, IR_V3_SCHEMA_VERSION,
};
use texel_core::{Severity, SourceFile};

#[derive(Parser)]
#[command(
    name = "texel-engine",
    version,
    about = "Internal pure-data Rust compiler engine for Texel v2"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Discover, parse, validate, resolve, and emit deterministic JSON IR v3 into `--out-ir`.
    Compile {
        /// Project root directory containing `blogs/`, `books/`, and optional `about/`.
        #[arg(long, default_value = ".")]
        project: PathBuf,
        /// Destination directory for emitted JSON IR v3 and `assets/`.
        #[arg(long = "out-ir")]
        out_ir: PathBuf,
        /// Read EngineConfig JSON from stdin.
        #[arg(long = "config-stdin", conflicts_with = "config")]
        config_stdin: bool,
        /// Read EngineConfig JSON from a file path.
        #[arg(long)]
        config: Option<PathBuf>,
        /// Allow executing explicitly trusted Jupyter notebooks.
        #[arg(long)]
        execute: bool,
        /// Bypass incremental caches.
        #[arg(long)]
        no_cache: bool,
        /// Include works and chapters marked `draft: true`.
        #[arg(long = "include-drafts")]
        include_drafts: bool,
        /// Override compiler mode to strict.
        #[arg(long, conflicts_with = "loose")]
        strict: bool,
        /// Override compiler mode to loose.
        #[arg(long, conflicts_with = "strict")]
        loose: bool,
        /// Number of parallel compilation workers (`1` forces serial; omitted defaults to auto).
        #[arg(short = 'j', long, value_parser = parse_positive_jobs)]
        jobs: Option<usize>,
        /// Emit machine-readable JSON summary and diagnostics to stdout.
        #[arg(long)]
        json: bool,
    },
    /// Validate structure, frontmatter, references, and bibliography without writing IR output.
    Check {
        /// Project root directory.
        #[arg(long, default_value = ".")]
        project: PathBuf,
        /// Read EngineConfig JSON from stdin.
        #[arg(long = "config-stdin", conflicts_with = "config")]
        config_stdin: bool,
        /// Read EngineConfig JSON from a file path.
        #[arg(long)]
        config: Option<PathBuf>,
        /// Allow executing explicitly trusted Jupyter notebooks.
        #[arg(long)]
        execute: bool,
        /// Bypass incremental caches.
        #[arg(long)]
        no_cache: bool,
        /// Include works and chapters marked `draft: true`.
        #[arg(long = "include-drafts")]
        include_drafts: bool,
        /// Override compiler mode to strict.
        #[arg(long, conflicts_with = "loose")]
        strict: bool,
        /// Override compiler mode to loose.
        #[arg(long, conflicts_with = "strict")]
        loose: bool,
        /// Number of parallel compilation workers (`1` forces serial; omitted defaults to auto).
        #[arg(short = 'j', long, value_parser = parse_positive_jobs)]
        jobs: Option<usize>,
        /// Emit machine-readable JSON summary and diagnostics to stdout.
        #[arg(long)]
        json: bool,
    },
    /// Format CJK/Latin spacing in a single Markdown file.
    Format {
        /// Project root directory.
        #[arg(long, default_value = ".")]
        project: PathBuf,
        /// Project-relative POSIX path to a `.md` file.
        #[arg(long)]
        file: String,
        /// Check formatting without writing.
        #[arg(long, conflicts_with = "write")]
        check: bool,
        /// Write formatted content back to disk.
        #[arg(long, conflicts_with = "check")]
        write: bool,
    },
    /// Explicitly record trust for a Jupyter notebook path before `--execute`.
    Trust {
        /// Project root directory.
        #[arg(long, default_value = ".")]
        project: PathBuf,
        /// Project-relative POSIX path to a `.ipynb` file.
        notebook: String,
    },
}

fn parse_positive_jobs(s: &str) -> Result<usize, String> {
    let n: usize = s
        .parse()
        .map_err(|_| format!("invalid --jobs value `{s}`; expected a positive integer"))?;
    if n == 0 {
        return Err("--jobs must be at least 1".into());
    }
    Ok(n)
}

fn load_config(
    config_stdin: bool,
    config_file: Option<&PathBuf>,
    include_drafts: bool,
    strict: bool,
    loose: bool,
) -> Result<EngineConfig, Box<EngineDiagnosticV3>> {
    let mut cfg = if config_stdin {
        let mut raw = String::new();
        io::stdin().read_to_string(&mut raw).map_err(|e| {
            Box::new(config_diag(
                "config_stdin_read_failed",
                format!("Failed to read EngineConfig JSON from stdin: {e}"),
            ))
        })?;
        if raw.trim().is_empty() {
            EngineConfig::default()
        } else {
            serde_json::from_str::<EngineConfig>(&raw).map_err(|e| {
                Box::new(config_diag(
                    "invalid_engine_config",
                    format!("Invalid EngineConfig JSON on stdin: {e}"),
                ))
            })?
        }
    } else if let Some(path) = config_file {
        let raw = fs::read_to_string(path).map_err(|e| {
            Box::new(config_diag(
                "config_file_read_failed",
                format!("Failed to read EngineConfig file: {e}"),
            ))
        })?;
        serde_json::from_str::<EngineConfig>(&raw).map_err(|e| {
            Box::new(config_diag(
                "invalid_engine_config",
                format!("Invalid EngineConfig JSON: {e}"),
            ))
        })?
    } else {
        EngineConfig::default()
    };
    if include_drafts {
        cfg.include_drafts = true;
    }
    if strict {
        cfg.compiler.mode = CompilerMode::Strict;
    } else if loose {
        cfg.compiler.mode = CompilerMode::Loose;
    }
    if cfg.notebook.max_concurrency == Some(0) {
        return Err(Box::new(config_diag(
            "invalid_config_value",
            "`notebook.max_concurrency` must be at least 1".into(),
        )));
    }
    Ok(cfg)
}

fn config_diag(key: &str, msg: String) -> EngineDiagnosticV3 {
    EngineDiagnosticV3 {
        code: "E0002".into(),
        severity: Severity::Error,
        key: key.into(),
        params: BTreeMap::new(),
        fallback_message: msg,
        primary: None,
        related: Vec::new(),
    }
}

fn emit_cli_result(ok: bool, report: &DiagnosticsReportV3, json_mode: bool) {
    if json_mode {
        let payload = serde_json::json!({
            "schema_version": IR_V3_SCHEMA_VERSION,
            "ok": ok,
            "diagnostics": report.diagnostics,
        });
        println!(
            "{}",
            serde_json::to_string_pretty(&payload).unwrap_or_default()
        );
    } else {
        for d in &report.diagnostics {
            let sev = match d.severity {
                Severity::Error => "error",
                Severity::Warning => "warning",
            };
            if let Some(loc) = &d.primary {
                if let Some(pos) = &loc.position {
                    eprintln!(
                        "{sev}[{}]: {} ({}:{}:{})",
                        d.code, d.fallback_message, loc.file, pos.line, pos.column
                    );
                } else {
                    eprintln!(
                        "{sev}[{}]: {} ({} [{}..{}])",
                        d.code, d.fallback_message, loc.file, loc.start, loc.end
                    );
                }
            } else {
                eprintln!("{sev}[{}]: {}", d.code, d.fallback_message);
            }
        }
    }
}

fn main() -> ExitCode {
    let handle = std::thread::Builder::new()
        .name("texel-engine".into())
        .stack_size(16 * 1024 * 1024)
        .spawn(run_cli);
    match handle {
        Ok(h) => h.join().unwrap_or(ExitCode::from(2)),
        Err(_) => run_cli(),
    }
}

fn run_cli() -> ExitCode {
    let cli = Cli::parse();
    match cli.command {
        Commands::Compile {
            project,
            out_ir,
            config_stdin,
            config,
            execute,
            no_cache,
            include_drafts,
            strict,
            loose,
            jobs,
            json,
        } => {
            let cfg =
                match load_config(config_stdin, config.as_ref(), include_drafts, strict, loose) {
                    Ok(c) => c,
                    Err(d) => {
                        emit_cli_result(
                            false,
                            &DiagnosticsReportV3 {
                                schema_version: IR_V3_SCHEMA_VERSION,
                                diagnostics: vec![*d],
                            },
                            json,
                        );
                        return ExitCode::from(2);
                    }
                };
            let report = run_engine(&EngineCompileRequest {
                project_root: project,
                out_ir: Some(out_ir),
                config: cfg,
                execute,
                no_cache,
                jobs,
            });
            emit_cli_result(report.ok, &report.diagnostics, json);
            if report.ok {
                ExitCode::SUCCESS
            } else if report.config_error {
                ExitCode::from(2)
            } else {
                ExitCode::from(1)
            }
        }
        Commands::Check {
            project,
            config_stdin,
            config,
            execute,
            no_cache,
            include_drafts,
            strict,
            loose,
            jobs,
            json,
        } => {
            let cfg =
                match load_config(config_stdin, config.as_ref(), include_drafts, strict, loose) {
                    Ok(c) => c,
                    Err(d) => {
                        emit_cli_result(
                            false,
                            &DiagnosticsReportV3 {
                                schema_version: IR_V3_SCHEMA_VERSION,
                                diagnostics: vec![*d],
                            },
                            json,
                        );
                        return ExitCode::from(2);
                    }
                };
            let report = run_engine(&EngineCompileRequest {
                project_root: project,
                out_ir: None,
                config: cfg,
                execute,
                no_cache,
                jobs,
            });
            emit_cli_result(report.ok, &report.diagnostics, json);
            if report.ok {
                ExitCode::SUCCESS
            } else if report.config_error {
                ExitCode::from(2)
            } else {
                ExitCode::from(1)
            }
        }
        Commands::Format {
            project,
            file,
            check,
            write,
        } => {
            if !file.ends_with(".md") {
                eprintln!("error[E0002]: format requires a relative .md file path");
                return ExitCode::from(2);
            }
            let canon = match check_root_dir(&project) {
                Ok(c) => c,
                Err(d) => {
                    eprintln!("error[{}]: {}", d.code, d.message);
                    return ExitCode::from(2);
                }
            };
            let raw = match read_safe_utf8(&project, &canon, &file) {
                Ok(s) => s,
                Err(d) => {
                    eprintln!("error[{}]: {}", d.code, d.message);
                    return ExitCode::from(2);
                }
            };
            let src = SourceFile::new(&file, raw.clone());
            match format_markdown(&src, None) {
                Ok(formatted) => {
                    let changed = formatted != raw;
                    if check {
                        if changed {
                            eprintln!("format: {file} needs formatting");
                            ExitCode::from(1)
                        } else {
                            ExitCode::SUCCESS
                        }
                    } else if write {
                        if changed {
                            match resolve_no_symlink(&project, &file)
                                .map_err(|d| d.message)
                                .and_then(|p| fs::write(p, formatted).map_err(|e| e.to_string()))
                            {
                                Ok(()) => ExitCode::SUCCESS,
                                Err(msg) => {
                                    eprintln!("error[E0003]: {msg}");
                                    ExitCode::from(2)
                                }
                            }
                        } else {
                            ExitCode::SUCCESS
                        }
                    } else {
                        print!("{formatted}");
                        ExitCode::SUCCESS
                    }
                }
                Err(d) => {
                    eprintln!("error[{}]: {}", d.code, d.message);
                    if d.code == "E0002" || d.code == "E0003" {
                        ExitCode::from(2)
                    } else {
                        ExitCode::from(1)
                    }
                }
            }
        }
        Commands::Trust { project, notebook } => match trust_notebook(&project, &notebook) {
            Ok(()) => ExitCode::SUCCESS,
            Err(d) => {
                eprintln!("error[{}]: {}", d.code, d.message);
                ExitCode::from(2)
            }
        },
    }
}
