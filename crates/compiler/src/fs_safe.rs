//! Project-root confinement, symlink/reparse rejection, and SHA-256 helpers.

use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};
use texel_core::tr;
use texel_core::{DiagResult, Diagnostic, SourceSpan, validate_rel_posix_path};

/// Compute a lowercase hexadecimal SHA-256 digest of `bytes`.
pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let digest = hasher.finalize();
    let mut out = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

/// Check metadata obtained without following links for a symlink or Windows reparse point.
pub fn is_symlink_or_reparse(meta: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
        meta.file_type().is_symlink()
            || (meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT) != 0
    }
    #[cfg(not(windows))]
    {
        meta.file_type().is_symlink()
    }
}

/// Compare normalized POSIX paths for equality or ancestry on component boundaries.
/// The comparison is case-sensitive and does not touch the filesystem.
///
/// ```
/// use texel_compiler::fs_safe::paths_overlap;
/// assert!(paths_overlap("notes", "notes/intro.md"));
/// assert!(!paths_overlap("notes", "notes-old"));
/// ```
pub fn paths_overlap(a: &str, b: &str) -> bool {
    a == b || a.starts_with(&format!("{b}/")) || b.starts_with(&format!("{a}/"))
}

fn io_err(code: &str, msg: impl Into<String>, span: Option<SourceSpan>) -> Box<Diagnostic> {
    Box::new(Diagnostic::error(code, msg, span))
}

/// Return the canonical path of an existing project root.
///
/// # Errors
/// Returns `E0003` for an inaccessible root, file, symlink or reparse point.
pub fn check_root_dir(root: &Path) -> DiagResult<PathBuf> {
    let meta = fs::symlink_metadata(root).map_err(|_| {
        io_err(
            "E0003",
            tr!(
                "项目根目录不存在或无法访问",
                "Project root is missing or inaccessible",
                "プロジェクトルートが存在しないか、アクセスできません"
            ),
            None,
        )
    })?;
    if is_symlink_or_reparse(&meta) || !meta.is_dir() {
        return Err(io_err(
            "E0003",
            tr!(
                "项目根目录不能是符号链接、重解析点或普通文件",
                "Project root cannot be a symbolic link, reparse point or regular file",
                "プロジェクトルートにシンボリックリンク、再解析ポイント、通常のファイルは使用できません"
            ),
            None,
        ));
    }
    fs::canonicalize(root).map_err(|_| {
        io_err(
            "E0003",
            tr!(
                "无法规范化项目根目录路径",
                "Cannot resolve the project root",
                "プロジェクトルートを正規化できません"
            ),
            None,
        )
    })
}

/// Join `rel_posix` to a previously checked `root`, inspecting existing path
/// components. Missing components are allowed for future output paths.
///
/// # Errors
/// Returns `E0002` for invalid syntax or a detected case mismatch, and `E0003`
/// for links, reparse points or inaccessible metadata.
pub fn resolve_no_symlink(root: &Path, rel_posix: &str) -> DiagResult<PathBuf> {
    if let Err(reason) = validate_rel_posix_path(rel_posix) {
        return Err(io_err(
            "E0002",
            tr!(
                format,
                "路径非法：{reason}",
                "Invalid path ({reason})",
                "パスが無効です（{reason}）"
            ),
            Some(SourceSpan::new(rel_posix, 0, 0)),
        ));
    }
    let mut cur = root.to_path_buf();
    for seg in rel_posix.split('/') {
        // Verify exact casing against actual directory entries when parent exists (T23).
        if let Ok(entries) = fs::read_dir(&cur) {
            let mut exact = false;
            let mut case_mismatch = None;
            let seg_lower = seg.to_lowercase();
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().into_owned();
                if name == seg {
                    exact = true;
                    break;
                }
                if name.to_lowercase() == seg_lower {
                    case_mismatch = Some(name);
                }
            }
            if !exact && let Some(actual) = case_mismatch {
                return Err(io_err(
                    "E0002",
                    tr!(
                        format,
                        "路径大小写与磁盘实际文件不一致：配置为 {seg}，磁盘为 {actual}",
                        "Path case mismatch. Configured {seg}, found {actual} on disk.",
                        "パスの大文字と小文字が一致しません。設定は {seg}、ディスク上は {actual} です"
                    ),
                    Some(SourceSpan::new(rel_posix, 0, 0)),
                ));
            }
        }
        cur.push(seg);
        match fs::symlink_metadata(&cur) {
            Ok(meta) => {
                if is_symlink_or_reparse(&meta) {
                    return Err(io_err(
                        "E0003",
                        tr!(
                            format,
                            "拒绝访问符号链接或重解析点：{rel_posix}",
                            "Access to symbolic link or reparse point denied ({rel_posix})",
                            "シンボリックリンクまたは再解析ポイントへのアクセスを拒否しました（{rel_posix}）"
                        ),
                        Some(SourceSpan::new(rel_posix, 0, 0)),
                    ));
                }
            }
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
            Err(_) => {
                return Err(io_err(
                    "E0003",
                    tr!(
                        format,
                        "无法检查路径元数据：{rel_posix}",
                        "Cannot inspect path metadata ({rel_posix})",
                        "パスのメタデータを確認できません（{rel_posix}）"
                    ),
                    Some(SourceSpan::new(rel_posix, 0, 0)),
                ));
            }
        }
    }
    Ok(cur)
}

