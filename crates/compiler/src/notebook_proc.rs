//! Versioned JSON-line Python worker launcher with cross-platform process tree termination.
//! Lifecycle control (Windows Job Object / Unix descendant kill + process group) is NOT a sandbox.

use crate::notebook_trust::WorkerCellOutputs;
use serde::{Deserialize, Serialize};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use texel_core::tr;
use texel_core::{DiagResult, Diagnostic, NotebookConfig, SourceSpan};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EnvFingerprint {
    pub worker_version: String,
    pub python_version: String,
    pub executable_hash: String,
    pub kernel_name: String,
    pub kernel_spec_hash: String,
    pub packages_hash: String,
}

#[derive(Deserialize)]
struct WorkerDiag {
    code: String,
    message: String,
    cell_id: Option<String>,
}

#[derive(Deserialize)]
struct FingerprintResp {
    status: String,
    fingerprint: Option<EnvFingerprint>,
    #[serde(default)]
    diagnostics: Vec<WorkerDiag>,
}

#[derive(Deserialize)]
struct ExecuteResp {
    status: String,
    #[serde(default)]
    cells: Vec<WorkerCellOutputs>,
    #[serde(default)]
    diagnostics: Vec<WorkerDiag>,
}

pub fn query_fingerprint(project_root: &Path, cfg: &NotebookConfig) -> DiagResult<EnvFingerprint> {
    let req = serde_json::json!({
        "version": 1,
        "op": "fingerprint",
        "request_id": "fp-1",
        "kernel_name": cfg.kernel_name,
    });
    let line = run_worker_line(
        project_root,
        &cfg.python,
        &req.to_string(),
        30,
        "texel.toml",
    )?;
    let resp: FingerprintResp = serde_json::from_str(&line).map_err(|_| {
        Box::new(Diagnostic::error(
            "E0502",
            tr!(
                "Python worker 返回了无效的 fingerprint JSON 协议响应",
                "Invalid fingerprint JSON response from Python worker",
                "Python ワーカーの fingerprint JSON 応答が無効です"
            ),
            None,
        ))
    })?;
    if resp.status != "ok" {
        let msg = resp
            .diagnostics
            .first()
            .map(|d| d.message.clone())
            .unwrap_or_else(|| {
                tr!(
                    "获取 Python 环境指纹失败",
                    "Cannot obtain the Python environment fingerprint",
                    "Python 環境のフィンガープリントを取得できません"
                )
                .into()
            });
        return Err(Box::new(Diagnostic::error("E0502", msg, None)));
    }
    resp.fingerprint.ok_or_else(|| {
        Box::new(Diagnostic::error(
            "E0502",
            tr!(
                "Python worker 响应缺少 fingerprint 字段",
                "Python worker response is missing fingerprint",
                "Python ワーカーの応答に fingerprint がありません"
            ),
            None,
        ))
    })
}

