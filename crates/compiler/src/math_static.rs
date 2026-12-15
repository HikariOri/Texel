//! Build-time offline static math precompilation (`math.mode = "static"`).
//!
//! Invokes the local Node worker (`workers/math/render_math.mjs`) in a single batch per build,
//! caches validated fragments by content hash under `.texel/cache/math/`, sanitizes all SVG
//! outputs via `crate::assets::sanitize_svg`, and fails explicitly if Node or the worker is
//! unavailable (never silently downgrading to dynamic mode).

use crate::assets::sanitize_svg;
use crate::fs_safe::{
    ensure_safe_parent_dirs, is_symlink_or_reparse, resolve_no_symlink, sha256_hex,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::io::{Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, Instant};
use texel_core::tr;
use texel_core::*;

const MATH_CACHE_SCHEMA: u32 = 2;
const WORKER_TIMEOUT: Duration = Duration::from_secs(60);
static TMP_SEQ: AtomicU64 = AtomicU64::new(0);

#[derive(Serialize)]
struct WorkerRequest<'a> {
    font: MathFont,
    schema_version: u32,
    renderer: &'a str,
    strict: bool,
    macros: &'a BTreeMap<String, String>,
    items: Vec<WorkerItem<'a>>,
}

#[derive(Serialize)]
struct WorkerItem<'a> {
    key: &'a str,
    display: bool,
    tex: &'a str,
}

#[derive(Deserialize)]
struct WorkerResponse {
    schema_version: u32,
    results: BTreeMap<String, WorkerItemResult>,
}

#[derive(Deserialize)]
struct WorkerItemResult {
    ok: bool,
    #[serde(default)]
    html: Option<String>,
    #[serde(default)]
    error: Option<String>,
}

#[derive(Serialize, Deserialize)]
struct MathCacheEntry {
    schema_version: u32,
    cache_key: String,
    html: String,
}

struct MathOccurrence {
    display: bool,
    tex: String,
    span: SourceSpan,
}

/// Precompiles every unique math expression in `book` when `config.math.mode == MathMode::Static`.
pub fn precompile_book_math(
    project_root: &Path,
    book: &BookIr,
    config: &Config,
    no_cache: bool,
    cancel: Option<&AtomicBool>,
) -> Result<BTreeMap<String, String>, Vec<Diagnostic>> {
    let mut unique: BTreeMap<String, MathOccurrence> = BTreeMap::new();
    collect_book_math(book, &mut unique);
    if unique.is_empty() {
        return Ok(BTreeMap::new());
    }

    let macros_json = serde_json::to_string(&config.math.macros).unwrap_or_default();
    let mut out: BTreeMap<String, String> = BTreeMap::new();
    let mut missing: Vec<(&String, &MathOccurrence, String)> = Vec::new();

    for (key, occ) in &unique {
        let cache_key = compute_math_cache_key(
            &format!("{}:{:?}", config.math.renderer, config.math.font),
            config.math.strict,
            &macros_json,
            key,
        );
        if !no_cache && let Some(cached) = load_math_cache(project_root, &cache_key) {
            out.insert(key.clone(), cached);
        } else {
            missing.push((key, occ, cache_key));
        }
    }

    if missing.is_empty() {
        return Ok(out);
    }

    let Some(worker_path) = locate_math_worker(project_root) else {
        return Err(vec![Diagnostic::error(
            "E0002",
            tr!(
                "静态数学模式（math.mode = \"static\"）缺少本地公式 worker（workers/math/render_math.mjs）；请确认其存在或设置 TEXEL_MATH_WORKER，或改用 --math-mode dynamic",
                "Static math requires workers/math/render_math.mjs. Check the file, set TEXEL_MATH_WORKER or use --math-mode dynamic.",
                "静的数式には workers/math/render_math.mjs が必要です。ファイルを確認するか、TEXEL_MATH_WORKER を設定するか、--math-mode dynamic を使用してください"
            ),
            None,
        )]);
    };

    let req = WorkerRequest {
        font: config.math.font,
        schema_version: 1,
        renderer: &config.math.renderer,
        strict: config.math.strict,
        macros: &config.math.macros,
        items: missing
            .iter()
            .map(|(key, occ, _)| WorkerItem {
                key: key.as_str(),
                display: occ.display,
                tex: occ.tex.as_str(),
            })
            .collect(),
    };

    let resp = invoke_node_worker(&worker_path, &req, cancel).map_err(|d| vec![*d])?;
    if resp.schema_version != 1 {
        return Err(vec![Diagnostic::error(
            "E0501",
            tr!(
                "静态数学 worker 返回不支持的 schema_version",
                "Static math worker returned an unsupported schema_version",
                "静的数式ワーカーが未対応の schema_version を返しました"
            ),
            None,
        )]);
    }

    let mut diags: Vec<Diagnostic> = Vec::new();
    for (key, occ, cache_key) in missing {
        let Some(item_res) = resp.results.get(key) else {
            diags.push(Diagnostic::error(
                "E0501",
                tr!(
                    format,
                    "静态数学 worker 缺少公式渲染结果（{}）",
                    "Missing result from static math worker ({})",
                    "静的数式ワーカーの結果がありません（{}）",
                    config.math.renderer
                ),
                Some(occ.span.clone()),
            ));
            continue;
        };
        if !item_res.ok {
            let reason = item_res.error.as_deref().unwrap_or(tr!(
                "未知 TeX 渲染错误",
                "Unknown TeX rendering error",
                "不明な TeX 描画エラーです"
            ));
            diags.push(Diagnostic::error(
                "E0501",
                tr!(
                    format,
                    "静态数学渲染失败（{}）：{reason}",
                    "Static math rendering failed for {} ({reason})",
                    "静的数式 {} の描画に失敗しました（{reason}）",
                    config.math.renderer
                ),
                Some(occ.span.clone()),
            ));
            continue;
        }
        let Some(raw_html) = item_res.html.as_deref() else {
            diags.push(Diagnostic::error(
                "E0501",
                tr!(
                    format,
                    "静态数学 worker 返回空内容（{}）",
                    "Static math worker returned empty output ({})",
                    "静的数式ワーカーの出力が空です（{}）",
                    config.math.renderer
                ),
                Some(occ.span.clone()),
            ));
            continue;
        };

        let validated = match validate_fragment(&config.math.renderer, raw_html, &occ.span) {
            Ok(v) => v,
            Err(d) => {
                diags.push(*d);
                continue;
            }
        };

        if !no_cache {
            save_math_cache(project_root, &cache_key, &validated);
        }
        out.insert(key.clone(), validated);
    }

    if !diags.is_empty() {
        return Err(diags);
    }
    Ok(out)
}