/// Read a regular file at `rel_posix` under `root`. Pass the result of
/// [`check_root_dir`] for that root as `canon_root`.
///
/// # Errors
/// Propagates [`resolve_no_symlink`] errors. Returns `E0003` if the file escapes
/// the canonical root, is not a regular file or cannot be read.
pub fn read_safe_bytes(root: &Path, canon_root: &Path, rel_posix: &str) -> DiagResult<Vec<u8>> {
    let path = resolve_no_symlink(root, rel_posix)?;
    let meta = fs::symlink_metadata(&path).map_err(|_| {
        io_err(
            "E0003",
            tr!(
                format,
                "无法读取文件：{rel_posix}",
                "Cannot open file {rel_posix}",
                "ファイル {rel_posix} を開けません"
            ),
            Some(SourceSpan::new(rel_posix, 0, 0)),
        )
    })?;
    if is_symlink_or_reparse(&meta) || !meta.is_file() {
        return Err(io_err(
            "E0003",
            tr!(
                format,
                "目标不是普通文件或包含符号链接：{rel_posix}",
                "Target is not a regular file or uses a symbolic link ({rel_posix})",
                "対象が通常のファイルでないか、シンボリックリンクを含みます（{rel_posix}）"
            ),
            Some(SourceSpan::new(rel_posix, 0, 0)),
        ));
    }
    let canon = fs::canonicalize(&path).map_err(|_| {
        io_err(
            "E0003",
            tr!(
                format,
                "无法规范化文件路径：{rel_posix}",
                "Cannot resolve file path {rel_posix}",
                "ファイルパス {rel_posix} を正規化できません"
            ),
            Some(SourceSpan::new(rel_posix, 0, 0)),
        )
    })?;
    if !canon.starts_with(canon_root) {
        return Err(io_err(
            "E0003",
            tr!(
                format,
                "路径越出项目根：{rel_posix}",
                "Path escapes the project root ({rel_posix})",
                "パスがプロジェクトの範囲外です（{rel_posix}）"
            ),
            Some(SourceSpan::new(rel_posix, 0, 0)),
        ));
    }
    fs::read(&path).map_err(|_| {
        io_err(
            "E0003",
            tr!(
                format,
                "读取文件失败：{rel_posix}",
                "Cannot read file {rel_posix}",
                "ファイル {rel_posix} を読み込めません"
            ),
            Some(SourceSpan::new(rel_posix, 0, 0)),
        )
    })
}

/// Read `rel_posix` as UTF-8, using `root` and its canonical path `canon_root`.
///
/// # Errors
/// Propagates [`read_safe_bytes`] errors and reports `E0003` on invalid UTF-8.
pub fn read_safe_utf8(root: &Path, canon_root: &Path, rel_posix: &str) -> DiagResult<String> {
    let bytes = read_safe_bytes(root, canon_root, rel_posix)?;
    String::from_utf8(bytes).map_err(|_| {
        io_err(
            "E0003",
            tr!(
                format,
                "文件不是合法 UTF-8：{rel_posix}",
                "File is not valid UTF-8 ({rel_posix})",
                "ファイルが有効な UTF-8 ではありません（{rel_posix}）"
            ),
            Some(SourceSpan::new(rel_posix, 0, 0)),
        )
    })
}

/// Create missing parent directories beneath a checked `root` and return
/// the parent of `rel_posix`. The last component is treated as a file name.
///
/// # Errors
/// Propagates [`resolve_no_symlink`] errors and reports `E0003` for unsafe or
/// unwritable parents.
pub fn ensure_safe_parent_dirs(root: &Path, rel_posix: &str) -> DiagResult<PathBuf> {
    let _ = resolve_no_symlink(root, rel_posix)?;
    let segments: Vec<&str> = rel_posix.split('/').collect();
    let mut cur = root.to_path_buf();
    for &seg in &segments[..segments.len().saturating_sub(1)] {
        cur.push(seg);
        match fs::symlink_metadata(&cur) {
            Ok(meta) => {
                if is_symlink_or_reparse(&meta) || !meta.is_dir() {
                    return Err(io_err(
                        "E0003",
                        tr!(
                            format,
                            "输出父路径不是普通目录或包含符号链接：{rel_posix}",
                            "Output parent is not a regular directory or uses a symbolic link ({rel_posix})",
                            "出力先の親が通常のディレクトリでないか、シンボリックリンクを含みます（{rel_posix}）"
                        ),
                        None,
                    ));
                }
            }
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                fs::create_dir(&cur).map_err(|_| {
                    io_err(
                        "E0003",
                        tr!(
                            format,
                            "创建输出父目录失败：{rel_posix}",
                            "Cannot create output parent directory {rel_posix}",
                            "出力先の親ディレクトリ {rel_posix} を作成できません"
                        ),
                        None,
                    )
                })?;
            }
            Err(_) => {
                return Err(io_err(
                    "E0003",
                    tr!(
                        format,
                        "检查输出父目录失败：{rel_posix}",
                        "Cannot inspect output parent directory {rel_posix}",
                        "出力先の親ディレクトリ {rel_posix} を確認できません"
                    ),
                    None,
                ));
            }
        }
    }
    Ok(cur)
}
