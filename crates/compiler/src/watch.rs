//! Stdlib cross-platform debounced file watcher for incremental rebuilds (never auto-executes notebooks).

use crate::fs_safe::{is_symlink_or_reparse, sha256_hex};
use crate::{BuildMode, BuildReport, BuildRequest, Compiler};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};
use texel_core::{MathMode, OutputBackend};

/// Settings shared across the initial build and subsequent rebuilds.
#[derive(Clone)]
pub struct WatchOptions {
    /// Directory to monitor and compile.
    pub project_root: PathBuf,
    /// Quiet period after a change in milliseconds, with a minimum of 20.
    pub debounce_ms: u64,
    /// Math renderer override for each build.
    pub renderer_override: Option<String>,
    /// Math typesetting mode override.
    pub math_mode_override: Option<MathMode>,
    /// V2 work and output selection.
    pub selection: crate::BuildSelection,
    /// Reader theme override.
    pub theme_override: Option<String>,
    /// Bypass cache reuse on each build.
    pub no_cache: bool,
    /// Optional cycle limit including the initial build. Use `Some(1)` for one run.
    pub max_cycles: Option<usize>,
    /// Shared cancellation flag for the loop and builds.
    pub cancel: Option<Arc<AtomicBool>>,
}

/// Runs an initial build and then watches project sources for debounced incremental rebuilds.
/// Calls `on_report` with the one-based cycle and its result, including failures.
/// Each cycle uses `backend` and disables notebook execution. Returns the last
/// report when `options` requests cancellation or the cycle limit is reached.
pub fn run_watch<F>(
    options: &WatchOptions,
    backend: &dyn OutputBackend,
    mut on_report: F,
) -> BuildReport
where
    F: FnMut(usize, &BuildReport),
{
    let mut cycle = 1usize;
    let mut last_report = run_one(options, cycle, backend);
    on_report(cycle, &last_report);

    if options.max_cycles == Some(1) {
        return last_report;
    }

    let mut last_snap = snapshot_project(&options.project_root);
    let mut pending_change: Option<Instant> = None;
    let debounce = Duration::from_millis(options.debounce_ms.max(20));

    loop {
        if options
            .cancel
            .as_ref()
            .is_some_and(|c| c.load(Ordering::Relaxed))
        {
            break;
        }
        if let Some(max) = options.max_cycles
            && cycle >= max
        {
            break;
        }
        thread::sleep(Duration::from_millis(80));
        let snap = snapshot_project(&options.project_root);
        if snap != last_snap {
            last_snap = snap;
            pending_change = Some(Instant::now());
        }
        if let Some(since) = pending_change
            && since.elapsed() >= debounce
        {
            pending_change = None;
            cycle += 1;
            last_report = run_one(options, cycle, backend);
            on_report(cycle, &last_report);
            // Refresh snapshot after build in case cache/output touched anything outside ignored dirs.
            last_snap = snapshot_project(&options.project_root);
        }
    }

    last_report
}

fn run_one(options: &WatchOptions, cycle: usize, backend: &dyn OutputBackend) -> BuildReport {
    let req = BuildRequest {
        project_root: options.project_root.clone(),
        mode: BuildMode::Build,
        execute: false, // Watch never auto-executes notebooks (NOTEBOOK_SPEC).
        no_cache: options.no_cache,
        renderer_override: options.renderer_override.clone(),
        math_mode_override: options.math_mode_override,
        selection: options.selection.clone(),
        theme_override: options.theme_override.clone(),
        job_id: cycle as u64,
        generation: cycle as u64,
        cancel: options.cancel.clone(),
        progress: None,
    };
    Compiler::run(&req, backend)
}

fn snapshot_project(root: &Path) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let ignore_top = ["dist", ".texel", ".git", "target", "node_modules"];
    walk_snapshot(root, root, &ignore_top, &mut out);
    out
}

fn walk_snapshot(base: &Path, dir: &Path, ignore_top: &[&str], out: &mut BTreeMap<String, String>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if is_symlink_or_reparse(&meta) {
            continue;
        }
        let Ok(rel) = path.strip_prefix(base) else {
            continue;
        };
        let rel_posix = rel
            .components()
            .map(|c| c.as_os_str().to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join("/");
        if rel_posix.is_empty() {
            continue;
        }
        let first_seg = rel_posix.split('/').next().unwrap_or("");
        if ignore_top.contains(&first_seg) {
            continue;
        }
        if meta.is_dir() {
            walk_snapshot(base, &path, ignore_top, out);
        } else if meta.is_file()
            && let Ok(bytes) = fs::read(&path)
        {
            out.insert(rel_posix, sha256_hex(&bytes));
        }
    }
}