fn validate_fragment(renderer: &str, raw: &str, span: &SourceSpan) -> DiagResult<String> {
    let trimmed = raw.trim();
    if renderer == "mathjax" {
        if !trimmed.starts_with("<svg") || !trimmed.ends_with("</svg>") {
            return Err(Box::new(Diagnostic::error(
                "E0501",
                tr!(
                    "MathJax 静态输出不是有效的独立 <svg> 片段",
                    "Static MathJax output is not a valid standalone <svg> fragment",
                    "MathJax の静的出力が有効な独立した <svg> 断片ではありません"
                ),
                Some(span.clone()),
            )));
        }
        sanitize_svg(trimmed, span)
    } else {
        let lower = trimmed.to_ascii_lowercase();
        if !trimmed.starts_with("<span")
            || lower.contains("<script")
            || lower.contains("javascript:")
            || lower.contains("onerror=")
            || lower.contains("onload=")
        {
            return Err(Box::new(Diagnostic::error(
                "E0501",
                tr!(
                    "KaTeX 静态输出未通过安全检查",
                    "Static KaTeX output failed the safety check",
                    "KaTeX の静的出力が安全性チェックに失敗しました"
                ),
                Some(span.clone()),
            )));
        }
        Ok(trimmed.to_owned())
    }
}

fn locate_math_worker(project_root: &Path) -> Option<PathBuf> {
    if let Ok(env_path) = std::env::var("TEXEL_MATH_WORKER") {
        let p = PathBuf::from(env_path);
        if p.is_file() {
            return Some(p);
        }
    }
    let mut candidates = vec![project_root.join("workers/math/render_math.mjs")];
    if let Ok(exe) = std::env::current_exe()
        && let Some(exe_dir) = exe.parent()
    {
        // Packaged archive layout: <pkg>/bin/texel + <pkg>/workers/math/render_math.mjs
        candidates.push(exe_dir.join("../workers/math/render_math.mjs"));
        // Cargo workspace layout: <repo>/target/debug/texel + <repo>/workers/math/render_math.mjs
        candidates.push(exe_dir.join("../../workers/math/render_math.mjs"));
    }
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.join("workers/math/render_math.mjs"));
    }
    candidates.into_iter().find(|p| p.is_file())
}

