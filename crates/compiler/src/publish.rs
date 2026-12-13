//! Deterministic manifest generation, pre-publish link checks, and safe staging/backup publish.

use crate::fs_safe::{
    ensure_safe_parent_dirs, is_symlink_or_reparse, resolve_no_symlink, sha256_hex,
};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use texel_core::tr;
use texel_core::{
    Artifact, DiagResult, Diagnostic, Manifest, ManifestFile, validate_rel_posix_path,
};

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

fn pub_err(msg: impl Into<String>) -> Box<Diagnostic> {
    Box::new(Diagnostic::error("E0003", msg, None))
}

pub fn verify_artifacts(artifacts: &[Artifact]) -> DiagResult<()> {
    let mut paths: BTreeSet<&str> = BTreeSet::new();
    for art in artifacts {
        if let Err(reason) = validate_rel_posix_path(&art.path) {
            return Err(pub_err(tr!(
                format,
                "生成物路径非法（{}）：{reason}",
                "Invalid artifact path {} ({reason})",
                "生成物のパス {} が無効です（{reason}）",
                art.path
            )));
        }
        if art.path == "manifest.json" {
            return Err(pub_err(tr!(
                "manifest.json 由发布阶段独占生成，不允许提前写入",
                "Only the publication stage can write manifest.json",
                "manifest.json は公開処理でのみ書き込めます"
            )));
        }
        if !paths.insert(art.path.as_str()) {
            return Err(pub_err(tr!(
                format,
                "重复的生成物路径：{}",
                "Duplicate artifact path {}",
                "生成物のパス {} が重複しています",
                art.path
            )));
        }
    }

    for art in artifacts {
        if art.path.ends_with(".html") {
            let html = std::str::from_utf8(&art.bytes).map_err(|_| {
                pub_err(tr!(
                    format,
                    "HTML 输出非 UTF-8：{}",
                    "HTML output is not UTF-8 ({})",
                    "HTML 出力が UTF-8 ではありません（{}）",
                    art.path
                ))
            })?;
            for attr in ["href=\"", "src=\"", "poster=\""] {
                let mut rest = html;
                while let Some(idx) = rest.find(attr) {
                    rest = &rest[idx + attr.len()..];
                    let Some(end) = rest.find('"') else {
                        break;
                    };
                    let target = &rest[..end];
                    rest = &rest[end + 1..];
                    if is_external_or_fragment(target) {
                        continue;
                    }
                    let Some(resolved) = resolve_relative_posix(&art.path, target) else {
                        return Err(pub_err(tr!(
                            format,
                            "生成物 {} 包含越界相对链接：{target}",
                            "Artifact {} contains a relative link outside the output directory ({target})",
                            "生成物 {} に出力先の範囲外への相対リンクがあります（{target}）",
                            art.path
                        )));
                    };
                    if !paths.contains(resolved.as_str()) {
                        return Err(pub_err(tr!(
                            format,
                            "发布前检查失败：{} 引用的资源不存在：{resolved}",
                            "Preflight check failed. Resource referenced by {} is missing ({resolved})",
                            "公開前の検査に失敗しました。{} が参照するリソースがありません（{resolved}）",
                            art.path
                        )));
                    }
                }
            }
        }
    }
    Ok(())
}

fn is_external_or_fragment(target: &str) -> bool {
    target.is_empty()
        || target.starts_with('#')
        || target.starts_with("http://")
        || target.starts_with("https://")
        || target.starts_with("mailto:")
}

fn resolve_relative_posix(from_file: &str, target: &str) -> Option<String> {
    let clean = target.split(['#', '?']).next().unwrap_or("");
    if clean.is_empty() {
        return Some(from_file.to_owned());
    }
    if clean.starts_with('/') {
        return None;
    }
    let mut parts: Vec<&str> = from_file.split('/').collect();
    parts.pop(); // remove filename
    for seg in clean.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            other => parts.push(other),
        }
    }
    if parts.is_empty() {
        return None;
    }
    Some(parts.join("/"))
}

pub fn build_manifest(
    config_hash: String,
    artifacts: &[Artifact],
    page_ids: Vec<String>,
) -> Manifest {
    let mut files: Vec<ManifestFile> = artifacts
        .iter()
        .map(|a| ManifestFile {
            path: a.path.clone(),
            sha256: sha256_hex(&a.bytes),
        })
        .collect();
    files.sort_by(|a, b| a.path.cmp(&b.path));

    let mut gen_input = format!("schema_version=1\nconfig_hash={config_hash}\n");
    for f in &files {
        gen_input.push_str(&f.path);
        gen_input.push(':');
        gen_input.push_str(&f.sha256);
        gen_input.push('\n');
    }
    let generation = sha256_hex(gen_input.as_bytes());

    Manifest {
        schema_version: 1,
        config_hash,
        files,
        page_ids,
        generation,
    }
}

