//! Texel CLI: init, trust, check, and build using std argument parsing.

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
use texel_core::{Diagnostic, Severity, parse_config};
use texel_render_html::HtmlBackend;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    run_cli(&args)
}

fn run_cli(args: &[String]) -> ExitCode {
    let Some(cmd) = args.first().map(String::as_str) else {
        print_usage();
        return ExitCode::from(2);
    };

    match cmd {
        "-h" | "--help" | "help" => {
            print_usage();
            ExitCode::SUCCESS
        }
        "-V" | "--version" => {
            println!("texel {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        "init" => handle_init(&args[1..]),
        "trust" => handle_trust(&args[1..]),
        "check" => handle_compile("check", BuildMode::Check, &args[1..]),
        "build" => handle_compile("build", BuildMode::Build, &args[1..]),
        "graph" => handle_graph(&args[1..]),
        "watch" => handle_watch(&args[1..]),
        "serve" => handle_serve(&args[1..]),
        other => {
            let as_json = args.iter().any(|a| a == "--json");
            let diag = Diagnostic::error("E0002", format!("未知子命令：{other}"), None);
            emit_simple_error(other, &diag, as_json);
            ExitCode::from(2)
        }
    }
}

fn handle_init(args: &[String]) -> ExitCode {
    let mut target: Option<PathBuf> = None;
    let mut as_json = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--json" => as_json = true,
            flag if flag.starts_with('-') => {
                let diag = Diagnostic::error("E0002", format!("init 不支持参数：{flag}"), None);
                emit_simple_error("init", &diag, as_json);
                return ExitCode::from(2);
            }
            path => {
                if target.is_some() {
                    let diag = Diagnostic::error("E0002", "init 最多接受一个目录参数", None);
                    emit_simple_error("init", &diag, as_json);
                    return ExitCode::from(2);
                }
                target = Some(PathBuf::from(path));
            }
        }
        i += 1;
    }

    let dir = target.unwrap_or_else(|| PathBuf::from("."));
    match init_project(&dir) {
        Ok(()) => {
            if as_json {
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
            emit_simple_error("init", &diag, as_json);
            ExitCode::from(exit_code)
        }
    }
}

fn handle_trust(args: &[String]) -> ExitCode {
    let mut project_root = PathBuf::from(".");
    let mut notebook_rel: Option<String> = None;
    let mut as_json = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--project" => {
                i += 1;
                let Some(val) = args.get(i) else {
                    let diag = Diagnostic::error("E0002", "--project 缺少路径参数", None);
                    emit_simple_error("trust", &diag, as_json);
                    return ExitCode::from(2);
                };
                project_root = PathBuf::from(val);
            }
            "--json" => as_json = true,
            flag if flag.starts_with('-') => {
                let diag = Diagnostic::error("E0002", format!("trust 不支持参数：{flag}"), None);
                emit_simple_error("trust", &diag, as_json);
                return ExitCode::from(2);
            }
            rel => {
                if notebook_rel.is_some() {
                    let diag =
                        Diagnostic::error("E0002", "trust 每次仅接受一个 Notebook 路径", None);
                    emit_simple_error("trust", &diag, as_json);
                    return ExitCode::from(2);
                }
                notebook_rel = Some(rel.to_owned());
            }
        }
        i += 1;
    }

    let Some(rel) = notebook_rel else {
        let diag = Diagnostic::error("E0002", "trust 缺少 Notebook 相对路径参数", None);
        emit_simple_error("trust", &diag, as_json);
        return ExitCode::from(2);
    };

    match trust_notebook(&project_root, &rel) {
        Ok(()) => {
            if as_json {
                let payload = json!({
                    "schema_version": 1,
                    "command": "trust",
                    "status": "ok",
                    "notebook": rel,
                    "diagnostics": [],
                    "manifest": null,
                    "stats": { "sections": 0, "blocks": 0, "errors": 0, "warnings": 0 }
                });
                println!(
                    "{}",
                    serde_json::to_string_pretty(&payload).unwrap_or_default()
                );
            } else {
                println!("Trusted notebook: {rel} (note: explicit trust is not a sandbox)");
            }
            ExitCode::SUCCESS
        }
        Err(diag) => {
            let exit_code = if diag.code == "E0002" { 2 } else { 1 };
            emit_simple_error("trust", &diag, as_json);
            ExitCode::from(exit_code)
        }
    }
}