fn invoke_node_worker(
    worker_path: &Path,
    req: &WorkerRequest<'_>,
    cancel: Option<&AtomicBool>,
) -> DiagResult<WorkerResponse> {
    let node_bin = std::env::var("TEXEL_NODE_BIN").unwrap_or_else(|_| "node".to_owned());
    let payload = serde_json::to_vec(req).map_err(|_| {
        Box::new(Diagnostic::error(
            "E0003",
            tr!(
                "序列化静态数学 worker 请求失败",
                "Cannot serialize the static math worker request",
                "静的数式ワーカーへの要求をシリアライズできません"
            ),
            None,
        ))
    })?;

    let mut child = Command::new(&node_bin)
        .arg(worker_path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|_| {
            Box::new(Diagnostic::error(
                "E0002",
                tr!(
                    "静态数学模式（math.mode = \"static\"）需要可用的 Node.js 运行时；请安装 Node.js 或改用 --math-mode dynamic",
                    "Static math requires Node.js. Install Node.js or use --math-mode dynamic.",
                    "静的数式には Node.js が必要です。Node.js をインストールするか --math-mode dynamic を使用してください"
                ),
                None,
            ))
        })?;

    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(&payload);
    }

    let stdout_pipe = child.stdout.take();
    let stderr_pipe = child.stderr.take();
    let stdout_handle = std::thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(mut pipe) = stdout_pipe {
            let _ = pipe.read_to_end(&mut buf);
        }
        buf
    });
    let stderr_handle = std::thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(mut pipe) = stderr_pipe {
            let _ = pipe.read_to_end(&mut buf);
        }
        buf
    });

    let start = Instant::now();
    let status = loop {
        if cancel.is_some_and(|flag| flag.load(Ordering::Relaxed)) {
            let _ = child.kill();
            let _ = child.wait();
            return Err(Box::new(Diagnostic::error(
                "E0501",
                tr!(
                    "静态数学预编译已取消",
                    "Static math precompilation cancelled",
                    "静的数式の事前コンパイルを中止しました"
                ),
                None,
            )));
        }
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => {
                if start.elapsed() > WORKER_TIMEOUT {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(Box::new(Diagnostic::error(
                        "E0501",
                        tr!(
                            "静态数学 worker 执行超时（>60s）",
                            "Static math worker timed out after 60 seconds",
                            "静的数式ワーカーが 60 秒でタイムアウトしました"
                        ),
                        None,
                    )));
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            Err(_) => {
                let _ = child.kill();
                return Err(Box::new(Diagnostic::error(
                    "E0501",
                    tr!(
                        "等待静态数学 worker 进程失败",
                        "Cannot wait for the static math worker process",
                        "静的数式ワーカープロセスの終了を待機できません"
                    ),
                    None,
                )));
            }
        }
    };

    let stdout_bytes = stdout_handle.join().unwrap_or_default();
    let stderr_bytes = stderr_handle.join().unwrap_or_default();
    if !status.success() {
        let err_line = String::from_utf8_lossy(&stderr_bytes)
            .lines()
            .next()
            .unwrap_or("worker exited with non-zero status")
            .to_owned();
        return Err(Box::new(Diagnostic::error(
            "E0501",
            tr!(
                format,
                "静态数学 worker 执行失败（请确认已安装本地 mathjax/katex 依赖）：{err_line}",
                "Static math worker failed. Check the local mathjax/katex installation ({err_line})",
                "静的数式ワーカーが失敗しました。ローカルの mathjax/katex のインストールを確認してください（{err_line}）"
            ),
            None,
        )));
    }

    serde_json::from_slice::<WorkerResponse>(&stdout_bytes).map_err(|_| {
        Box::new(Diagnostic::error(
            "E0501",
            tr!(
                "解析静态数学 worker 输出 JSON 失败",
                "Cannot parse JSON from the static math worker",
                "静的数式ワーカーの JSON 出力を解析できません"
            ),
            None,
        ))
    })
}

fn compute_math_cache_key(renderer: &str, strict: bool, macros_json: &str, key: &str) -> String {
    let strict_flag = if strict { "1" } else { "0" };
    sha256_hex(
        format!(
            "math-static-v{MATH_CACHE_SCHEMA}\0{renderer}\0{strict_flag}\0{macros_json}\0{key}"
        )
        .as_bytes(),
    )
}

fn load_math_cache(project_root: &Path, cache_key: &str) -> Option<String> {
    let rel = format!(".texel/cache/math/{cache_key}.json");
    let path = resolve_no_symlink(project_root, &rel).ok()?;
    let meta = fs::symlink_metadata(&path).ok()?;
    if is_symlink_or_reparse(&meta) || !meta.is_file() {
        return None;
    }
    let bytes = fs::read(&path).ok()?;
    let entry: MathCacheEntry = serde_json::from_slice(&bytes).ok()?;
    if entry.schema_version != MATH_CACHE_SCHEMA || entry.cache_key != cache_key {
        return None;
    }
    Some(entry.html)
}