pub fn publish(
    project_root: &Path,
    output_rel: &str,
    artifacts: &[Artifact],
    manifest: &Manifest,
) -> DiagResult<()> {
    let output_dir = resolve_no_symlink(project_root, output_rel)?;
    let existing = match fs::symlink_metadata(&output_dir) {
        Ok(meta) => {
            if is_symlink_or_reparse(&meta) || !meta.is_dir() {
                return Err(pub_err(tr!(
                    "输出目标已存在但不是普通目录（或为符号链接），拒绝覆盖",
                    "Refusing to overwrite an output target that is a symbolic link or not a regular directory",
                    "出力先がシンボリックリンクまたは通常のディレクトリ以外のため、上書きを拒否しました"
                )));
            }
            verify_existing_output_managed(&output_dir)?;
            true
        }
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => false,
        Err(_) => {
            return Err(pub_err(tr!(
                "无法检查输出目录状态",
                "Cannot inspect output directory",
                "出力ディレクトリを確認できません"
            )));
        }
    };

    let parent = ensure_safe_parent_dirs(project_root, output_rel)?;
    let seq = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let pid = std::process::id();
    let staging_dir = parent.join(format!(".texel-staging-{pid}-{seq}"));
    let backup_dir = parent.join(format!(".texel-backup-{pid}-{seq}"));

    if staging_dir.exists() {
        let _ = fs::remove_dir_all(&staging_dir);
    }
    fs::create_dir(&staging_dir).map_err(|_| {
        pub_err(tr!(
            "创建发布 staging 目录失败",
            "Cannot create the staging directory",
            "公開用の一時ディレクトリを作成できません"
        ))
    })?;

    if let Err(diag) = write_staging(&staging_dir, artifacts, manifest) {
        let _ = fs::remove_dir_all(&staging_dir);
        return Err(diag);
    }

    if existing {
        if backup_dir.exists() {
            let _ = fs::remove_dir_all(&backup_dir);
        }
        if fs::rename(&output_dir, &backup_dir).is_err() {
            let _ = fs::remove_dir_all(&staging_dir);
            return Err(pub_err(tr!(
                "无法切换旧输出目录（可能被占用），已保留上次产物",
                "Cannot move the previous output directory. It may be in use. Previous output preserved.",
                "以前の出力ディレクトリを移動できません。使用中の可能性があります。前回の出力を保持しました"
            )));
        }
        if fs::rename(&staging_dir, &output_dir).is_err() {
            let _ = fs::rename(&backup_dir, &output_dir);
            let _ = fs::remove_dir_all(&staging_dir);
            return Err(pub_err(tr!(
                "发布新输出目录失败，已回滚至上次产物",
                "Cannot publish the new output directory. Restored previous output.",
                "新しい出力ディレクトリを公開できません。前回の出力を復元しました"
            )));
        }
        let _ = fs::remove_dir_all(&backup_dir);
    } else if fs::rename(&staging_dir, &output_dir).is_err() {
        let _ = fs::remove_dir_all(&staging_dir);
        return Err(pub_err(tr!(
            "移动发布目录失败",
            "Cannot move the publication directory",
            "公開ディレクトリを移動できません"
        )));
    }

    Ok(())
}

fn verify_existing_output_managed(output_dir: &Path) -> DiagResult<()> {
    let mut actual_files: BTreeMap<String, PathBuf> = BTreeMap::new();
    collect_files_no_symlink(output_dir, output_dir, &mut actual_files)?;
    if actual_files.is_empty() {
        return Ok(());
    }
    let Some(manifest_path) = actual_files.remove("manifest.json") else {
        return Err(pub_err(tr!(
            "输出目录非空且缺少 manifest.json，拒绝覆盖未知文件",
            "Nonempty output directory has no manifest.json. Refusing to overwrite unknown files.",
            "空でない出力ディレクトリに manifest.json がありません。未知のファイルの上書きを拒否しました"
        )));
    };
    let manifest_bytes = fs::read(&manifest_path).map_err(|_| {
        pub_err(tr!(
            "无法读取现有 manifest.json",
            "Cannot read the existing manifest.json",
            "既存の manifest.json を読み込めません"
        ))
    })?;
    let prev: Manifest = serde_json::from_slice(&manifest_bytes).map_err(|_| {
        pub_err(tr!(
            "现有 manifest.json 格式无效，拒绝覆盖输出目录",
            "Invalid existing manifest.json. Refusing to overwrite output.",
            "既存の manifest.json が無効なため、出力の上書きを拒否しました"
        ))
    })?;
    if prev.schema_version != 1 {
        return Err(pub_err(tr!(
            "现有 manifest.json 版本不兼容，拒绝覆盖输出目录",
            "Incompatible manifest.json version. Refusing to overwrite output.",
            "manifest.json のバージョンに互換性がないため、出力の上書きを拒否しました"
        )));
    }
    let mut expected: BTreeMap<String, String> = BTreeMap::new();
    for entry in prev.files {
        expected.insert(entry.path, entry.sha256);
    }
    if expected.len() != actual_files.len() {
        return Err(pub_err(tr!(
            "输出目录包含未知文件或缺失受管文件，拒绝覆盖",
            "Output contains unknown files or lacks managed files. Refusing to overwrite.",
            "出力先に未知のファイルがあるか、管理対象ファイルが不足しているため、上書きを拒否しました"
        )));
    }
    for (rel, path) in actual_files {
        let Some(expected_hash) = expected.get(&rel) else {
            return Err(pub_err(tr!(
                format,
                "输出目录包含未受 manifest 管理的文件：{rel}，拒绝覆盖",
                "Refusing to overwrite a file outside the manifest ({rel})",
                "マニフェストの管理対象外のファイル {rel} の上書きを拒否しました"
            )));
        };
        let bytes = fs::read(&path).map_err(|_| {
            pub_err(tr!(
                format,
                "无法校验现有输出文件：{rel}",
                "Cannot verify existing output file {rel}",
                "既存の出力ファイル {rel} を検証できません"
            ))
        })?;
        if sha256_hex(&bytes) != *expected_hash {
            return Err(pub_err(tr!(
                format,
                "输出文件已被外部修改：{rel}，拒绝覆盖",
                "Refusing to overwrite externally modified output file {rel}",
                "外部で変更された出力ファイル {rel} の上書きを拒否しました"
            )));
        }
    }
    Ok(())
}

