//! Discardable incremental AST parse cache and per-page render cache (T19).

use crate::fs_safe::{
    ensure_safe_parent_dirs, is_symlink_or_reparse, resolve_no_symlink, sha256_hex,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use texel_core::{Artifact, Config, ParseResult};

const PARSE_CACHE_SCHEMA: u32 = 3;
const RENDER_STATE_SCHEMA: u32 = 1;
static TMP_SEQ: AtomicU64 = AtomicU64::new(0);

#[derive(Serialize, Deserialize)]
struct ParseCacheEntry {
    schema_version: u32,
    key: String,
    result: ParseResult,
}

#[derive(Default, Serialize, Deserialize)]
struct RenderStateEntry {
    schema_version: u32,
    page_hashes: BTreeMap<String, String>,
    content_sha256: BTreeMap<String, String>,
}

pub fn compute_parse_cache_key(section_source: &str, source_text: &str, config: &Config) -> String {
    let envs_json = serde_json::to_string(&config.environments).unwrap_or_default();
    let src_hash = sha256_hex(source_text.as_bytes());
    let env_hash = sha256_hex(envs_json.as_bytes());
    sha256_hex(
        format!("parse-v{PARSE_CACHE_SCHEMA}\0{section_source}\0{src_hash}\0{env_hash}").as_bytes(),
    )
}

pub fn load_parse_cache(project_root: &Path, key: &str) -> Option<ParseResult> {
    let rel = format!(".texel/cache/parse-{key}.json");
    let path = resolve_no_symlink(project_root, &rel).ok()?;
    let meta = fs::symlink_metadata(&path).ok()?;
    if is_symlink_or_reparse(&meta) || !meta.is_file() {
        return None;
    }
    let bytes = fs::read(&path).ok()?;
    let entry: ParseCacheEntry = serde_json::from_slice(&bytes).ok()?;
    // Older entries may embed messages rendered under a different locale.
    if entry.schema_version != PARSE_CACHE_SCHEMA
        || entry.key != key
        || !entry.result.diagnostics.is_empty()
    {
        return None;
    }
    Some(entry.result)
}

pub fn save_parse_cache(project_root: &Path, key: &str, result: &ParseResult) {
    if !result.diagnostics.is_empty() {
        return;
    }
    let rel = format!(".texel/cache/parse-{key}.json");
    let Ok(_) = ensure_safe_parent_dirs(project_root, &rel) else {
        return;
    };
    let Ok(path) = resolve_no_symlink(project_root, &rel) else {
        return;
    };
    let entry = ParseCacheEntry {
        schema_version: PARSE_CACHE_SCHEMA,
        key: key.to_owned(),
        result: result.clone(),
    };
    if let Ok(bytes) = serde_json::to_vec(&entry) {
        let _ = write_atomic_cache_file(&path, &bytes);
    }
}

pub fn load_render_cache(
    project_root: &Path,
) -> (BTreeMap<String, String>, BTreeMap<String, Vec<u8>>) {
    let state_rel = ".texel/cache/render-state-v1.json";
    let Ok(state_path) = resolve_no_symlink(project_root, state_rel) else {
        return (BTreeMap::new(), BTreeMap::new());
    };
    let Ok(meta) = fs::symlink_metadata(&state_path) else {
        return (BTreeMap::new(), BTreeMap::new());
    };
    if is_symlink_or_reparse(&meta) || !meta.is_file() {
        return (BTreeMap::new(), BTreeMap::new());
    }
    let Ok(bytes) = fs::read(&state_path) else {
        return (BTreeMap::new(), BTreeMap::new());
    };
    let Ok(state) = serde_json::from_slice::<RenderStateEntry>(&bytes) else {
        return (BTreeMap::new(), BTreeMap::new());
    };
    if state.schema_version != RENDER_STATE_SCHEMA {
        return (BTreeMap::new(), BTreeMap::new());
    }

    let mut valid_hashes = BTreeMap::new();
    let mut cached_bytes = BTreeMap::new();
    for (page_path, page_hash) in state.page_hashes {
        let Some(expected_sha) = state.content_sha256.get(&page_path) else {
            continue;
        };
        let blob_rel = format!(".texel/cache/pages/{page_hash}.bin");
        let Ok(blob_path) = resolve_no_symlink(project_root, &blob_rel) else {
            continue;
        };
        let Ok(bmeta) = fs::symlink_metadata(&blob_path) else {
            continue;
        };
        if is_symlink_or_reparse(&bmeta) || !bmeta.is_file() {
            continue;
        }
        let Ok(blob) = fs::read(&blob_path) else {
            continue;
        };
        if sha256_hex(&blob) != *expected_sha {
            continue;
        }
        valid_hashes.insert(page_path.clone(), page_hash);
        cached_bytes.insert(page_path, blob);
    }
    (valid_hashes, cached_bytes)
}

pub fn save_render_cache(
    project_root: &Path,
    page_hashes: &BTreeMap<String, String>,
    artifacts: &[Artifact],
) {
    let artifacts_by_path: BTreeMap<&str, &[u8]> = artifacts
        .iter()
        .map(|a| (a.path.as_str(), a.bytes.as_slice()))
        .collect();
    let mut content_sha256 = BTreeMap::new();

    for (page_path, page_hash) in page_hashes {
        let Some(&bytes) = artifacts_by_path.get(page_path.as_str()) else {
            continue;
        };
        let blob_rel = format!(".texel/cache/pages/{page_hash}.bin");
        if ensure_safe_parent_dirs(project_root, &blob_rel).is_err() {
            return;
        }
        let Ok(blob_path) = resolve_no_symlink(project_root, &blob_rel) else {
            return;
        };
        if !blob_path.exists() && write_atomic_cache_file(&blob_path, bytes).is_err() {
            return;
        }
        content_sha256.insert(page_path.clone(), sha256_hex(bytes));
    }

    let state_rel = ".texel/cache/render-state-v1.json";
    if ensure_safe_parent_dirs(project_root, state_rel).is_err() {
        return;
    }
    let Ok(state_path) = resolve_no_symlink(project_root, state_rel) else {
        return;
    };
    let state = RenderStateEntry {
        schema_version: RENDER_STATE_SCHEMA,
        page_hashes: page_hashes.clone(),
        content_sha256,
    };
    if let Ok(bytes) = serde_json::to_vec_pretty(&state) {
        let _ = write_atomic_cache_file(&state_path, &bytes);
    }
}

fn write_atomic_cache_file(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let pid = std::process::id();
    let tmp = path.with_extension(format!("tmp-{pid}-{seq}"));
    fs::write(&tmp, bytes)?;
    if path.exists() {
        let _ = fs::remove_file(path);
    }
    fs::rename(&tmp, path).inspect_err(|_| {
        let _ = fs::remove_file(&tmp);
    })
}