fn save_math_cache(project_root: &Path, cache_key: &str, html: &str) {
    let rel = format!(".texel/cache/math/{cache_key}.json");
    if ensure_safe_parent_dirs(project_root, &rel).is_err() {
        return;
    }
    let Ok(path) = resolve_no_symlink(project_root, &rel) else {
        return;
    };
    let entry = MathCacheEntry {
        schema_version: MATH_CACHE_SCHEMA,
        cache_key: cache_key.to_owned(),
        html: html.to_owned(),
    };
    if let Ok(bytes) = serde_json::to_vec(&entry) {
        let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let tmp = path.with_extension(format!("tmp.{}.{seq}", std::process::id()));
        if fs::write(&tmp, &bytes).is_ok() && fs::rename(&tmp, &path).is_err() {
            let _ = fs::remove_file(&path);
            let _ = fs::rename(&tmp, &path);
        }
    }
}

fn collect_book_math(book: &BookIr, out: &mut BTreeMap<String, MathOccurrence>) {
    for part in &book.parts {
        for chapter in &part.chapters {
            for section in &chapter.sections {
                collect_blocks(&section.blocks, out);
            }
        }
    }
}

fn collect_blocks(blocks: &[BlockIr], out: &mut BTreeMap<String, MathOccurrence>) {
    for block in blocks {
        match &block.value {
            BlockKind::Equation { tex } => {
                let normalized = tex.trim();
                let key = math_fragment_key(true, normalized);
                out.entry(key).or_insert_with(|| MathOccurrence {
                    display: true,
                    tex: normalized.to_owned(),
                    span: block.meta.span.clone(),
                });
            }
            BlockKind::Paragraph { children } | BlockKind::Heading { children, .. } => {
                collect_inlines(children, out);
            }
            BlockKind::Environment { body, .. } => collect_blocks(body, out),
            BlockKind::Figure { caption, .. } => collect_inlines(caption, out),
            BlockKind::FigureGroup {
                caption, figures, ..
            } => {
                collect_inlines(caption, out);
                for fig in figures {
                    collect_inlines(&fig.caption, out);
                }
            }
            BlockKind::Table {
                caption,
                header,
                rows,
                ..
            } => {
                collect_inlines(caption, out);
                for cell in header {
                    collect_inlines(cell, out);
                }
                for row in rows {
                    for cell in row {
                        collect_inlines(cell, out);
                    }
                }
            }
            BlockKind::List { items, .. } => {
                for item in items {
                    collect_blocks(item, out);
                }
            }
            BlockKind::Quote { children } | BlockKind::Footnote { children, .. } => {
                collect_blocks(children, out);
            }
            BlockKind::Callout {
                title, children, ..
            } => {
                collect_inlines(title, out);
                collect_blocks(children, out);
            }
            BlockKind::Code { .. }
            | BlockKind::Output { .. }
            | BlockKind::Bibliography
            | BlockKind::ThematicBreak => {}
        }
    }
}

fn collect_inlines(inlines: &[Inline], out: &mut BTreeMap<String, MathOccurrence>) {
    for inline in inlines {
        match &inline.value {
            InlineKind::Math { tex } => {
                let key = math_fragment_key(false, tex);
                out.entry(key).or_insert_with(|| MathOccurrence {
                    display: false,
                    tex: tex.clone(),
                    span: inline.span.clone(),
                });
            }
            InlineKind::Emphasis { children }
            | InlineKind::Strong { children }
            | InlineKind::Strike { children }
            | InlineKind::Link { children, .. }
            | InlineKind::Image { children, .. } => collect_inlines(children, out),
            InlineKind::Text { .. }
            | InlineKind::Code { .. }
            | InlineKind::Reference { .. }
            | InlineKind::Citation { .. }
            | InlineKind::FootnoteRef { .. }
            | InlineKind::TaskMarker { .. }
            | InlineKind::SoftBreak
            | InlineKind::HardBreak => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn static_validator_sanitizes_svg_and_blocks_evil_katex() {
        let span = SourceSpan::new("notes/a.md", 0, 5);
        let evil_svg = r#"<svg xmlns="http://www.w3.org/2000/svg" onload="alert(1)"><script>x</script><g/></svg>"#;
        let clean = validate_fragment("mathjax", evil_svg, &span).unwrap();
        assert!(!clean.contains("script"));
        assert!(!clean.contains("onload"));
        assert!(clean.starts_with("<svg"));

        assert!(validate_fragment("mathjax", "<div>not svg</div>", &span).is_err());
        assert!(
            validate_fragment(
                "katex",
                "<span class=\"katex\"><script>x</script></span>",
                &span
            )
            .is_err()
        );
        assert!(validate_fragment("katex", "<span class=\"katex\">ok</span>", &span).is_ok());
    }
}