pub fn execute_notebook(
    project_root: &Path,
    notebook_rel: &str,
    cfg: &NotebookConfig,
    eval_cells: &[bool],
) -> Result<Vec<WorkerCellOutputs>, Vec<Diagnostic>> {
    // The worker runs inside the project root, so a relative root would be applied twice.
    let absolute_root = std::path::absolute(project_root).unwrap_or_else(|_| project_root.into());
    let project_root = absolute_root.as_path();
    let cwd_rel = notebook_rel
        .rsplit_once('/')
        .map_or(".", |(parent, _)| parent);
    let req = serde_json::json!({
        "version": 1,
        "op": "execute",
        "request_id": "exec-1",
        "project_root": project_root.to_string_lossy(),
        "notebook": notebook_rel,
        "cwd": cwd_rel,
        "kernel_name": cfg.kernel_name,
        "timeout_sec": cfg.timeout_sec,
        "total_timeout_sec": cfg.total_timeout_sec,
        "eval_cells": eval_cells,
    });
    let line = run_worker_line(
        project_root,
        &cfg.python,
        &req.to_string(),
        cfg.total_timeout_sec,
        notebook_rel,
    )
    .map_err(|d| vec![*d])?;

    let resp: ExecuteResp = serde_json::from_str(&line).map_err(|_| {
        vec![Diagnostic::error(
            "E0502",
            tr!(
                "Python worker 返回了无效的 execute JSON 协议响应",
                "Invalid execute JSON response from Python worker",
                "Python ワーカーの execute JSON 応答が無効です"
            ),
            Some(SourceSpan::new(notebook_rel, 0, 0)),
        )]
    })?;
    if resp.status != "ok" {
        let mut diags: Vec<Diagnostic> = resp
            .diagnostics
            .into_iter()
            .map(|d| {
                let mut span = SourceSpan::new(notebook_rel, 0, 0);
                span.cell = d.cell_id;
                Diagnostic::error(&d.code, d.message, Some(span))
            })
            .collect();
        if diags.is_empty() {
            diags.push(Diagnostic::error(
                "E0502",
                tr!(
                    "Notebook 执行失败",
                    "Notebook execution failed",
                    "Notebook の実行に失敗しました"
                ),
                Some(SourceSpan::new(notebook_rel, 0, 0)),
            ));
        }
        return Err(diags);
    }
    Ok(resp.cells)
}

fn find_worker_pythonpath() -> Option<PathBuf> {
    if let Ok(env_dir) = std::env::var("TEXEL_WORKER_DIR") {
        let p = PathBuf::from(env_dir);
        if p.join("texel_worker").join("__main__.py").is_file() {
            return Some(p);
        }
    }
    let mut candidates = Vec::new();
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.join("workers").join("python"));
    }
    if let Ok(exe) = std::env::current_exe() {
        for ancestor in exe.ancestors().take(5) {
            candidates.push(ancestor.join("workers").join("python"));
        }
    }
    candidates
        .into_iter()
        .find(|p| p.join("texel_worker").join("__main__.py").is_file())
}