fn collect_files_no_symlink(
    base: &Path,
    dir: &Path,
    out: &mut BTreeMap<String, PathBuf>,
) -> DiagResult<()> {
    let entries = fs::read_dir(dir).map_err(|_| {
        pub_err(tr!(
            "无法遍历输出目录",
            "Cannot traverse output directory",
            "出力ディレクトリを走査できません"
        ))
    })?;
    for entry in entries {
        let entry = entry.map_err(|_| {
            pub_err(tr!(
                "读取目录项失败",
                "Cannot read directory entry",
                "ディレクトリエントリを読み込めません"
            ))
        })?;
        let path = entry.path();
        let meta = fs::symlink_metadata(&path).map_err(|_| {
            pub_err(tr!(
                "无法读取输出项元数据",
                "Cannot read output entry metadata",
                "出力項目のメタデータを読み込めません"
            ))
        })?;
        if is_symlink_or_reparse(&meta) {
            return Err(pub_err(tr!(
                "输出目录内包含符号链接或重解析点，拒绝操作",
                "Operation refused because the output contains a symbolic link or reparse point",
                "出力先にシンボリックリンクまたは再解析ポイントがあるため、操作を拒否しました"
            )));
        }
        if meta.is_dir() {
            collect_files_no_symlink(base, &path, out)?;
        } else if meta.is_file() {
            let rel = path.strip_prefix(base).map_err(|_| {
                pub_err(tr!(
                    "无法计算输出相对路径",
                    "Cannot compute the relative output path",
                    "出力の相対パスを計算できません"
                ))
            })?;
            let rel_posix = rel
                .components()
                .map(|c| c.as_os_str().to_string_lossy().into_owned())
                .collect::<Vec<_>>()
                .join("/");
            out.insert(rel_posix, path);
        } else {
            return Err(pub_err(tr!(
                "输出目录包含不支持的特殊文件类型，拒绝覆盖",
                "Refusing to overwrite unsupported special files in the output directory",
                "出力ディレクトリに未対応の特殊ファイルがあるため、上書きを拒否しました"
            )));
        }
    }
    Ok(())
}

fn write_staging(
    staging_dir: &Path,
    artifacts: &[Artifact],
    manifest: &Manifest,
) -> DiagResult<()> {
    for art in artifacts {
        let target = staging_dir.join(art.path.replace('/', std::path::MAIN_SEPARATOR_STR));
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|_| {
                pub_err(tr!(
                    "创建 staging 子目录失败",
                    "Cannot create a staging subdirectory",
                    "公開用の一時サブディレクトリを作成できません"
                ))
            })?;
        }
        fs::write(&target, &art.bytes).map_err(|_| {
            pub_err(tr!(
                format,
                "写入生成物失败：{}",
                "Cannot write artifact {}",
                "生成物 {} を書き込めません",
                art.path
            ))
        })?;
    }
    let mut manifest_json = serde_json::to_string_pretty(manifest).map_err(|_| {
        pub_err(tr!(
            "序列化 manifest.json 失败",
            "Cannot serialize manifest.json",
            "manifest.json をシリアライズできません"
        ))
    })?;
    manifest_json.push('\n');
    fs::write(staging_dir.join("manifest.json"), manifest_json.as_bytes()).map_err(|_| {
        pub_err(tr!(
            "写入 manifest.json 失败",
            "Cannot write manifest.json",
            "manifest.json に書き込めません"
        ))
    })?;
    Ok(())
}