fn handle_compile(command: &str, mode: BuildMode, args: &[String]) -> ExitCode {
    let mut project_root = PathBuf::from(".");
    let mut execute = false;
    let mut no_cache = false;
    let mut renderer_override: Option<String> = None;
    let mut as_json = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--project" => {
                i += 1;
                let Some(val) = args.get(i) else {
                    let diag = Diagnostic::error("E0002", "--project 缺少路径参数", None);
                    emit_simple_error(command, &diag, as_json);
                    return ExitCode::from(2);
                };
                project_root = PathBuf::from(val);
            }
            "--execute" => execute = true,
            "--no-cache" => no_cache = true,
            "--renderer" => {
                i += 1;
                let Some(val) = args.get(i) else {
                    let diag = Diagnostic::error("E0002", "--renderer 缺少参数值", None);
                    emit_simple_error(command, &diag, as_json);
                    return ExitCode::from(2);
                };
                renderer_override = Some(val.clone());
            }
            "--json" => as_json = true,
            other => {
                let diag =
                    Diagnostic::error("E0002", format!("{command} 不支持参数：{other}"), None);
                emit_simple_error(command, &diag, as_json);
                return ExitCode::from(2);
            }
        }
        i += 1;
    }

    let request = BuildRequest {
        project_root,
        mode,
        execute,
        no_cache,
        renderer_override,
        job_id: 1,
        generation: 1,
        cancel: None,
        progress: None,
    };
    let report = Compiler::run(&request, &HtmlBackend);
    emit_report(command, &report, as_json);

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