fn run_worker_line(
    project_root: &Path,
    python: &str,
    request_json: &str,
    total_timeout_sec: u64,
    source_for_diag: &str,
) -> DiagResult<String> {
    let mut cmd = Command::new(python);
    cmd.args(["-m", "texel_worker"])
        .env("TEXEL_WORKER_LANG", tr!("zh", "en", "ja"))
        .current_dir(project_root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .env("PYTHONIOENCODING", "utf-8");

    if let Some(worker_dir) = find_worker_pythonpath() {
        let mut paths = vec![worker_dir];
        if let Some(existing) = std::env::var_os("PYTHONPATH") {
            paths.extend(std::env::split_paths(&existing));
        }
        if let Ok(joined) = std::env::join_paths(paths) {
            cmd.env("PYTHONPATH", joined);
        }
    }

    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        // SAFETY: setsid is async-signal-safe and places the worker in its own session/group.
        unsafe {
            cmd.pre_exec(|| {
                if libc::setsid() == -1 {
                    return Err(std::io::Error::last_os_error());
                }
                Ok(())
            });
        }
    }

    let mut child = cmd.spawn().map_err(|_| {
        Box::new(Diagnostic::error(
            "E0502",
            tr!(
                format,
                "无法启动 Python worker（解释器：{python}）",
                "Cannot start Python worker with interpreter {python}",
                "インタープリター {python} で Python ワーカーを起動できません"
            ),
            Some(SourceSpan::new(source_for_diag, 0, 0)),
        ))
    })?;

    // Windows: attach worker to kill-on-close Job Object BEFORE sending executable request (ADR 0003).
    #[cfg(windows)]
    let job = match windows_job::Job::assign(&child) {
        Ok(j) => j,
        Err(_) => {
            let _ = child.kill();
            let _ = child.wait();
            return Err(Box::new(Diagnostic::error(
                "E0502",
                tr!(
                    "无法将 Python worker 归入 Windows Job Object，已拒绝执行",
                    "Cannot assign Python worker to a Windows Job Object. Execution refused.",
                    "Python ワーカーを Windows Job Object に登録できないため、実行を拒否しました"
                ),
                Some(SourceSpan::new(source_for_diag, 0, 0)),
            )));
        }
    };

    // Write single JSON request line and close stdin.
    if let Some(mut stdin) = child.stdin.take() {
        let mut payload = request_json.as_bytes().to_vec();
        payload.push(b'\n');
        let _ = stdin.write_all(&payload);
        let _ = stdin.flush();
    }

    let stdout_pipe = child.stdout.take();
    let stderr_pipe = child.stderr.take();
    let stdout_handle = std::thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(mut out) = stdout_pipe {
            let _ = out.read_to_end(&mut buf);
        }
        buf
    });
    let stderr_handle = std::thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(mut err) = stderr_pipe {
            let _ = err.read_to_end(&mut buf);
        }
        buf
    });

    let deadline = Instant::now() + Duration::from_secs(total_timeout_sec);
    let mut timed_out = false;
    loop {
        match child.try_wait() {
            Ok(Some(_status)) => break,
            Ok(None) => {
                if Instant::now() >= deadline {
                    timed_out = true;
                    break;
                }
                std::thread::sleep(Duration::from_millis(25));
            }
            Err(_) => {
                timed_out = true;
                break;
            }
        }
    }

    if timed_out {
        #[cfg(windows)]
        drop(job);
        #[cfg(unix)]
        unix_kill_tree(&mut child);
        let _ = child.wait();
        let _ = stdout_handle.join();
        let _ = stderr_handle.join();
        return Err(Box::new(Diagnostic::error(
            "E0502",
            tr!(
                format,
                "Notebook 执行超过总超时限制（{total_timeout_sec}s），已终止进程树并保留旧产物",
                "Notebook exceeded the total timeout of {total_timeout_sec}s. Stopped the process tree and kept previous output.",
                "Notebook が合計制限時間（{total_timeout_sec} 秒）を超えました。プロセスツリーを終了し、前回の出力を保持しました"
            ),
            Some(SourceSpan::new(source_for_diag, 0, 0)),
        )));
    }

    #[cfg(windows)]
    drop(job);

    let stdout_bytes = stdout_handle.join().unwrap_or_default();
    let stderr_bytes = stderr_handle.join().unwrap_or_default();
    let stdout_str = String::from_utf8_lossy(&stdout_bytes).trim().to_owned();
    if stdout_str.is_empty() {
        let err_tail = String::from_utf8_lossy(&stderr_bytes);
        let snippet: String = err_tail
            .chars()
            .rev()
            .take(300)
            .collect::<String>()
            .chars()
            .rev()
            .collect();
        return Err(Box::new(Diagnostic::error(
            "E0502",
            tr!(
                format,
                "Python worker 异常退出且无协议响应：{snippet}",
                "Python worker exited without a protocol response ({snippet})",
                "Python ワーカーがプロトコル応答なしで異常終了しました（{snippet}）"
            ),
            Some(SourceSpan::new(source_for_diag, 0, 0)),
        )));
    }
    // Take last non-empty JSON line in case of unexpected runtime banner.
    let line = stdout_str
        .lines()
        .rev()
        .find(|l| !l.trim().is_empty())
        .unwrap_or(&stdout_str)
        .to_owned();
    Ok(line)
}

#[cfg(windows)]
mod windows_job {
    use std::ffi::c_void;
    use std::os::windows::io::AsRawHandle;
    use std::process::Child;

    type Handle = *mut c_void;

    #[repr(C)]
    struct JobObjectBasicLimitInformation {
        per_process_user_time_limit: i64,
        per_job_user_time_limit: i64,
        limit_flags: u32,
        minimum_working_set_size: usize,
        maximum_working_set_size: usize,
        active_process_limit: u32,
        affinity: usize,
        priority_class: u32,
        scheduling_class: u32,
    }

