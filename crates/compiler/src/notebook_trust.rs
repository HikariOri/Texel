//! Project-local Notebook trust ledger (`.texel/trust.json`) and execution cache (`.texel/cache/`).
//! Trust records bind canonical project root hash + relative notebook path + executable code content hash.
//! Never writes private absolute host paths into persisted files.

use crate::fs_safe::{is_symlink_or_reparse, sha256_hex};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;
use texel_core::tr;
use texel_core::{DiagResult, Diagnostic};

static CACHE_TMP_SEQ: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WorkerOutput {
    pub output_type: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub data: Option<BTreeMap<String, String>>,
    #[serde(default)]
    pub ename: Option<String>,
    #[serde(default)]
    pub evalue: Option<String>,
    #[serde(default)]
    pub traceback: Option<Vec<String>>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WorkerCellOutputs {
    pub cell_id: String,
    pub outputs: Vec<WorkerOutput>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct TrustStore {
    schema_version: u32,
    root_hash: String,
    notebooks: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct CacheEntry {
    schema_version: u32,
    cells: Vec<WorkerCellOutputs>,
}

fn root_hash(canon_root: &Path) -> String {
    sha256_hex(canon_root.to_string_lossy().as_bytes())
}

fn safe_texel_dir(project_root: &Path, create: bool) -> DiagResult<PathBuf> {
    let dir = project_root.join(".texel");
    match fs::symlink_metadata(&dir) {
        Ok(meta) => {
            if is_symlink_or_reparse(&meta) || !meta.is_dir() {
                return Err(Box::new(Diagnostic::error(
                    "E0003",
                    tr!(
                        ".texel 目录为符号链接或非目录，拒绝访问",
                        "Cannot access .texel because it is a symbolic link or not a directory",
                        ".texel がシンボリックリンクまたはディレクトリ以外のため、アクセスできません"
                    ),
                    None,
                )));
            }
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            if create {
                match fs::create_dir(&dir) {
                    Ok(()) => {}
                    Err(ce) if ce.kind() == std::io::ErrorKind::AlreadyExists => {
                        let meta = fs::symlink_metadata(&dir).map_err(|_| {
                            Box::new(Diagnostic::error(
                                "E0003",
                                tr!(
                                    "无法检查 .texel 目录",
                                    "Cannot inspect the .texel directory",
                                    ".texel ディレクトリを確認できません"
                                ),
                                None,
                            ))
                        })?;
                        if is_symlink_or_reparse(&meta) || !meta.is_dir() {
                            return Err(Box::new(Diagnostic::error(
                                "E0003",
                                tr!(
                                    ".texel 目录为符号链接或非目录，拒绝访问",
                                    "Cannot access .texel because it is a symbolic link or not a directory",
                                    ".texel がシンボリックリンクまたはディレクトリ以外のため、アクセスできません"
                                ),
                                None,
                            )));
                        }
                    }
                    Err(_) => {
                        return Err(Box::new(Diagnostic::error(
                            "E0003",
                            tr!(
                                "无法创建 .texel 目录",
                                "Cannot create the .texel directory",
                                ".texel ディレクトリを作成できません"
                            ),
                            None,
                        )));
                    }
                }
            }
        }
        Err(_) => {
            return Err(Box::new(Diagnostic::error(
                "E0003",
                tr!(
                    "无法检查 .texel 目录",
                    "Cannot inspect the .texel directory",
                    ".texel ディレクトリを確認できません"
                ),
                None,
            )));
        }
    }
    Ok(dir)
}

pub fn is_trusted(
    project_root: &Path,
    canon_root: &Path,
    notebook_rel: &str,
    code_hash: &str,
) -> bool {
    let Ok(dir) = safe_texel_dir(project_root, false) else {
        return false;
    };
    let path = dir.join("trust.json");
    let Ok(meta) = fs::symlink_metadata(&path) else {
        return false;
    };
    if is_symlink_or_reparse(&meta) || !meta.is_file() {
        return false;
    }
    let Ok(bytes) = fs::read(&path) else {
        return false;
    };
    let Ok(store) = serde_json::from_slice::<TrustStore>(&bytes) else {
        return false;
    };
    if store.schema_version != 1 || store.root_hash != root_hash(canon_root) {
        return false;
    }
    store
        .notebooks
        .get(notebook_rel)
        .is_some_and(|stored| stored == code_hash)
}

pub fn record_trust(
    project_root: &Path,
    canon_root: &Path,
    notebook_rel: &str,
    code_hash: &str,
) -> DiagResult<()> {
    let dir = safe_texel_dir(project_root, true)?;
    let path = dir.join("trust.json");
    let rhash = root_hash(canon_root);
    let mut store = match fs::symlink_metadata(&path) {
        Ok(meta) => {
            if is_symlink_or_reparse(&meta) || !meta.is_file() {
                return Err(Box::new(Diagnostic::error(
                    "E0003",
                    tr!(
                        ".texel/trust.json 为符号链接或非普通文件",
                        ".texel/trust.json is a symbolic link or not a regular file",
                        ".texel/trust.json がシンボリックリンクまたは通常のファイル以外です"
                    ),
                    None,
                )));
            }
            fs::read(&path)
                .ok()
                .and_then(|b| serde_json::from_slice::<TrustStore>(&b).ok())
                .filter(|s| s.schema_version == 1 && s.root_hash == rhash)
                .unwrap_or_else(|| TrustStore {
                    schema_version: 1,
                    root_hash: rhash.clone(),
                    notebooks: BTreeMap::new(),
                })
        }
        Err(_) => TrustStore {
            schema_version: 1,
            root_hash: rhash,
            notebooks: BTreeMap::new(),
        },
    };
    store
        .notebooks
        .insert(notebook_rel.to_owned(), code_hash.to_owned());
    let mut json = serde_json::to_string_pretty(&store).map_err(|_| {
        Box::new(Diagnostic::error(
            "E0003",
            tr!(
                "序列化 .texel/trust.json 失败",
                "Cannot serialize .texel/trust.json",
                ".texel/trust.json をシリアライズできません"
            ),
            None,
        ))
    })?;
    json.push('\n');
    fs::write(&path, json.as_bytes()).map_err(|_| {
        Box::new(Diagnostic::error(
            "E0003",
            tr!(
                "写入 .texel/trust.json 失败",
                "Cannot write .texel/trust.json",
                ".texel/trust.json に書き込めません"
            ),
            None,
        ))
    })?;
    Ok(())
}

pub fn read_cache(project_root: &Path, cache_key: &str) -> Option<Vec<WorkerCellOutputs>> {
    let dir = safe_texel_dir(project_root, false).ok()?;
    let cache_dir = dir.join("cache");
    let cmeta = fs::symlink_metadata(&cache_dir).ok()?;
    if is_symlink_or_reparse(&cmeta) || !cmeta.is_dir() {
        return None;
    }
    let path = cache_dir.join(format!("nb-{cache_key}.json"));
    let meta = fs::symlink_metadata(&path).ok()?;
    if is_symlink_or_reparse(&meta) || !meta.is_file() {
        return None;
    }
    let bytes = fs::read(&path).ok()?;
    let entry: CacheEntry = serde_json::from_slice(&bytes).ok()?;
    if entry.schema_version != 1 {
        return None;
    }
    Some(entry.cells)
}

pub fn write_cache(project_root: &Path, cache_key: &str, cells: &[WorkerCellOutputs]) {
    let Ok(dir) = safe_texel_dir(project_root, true) else {
        return;
    };
    let cache_dir = dir.join("cache");
    match fs::symlink_metadata(&cache_dir) {
        Ok(meta) if !is_symlink_or_reparse(&meta) && meta.is_dir() => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => match fs::create_dir(&cache_dir) {
            Ok(()) => {}
            Err(ce) if ce.kind() == std::io::ErrorKind::AlreadyExists => {
                let Ok(meta) = fs::symlink_metadata(&cache_dir) else {
                    return;
                };
                if is_symlink_or_reparse(&meta) || !meta.is_dir() {
                    return;
                }
            }
            Err(_) => return,
        },
        _ => return,
    }
    let path = cache_dir.join(format!("nb-{cache_key}.json"));
    if let Ok(meta) = fs::symlink_metadata(&path)
        && (is_symlink_or_reparse(&meta) || !meta.is_file())
    {
        return;
    }
    let entry = CacheEntry {
        schema_version: 1,
        cells: cells.to_vec(),
    };
    if let Ok(mut json) = serde_json::to_string_pretty(&entry) {
        json.push('\n');
        let seq = CACHE_TMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let tmp = cache_dir.join(format!(".nb-{cache_key}.{}.{seq}.tmp", std::process::id()));
        if fs::write(&tmp, json.as_bytes()).is_err() {
            let _ = fs::remove_file(&tmp);
            return;
        }
        // Atomic replace with brief retry for Windows concurrent readers/writers.
        for attempt in 0..5u64 {
            match fs::rename(&tmp, &path) {
                Ok(()) => return,
                Err(_) => {
                    if path.exists() {
                        let _ = fs::remove_file(&path);
                    }
                    if fs::rename(&tmp, &path).is_ok() {
                        return;
                    }
                    std::thread::sleep(Duration::from_millis(10 * (attempt + 1)));
                }
            }
        }
        let _ = fs::remove_file(&tmp);
    }
}