fn handle_watch(args: &[String]) -> ExitCode {
    let mut project_root = PathBuf::from(".");
    let mut debounce_ms = 300u64;
    let mut renderer_override: Option<String> = None;
    let mut no_cache = false;
    let mut max_cycles: Option<usize> = None;
    let mut as_json = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--project" => {
                i += 1;
                let Some(val) = args.get(i) else {
                    let diag = Diagnostic::error("E0002", "--project 缺少路径参数", None);
                    emit_simple_error("watch", &diag, as_json);
                    return ExitCode::from(2);
                };
                project_root = PathBuf::from(val);
            }
            "--debounce-ms" => {
                i += 1;
                let Some(val) = args.get(i).and_then(|v| v.parse::<u64>().ok()) else {
                    let diag = Diagnostic::error("E0002", "--debounce-ms 必须为非负整数", None);
                    emit_simple_error("watch", &diag, as_json);
                    return ExitCode::from(2);
                };
                debounce_ms = val;
            }
            "--renderer" => {
                i += 1;
                let Some(val) = args.get(i) else {
                    let diag = Diagnostic::error("E0002", "--renderer 缺少参数值", None);
                    emit_simple_error("watch", &diag, as_json);
                    return ExitCode::from(2);
                };
                renderer_override = Some(val.clone());
            }
            "--no-cache" => no_cache = true,
            "--once" => max_cycles = Some(1),
            "--max-cycles" => {
                i += 1;
                let Some(val) = args
                    .get(i)
                    .and_then(|v| v.parse::<usize>().ok())
                    .filter(|&n| n >= 1)
                else {
                    let diag = Diagnostic::error("E0002", "--max-cycles 必须为正整数", None);
                    emit_simple_error("watch", &diag, as_json);
                    return ExitCode::from(2);
                };
                max_cycles = Some(val);
            }
            "--json" => as_json = true,
            other => {
                let diag = Diagnostic::error("E0002", format!("watch 不支持参数：{other}"), None);
                emit_simple_error("watch", &diag, as_json);
                return ExitCode::from(2);
            }
        }
        i += 1;
    }

    let options = WatchOptions {
        project_root,
        debounce_ms,
        renderer_override,
        no_cache,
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

fn handle_serve(args: &[String]) -> ExitCode {
    let mut project_root = PathBuf::from(".");
    let mut host = "127.0.0.1".to_owned();
    let mut port = 8765u16;
    let mut with_watch = false;
    let mut renderer_override: Option<String> = None;
    let mut as_json = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--project" => {
                i += 1;
                let Some(val) = args.get(i) else {
                    let diag = Diagnostic::error("E0002", "--project 缺少路径参数", None);
                    emit_simple_error("serve", &diag, as_json);
                    return ExitCode::from(2);
                };
                project_root = PathBuf::from(val);
            }
            "--host" => {
                i += 1;
                let Some(val) = args.get(i) else {
                    let diag = Diagnostic::error("E0002", "--host 缺少参数值", None);
                    emit_simple_error("serve", &diag, as_json);
                    return ExitCode::from(2);
                };
                if val != "127.0.0.1" && val != "localhost" && val != "::1" {
                    let diag = Diagnostic::error(
                        "E0002",
                        "serve 仅允许绑定本地回环地址（127.0.0.1 / localhost / ::1）",
                        None,
                    );
                    emit_simple_error("serve", &diag, as_json);
                    return ExitCode::from(2);
                }
                host = val.clone();
            }
            "--port" => {
                i += 1;
                let Some(val) = args.get(i).and_then(|v| v.parse::<u16>().ok()) else {
                    let diag = Diagnostic::error("E0002", "--port 必须为 0–65535 整数", None);
                    emit_simple_error("serve", &diag, as_json);
                    return ExitCode::from(2);
                };
                port = val;
            }
            "--watch" => with_watch = true,
            "--renderer" => {
                i += 1;
                let Some(val) = args.get(i) else {
                    let diag = Diagnostic::error("E0002", "--renderer 缺少参数值", None);
                    emit_simple_error("serve", &diag, as_json);
                    return ExitCode::from(2);
                };
                renderer_override = Some(val.clone());
            }
            "--json" => as_json = true,
            other => {
                let diag = Diagnostic::error("E0002", format!("serve 不支持参数：{other}"), None);
                emit_simple_error("serve", &diag, as_json);
                return ExitCode::from(2);
            }
        }
        i += 1;
    }

    let req = BuildRequest {
        project_root: project_root.clone(),
        mode: BuildMode::Build,
        execute: false,
        no_cache: false,
        renderer_override: renderer_override.clone(),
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

    let canon_root = match check_root_dir(&project_root) {
        Ok(p) => p,
        Err(d) => {
            emit_simple_error("serve", &d, as_json);
            return ExitCode::from(1);
        }
    };
    let cfg_raw = match read_safe_utf8(&project_root, &canon_root, "texel.toml") {
        Ok(s) => s,
        Err(d) => {
            emit_simple_error("serve", &d, as_json);
            return ExitCode::from(2);
        }
    };
    let cfg = match parse_config(&cfg_raw) {
        Ok(c) => c,
        Err(d) => {
            emit_simple_error("serve", &d, as_json);
            return ExitCode::from(2);
        }
    };
    let dist_dir = project_root.join(
        cfg.project
            .output
            .replace('/', std::path::MAIN_SEPARATOR_STR),
    );
    let server = match PreviewServer::start(dist_dir, &host, port) {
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
            "watch": with_watch,
        });
        println!("{}", serde_json::to_string(&ready).unwrap_or_default());
        let _ = std::io::stdout().flush();
    } else {
        println!("Serving Texel preview at {}", server.url());
        let _ = std::io::stdout().flush();
    }

    if with_watch {
        let cancel = Arc::new(AtomicBool::new(false));
        let watch_opts = WatchOptions {
            project_root,
            debounce_ms: 300,
            renderer_override,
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

fn handle_graph(args: &[String]) -> ExitCode {
    let mut project_root = PathBuf::from(".");
    let mut focus: Option<String> = None;
    let mut depth: usize = 2;
    let mut max_nodes: Option<usize> = None;
    let mut node_kinds: BTreeSet<String> = BTreeSet::new();
    let mut edge_kinds: BTreeSet<String> = BTreeSet::new();
    let mut include_contains = false;
    let mut backlinks_target: Option<String> = None;
    let mut as_json = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--project" => {
                i += 1;
                let Some(val) = args.get(i) else {
                    let diag = Diagnostic::error("E0002", "--project 缺少路径参数", None);
                    emit_simple_error("graph", &diag, as_json);
                    return ExitCode::from(2);
                };
                project_root = PathBuf::from(val);
            }
            "--focus" => {
                i += 1;
                let Some(val) = args.get(i) else {
                    let diag = Diagnostic::error("E0002", "--focus 缺少节点 ID 参数", None);
                    emit_simple_error("graph", &diag, as_json);
                    return ExitCode::from(2);
                };
                focus = Some(val.clone());
            }
            "--depth" => {
                i += 1;
                let Some(val) = args.get(i) else {
                    let diag = Diagnostic::error("E0002", "--depth 缺少整数参数（1..=3）", None);
                    emit_simple_error("graph", &diag, as_json);
                    return ExitCode::from(2);
                };
                match val.parse::<usize>() {
                    Ok(d) if (1..=3).contains(&d) => depth = d,
                    _ => {
                        let diag = Diagnostic::error("E0002", "--depth 必须为 1、2 或 3", None);
                        emit_simple_error("graph", &diag, as_json);
                        return ExitCode::from(2);
                    }
                }
            }
            "--max-nodes" => {
                i += 1;
                let Some(val) = args.get(i) else {
                    let diag = Diagnostic::error("E0002", "--max-nodes 缺少正整数参数", None);
                    emit_simple_error("graph", &diag, as_json);
                    return ExitCode::from(2);
                };
                match val.parse::<usize>() {
                    Ok(n) if n >= 1 => max_nodes = Some(n),
                    _ => {
                        let diag = Diagnostic::error("E0002", "--max-nodes 必须为正整数", None);
                        emit_simple_error("graph", &diag, as_json);
                        return ExitCode::from(2);
                    }
                }
            }
            "--kind" => {
                i += 1;
                let Some(val) = args.get(i) else {
                    let diag = Diagnostic::error("E0002", "--kind 缺少节点类型参数", None);
                    emit_simple_error("graph", &diag, as_json);
                    return ExitCode::from(2);
                };
                for part in val.split(',').map(str::trim).filter(|s| !s.is_empty()) {
                    node_kinds.insert(part.to_owned());
                }
            }
            "--relation" => {
                i += 1;
                let Some(val) = args.get(i) else {
                    let diag = Diagnostic::error("E0002", "--relation 缺少边类型参数", None);
                    emit_simple_error("graph", &diag, as_json);
                    return ExitCode::from(2);
                };
                for part in val.split(',').map(str::trim).filter(|s| !s.is_empty()) {
                    edge_kinds.insert(part.to_owned());
                }
            }
            "--include-contains" => include_contains = true,
            "--backlinks" => {
                i += 1;
                let Some(val) = args.get(i) else {
                    let diag = Diagnostic::error("E0002", "--backlinks 缺少目标节点 ID", None);
                    emit_simple_error("graph", &diag, as_json);
                    return ExitCode::from(2);
                };
                backlinks_target = Some(val.clone());
            }
            "--json" => as_json = true,
            other => {
                let diag = Diagnostic::error("E0002", format!("graph 不支持参数：{other}"), None);
                emit_simple_error("graph", &diag, as_json);
                return ExitCode::from(2);
            }
        }
        i += 1;
    }

    let request = BuildRequest::simple(project_root, BuildMode::Check);
    let report = Compiler::run(&request, &HtmlBackend);
    if report.status == BuildStatus::Failed {
        emit_report("graph", &report, as_json);
        return if report.is_config_error {
            ExitCode::from(2)
        } else {
            ExitCode::from(1)
        };
    }

    let Some(resolved) = &report.resolved else {
        let diag = Diagnostic::error("E0003", "内部错误：缺少 ResolvedBook", None);
        emit_simple_error("graph", &diag, as_json);
        return ExitCode::from(1);
    };

    let selected_graph = if let Some(focus_id) = &focus {
        let limit = max_nodes.unwrap_or(resolved.graph.max_local_nodes);
        match query_local_graph(
            &resolved.graph,
            focus_id,
            depth,
            limit,
            (!node_kinds.is_empty()).then_some(&node_kinds),
            (!edge_kinds.is_empty()).then_some(&edge_kinds),
            include_contains,
        ) {
            Ok(g) => g,
            Err(diag) => {
                let code = if diag.code == "E0002" { 2 } else { 1 };
                emit_simple_error("graph", &diag, as_json);
                return ExitCode::from(code);
            }
        }
    } else {
        resolved.graph.clone()
    };

    let backlinks = if let Some(target) = &backlinks_target {
        match query_backlinks(&resolved.graph, target, include_contains) {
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
                "target": backlinks_target,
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
}

fn print_usage() {
    eprintln!(
        "Usage:\n  texel init [PATH] [--json]\n  texel trust <NOTEBOOK_REL_PATH> [--project PATH] [--json]\n  texel check [--project PATH] [--renderer katex|mathjax] [--execute] [--no-cache] [--json]\n  texel build [--project PATH] [--renderer katex|mathjax] [--execute] [--no-cache] [--json]\n  texel graph [--project PATH] [--focus ID] [--depth 1|2|3] [--max-nodes N] [--kind KIND] [--relation REL] [--include-contains] [--backlinks ID] [--json]\n  texel watch [--project PATH] [--debounce-ms MS] [--renderer katex|mathjax] [--no-cache] [--once] [--max-cycles N] [--json]\n  texel serve [--project PATH] [--host 127.0.0.1] [--port PORT] [--watch] [--renderer katex|mathjax] [--json]"
    );
}