    #[repr(C)]
    struct IoCounters {
        read_operation_count: u64,
        write_operation_count: u64,
        other_operation_count: u64,
        read_transfer_count: u64,
        write_transfer_count: u64,
        other_transfer_count: u64,
    }

    #[repr(C)]
    struct JobObjectExtendedLimitInformation {
        basic_limit_information: JobObjectBasicLimitInformation,
        io_info: IoCounters,
        process_memory_limit: usize,
        job_memory_limit: usize,
        peak_process_memory_used: usize,
        peak_job_memory_used: usize,
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn CreateJobObjectW(attrs: *const c_void, name: *const u16) -> Handle;
        fn SetInformationJobObject(
            job: Handle,
            info_class: u32,
            info: *const c_void,
            len: u32,
        ) -> i32;
        fn AssignProcessToJobObject(job: Handle, process: Handle) -> i32;
        fn CloseHandle(handle: Handle) -> i32;
    }

    pub struct Job(Handle);

    impl Job {
        pub fn assign(child: &Child) -> Result<Self, ()> {
            // SAFETY: Win32 Job Object creation and assignment for child process tree lifetime.
            unsafe {
                let handle = CreateJobObjectW(std::ptr::null(), std::ptr::null());
                if handle.is_null() {
                    return Err(());
                }
                let mut info: JobObjectExtendedLimitInformation = std::mem::zeroed();
                info.basic_limit_information.limit_flags = 0x2000; // JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
                let ok_set = SetInformationJobObject(
                    handle,
                    9, // JobObjectExtendedLimitInformation
                    (&info as *const JobObjectExtendedLimitInformation).cast::<c_void>(),
                    std::mem::size_of::<JobObjectExtendedLimitInformation>() as u32,
                );
                if ok_set == 0 {
                    CloseHandle(handle);
                    return Err(());
                }
                let ok_assign = AssignProcessToJobObject(handle, child.as_raw_handle());
                if ok_assign == 0 {
                    CloseHandle(handle);
                    return Err(());
                }
                Ok(Self(handle))
            }
        }
    }

    impl Drop for Job {
        fn drop(&mut self) {
            if !self.0.is_null() {
                // SAFETY: closes valid Win32 handle, triggering KILL_ON_JOB_CLOSE.
                unsafe {
                    CloseHandle(self.0);
                }
                self.0 = std::ptr::null_mut();
            }
        }
    }
}

#[cfg(unix)]
fn unix_kill_tree(child: &mut std::process::Child) {
    use std::collections::{BTreeMap, VecDeque};
    let root_pid = child.id() as i32;
    let mut children_map: BTreeMap<i32, Vec<i32>> = BTreeMap::new();
    if let Ok(entries) = std::fs::read_dir("/proc") {
        for entry in entries.flatten() {
            let Ok(pid) = entry.file_name().to_string_lossy().parse::<i32>() else {
                continue;
            };
            if let Ok(status) = std::fs::read_to_string(entry.path().join("status")) {
                for line in status.lines() {
                    if let Some(rest) = line.strip_prefix("PPid:") {
                        if let Ok(ppid) = rest.trim().parse::<i32>() {
                            children_map.entry(ppid).or_default().push(pid);
                        }
                        break;
                    }
                }
            }
        }
    }
    let mut descendants = Vec::new();
    let mut queue = VecDeque::new();
    queue.push_back(root_pid);
    while let Some(cur) = queue.pop_front() {
        if let Some(kids) = children_map.get(&cur) {
            for &kid in kids {
                descendants.push(kid);
                queue.push_back(kid);
            }
        }
    }
    // Kill discovered descendants first (handles kernels that create their own session),
    // then kill the worker's process group (ADR 0003).
    for pid in descendants.into_iter().rev() {
        // SAFETY: sending SIGKILL to discovered descendant PID on timeout.
        unsafe {
            libc::kill(pid, libc::SIGKILL);
        }
    }
    // SAFETY: sending SIGKILL to worker process group.
    unsafe {
        libc::kill(-root_pid, libc::SIGKILL);
    }
    let _ = child.kill();
}
