//! Project-local symbol history snapshot (`.texel/cache/symbol-history.json`) and
//! deterministic rename/removal detection for unresolved references (`ADR 0110`).
//!
//! Security & determinism invariants:
//! - Rejects symlinks / reparse points on `.texel`, `.texel/cache`, and `symbol-history.json`.
//! - Stores only canonical project-root SHA-256 hash and project-relative POSIX source paths
//!   (zero private absolute host paths).
//! - Corrupt or mismatched cache files are ignored gracefully without failing compilation.
//! - History comparison only enriches diagnostics and NEVER alters IR/graph/search artifacts.

use crate::fs_safe::{is_symlink_or_reparse, sha256_hex};
use crate::lower::plain_inline_text;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;
use texel_core::*;

const HISTORY_SCHEMA_VERSION: u32 = 1;
static HISTORY_TMP_SEQ: AtomicU64 = AtomicU64::new(0);

/// Persisted snapshot of all explicit-ID symbols from the last clean compilation.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SymbolHistorySnapshot {
    pub schema_version: u32,
    pub root_hash: String,
    /// Keyed by qualified symbol ID: `"<work_id>::<local_id>"`.
    pub symbols: BTreeMap<String, HistoricalSymbol>,
}

/// Deterministic fingerprint of a single addressable symbol.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct HistoricalSymbol {
    pub qualified_id: String,
    pub work_id: String,
    pub local_id: String,
    pub kind: String,
    pub source: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    pub content_hash: String,
    pub kind_ordinal: usize,
}

/// Result of comparing an unresolved reference target against the prior symbol snapshot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HistoryMatch {
    /// Target existed previously and uniquely matches a newly added symbol.
    Renamed {
        new_display_id: String,
        new_qualified_id: String,
        kind: String,
        source: String,
        new_span: Option<SourceSpan>,
    },
    /// Target existed previously and tied across multiple newly added symbols with equal content.
    AmbiguousRename {
        candidates: Vec<String>,
        previous_source: String,
    },
    /// Target existed previously and no newly added symbol matches it.
    Removed {
        previous_source: String,
        kind: String,
    },
    /// Target was not present in the previous snapshot.
    Unknown,
}

fn root_hash(canon_root: &Path) -> String {
    sha256_hex(canon_root.to_string_lossy().as_bytes())
}

/// Build a deterministic snapshot and span map from all staged works.
pub fn build_symbol_snapshot<'a, I>(
    canon_root: &Path,
    works: I,
) -> (SymbolHistorySnapshot, BTreeMap<String, SourceSpan>)
where
    I: IntoIterator<Item = (&'a str, &'a BookIr, &'a Config)>,
{
    let mut symbols: BTreeMap<String, HistoricalSymbol> = BTreeMap::new();
    let mut spans: BTreeMap<String, SourceSpan> = BTreeMap::new();
    let mut ordinals: BTreeMap<(String, String), usize> = BTreeMap::new();

    for (work_id, book, config) in works {
        let single_page = config
            .publication
            .as_ref()
            .is_some_and(|m| m.is_single_page());
        let has_pub = config.publication.is_some();

        for part in &book.parts {
            let skip_part =
                (single_page && part.id == POST_PART) || (has_pub && part.id == BODY_PART);
            if !skip_part {
                let ch_titles: String = part
                    .chapters
                    .iter()
                    .map(|c| normalize_ws(&c.title))
                    .collect::<Vec<_>>()
                    .join("|");
                let hash = sha256_hex(
                    format!("part:{}:{}", normalize_ws(&part.title), ch_titles).as_bytes(),
                );
                record_symbol(
                    &mut symbols,
                    &mut spans,
                    &mut ordinals,
                    work_id,
                    &part.id,
                    "part",
                    "",
                    Some(part.title.clone()),
                    hash,
                    None,
                );
            }
            for chapter in &part.chapters {
                let skip_ch = single_page
                    && (chapter.id == "ch-texel-post" || chapter.id == "ch-texel-about");
                if !skip_ch {
                    let sec_titles: String = chapter
                        .sections
                        .iter()
                        .map(|s| normalize_ws(&s.title))
                        .collect::<Vec<_>>()
                        .join("|");
                    let source = chapter
                        .sections
                        .first()
                        .and_then(|s| s.heading_span.as_ref())
                        .map(|sp| sp.source.as_str())
                        .unwrap_or("");
                    let hash = sha256_hex(
                        format!("chapter:{}:{}", normalize_ws(&chapter.title), sec_titles)
                            .as_bytes(),
                    );
                    record_symbol(
                        &mut symbols,
                        &mut spans,
                        &mut ordinals,
                        work_id,
                        &chapter.id,
                        "chapter",
                        source,
                        Some(chapter.title.clone()),
                        hash,
                        chapter
                            .sections
                            .first()
                            .and_then(|s| s.heading_span.clone()),
                    );
                }
                for section in &chapter.sections {
                    if !section.is_intro() {
                        let source = section
                            .heading_span
                            .as_ref()
                            .map(|sp| sp.source.as_str())
                            .unwrap_or("");
                        let body_fp = fingerprint_blocks(&section.blocks);
                        let hash = sha256_hex(
                            format!("section:{}:{}", normalize_ws(&section.title), body_fp)
                                .as_bytes(),
                        );
                        record_symbol(
                            &mut symbols,
                            &mut spans,
                            &mut ordinals,
                            work_id,
                            &section.id,
                            "section",
                            source,
                            Some(section.title.clone()),
                            hash,
                            section.heading_span.clone(),
                        );
                    }
                    collect_block_history(
                        work_id,
                        &section.blocks,
                        &mut symbols,
                        &mut spans,
                        &mut ordinals,
                    );
                }
            }
        }
    }

    (
        SymbolHistorySnapshot {
            schema_version: HISTORY_SCHEMA_VERSION,
            root_hash: root_hash(canon_root),
            symbols,
        },
        spans,
    )
}

#[allow(clippy::too_many_arguments)]
fn record_symbol(
    symbols: &mut BTreeMap<String, HistoricalSymbol>,
    spans: &mut BTreeMap<String, SourceSpan>,
    ordinals: &mut BTreeMap<(String, String), usize>,
    work_id: &str,
    local_id: &str,
    kind: &str,
    source: &str,
    title: Option<String>,
    content_hash: String,
    span: Option<SourceSpan>,
) {
    let qualified_id = format!("{work_id}::{local_id}");
    if symbols.contains_key(&qualified_id) {
        return;
    }
    let ord_entry = ordinals
        .entry((source.to_owned(), kind.to_owned()))
        .or_insert(0);
    let kind_ordinal = *ord_entry;
    *ord_entry += 1;
    let norm_title = title.map(|t| t.trim().to_owned()).filter(|t| !t.is_empty());
    symbols.insert(
        qualified_id.clone(),
        HistoricalSymbol {
            qualified_id: qualified_id.clone(),
            work_id: work_id.to_owned(),
            local_id: local_id.to_owned(),
            kind: kind.to_owned(),
            source: source.to_owned(),
            title: norm_title,
            content_hash,
            kind_ordinal,
        },
    );
    if let Some(sp) = span {
        spans.insert(qualified_id, sp);
    }
}

fn collect_block_history(
    work_id: &str,
    blocks: &[BlockIr],
    symbols: &mut BTreeMap<String, HistoricalSymbol>,
    spans: &mut BTreeMap<String, SourceSpan>,
    ordinals: &mut BTreeMap<(String, String), usize>,
) {
    for block in blocks {
        if let Some(id) = &block.meta.id {
            let (kind, title, fp) = match &block.value {
                BlockKind::Heading { level, children } => {
                    let t = plain_inline_text(children);
                    (
                        "heading".to_owned(),
                        Some(t.clone()),
                        format!("heading:{level}:{}", normalize_ws(&t)),
                    )
                }
                BlockKind::Environment { env, body, .. } => (
                    env.clone(),
                    block.meta.title.clone(),
                    format!(
                        "env:{env}:{}:{}",
                        normalize_ws(block.meta.title.as_deref().unwrap_or("")),
                        fingerprint_blocks(body)
                    ),
                ),
                BlockKind::Equation { tex, .. } => (
                    "equation".to_owned(),
                    block.meta.title.clone(),
                    format!("equation:{}", normalize_ws(tex)),
                ),
                BlockKind::Table {
                    caption,
                    header,
                    rows,
                    ..
                } => {
                    let mut parts = vec![normalize_ws(&plain_inline_text(caption))];
                    for cell in header {
                        parts.push(normalize_ws(&plain_inline_text(cell)));
                    }
                    for row in rows {
                        for cell in row {
                            parts.push(normalize_ws(&plain_inline_text(cell)));
                        }
                    }
                    (
                        "table".to_owned(),
                        block.meta.title.clone(),
                        format!("table:{}", parts.join("|")),
                    )
                }
                BlockKind::Figure {
                    asset,
                    alt,
                    caption,
                    embed,
                    ..
                } => (
                    Embed::counter_kind(embed.as_ref()).to_owned(),
                    block.meta.title.clone(),
                    format!(
                        "figure:{}:{}:{}",
                        asset,
                        normalize_ws(alt),
                        normalize_ws(&plain_inline_text(caption))
                    ),
                ),
                BlockKind::FigureGroup {
                    caption, figures, ..
                } => {
                    let sub_fp: Vec<String> = figures
                        .iter()
                        .map(|f| {
                            format!(
                                "{}:{}",
                                f.asset,
                                normalize_ws(&plain_inline_text(&f.caption))
                            )
                        })
                        .collect();
                    (
                        "figure-group".to_owned(),
                        block.meta.title.clone(),
                        format!(
                            "figure-group:{}:{}",
                            normalize_ws(&plain_inline_text(caption)),
                            sub_fp.join("|")
                        ),
                    )
                }
                BlockKind::Callout {
                    callout_kind,
                    title,
                    children,
                    ..
                } => (
                    "callout".to_owned(),
                    block.meta.title.clone(),
                    format!(
                        "callout:{callout_kind:?}:{}:{}",
                        normalize_ws(&plain_inline_text(title)),
                        fingerprint_blocks(children)
                    ),
                ),
                BlockKind::Tabs { items, .. } => {
                    let tab_fp: Vec<String> = items
                        .iter()
                        .map(|t| {
                            format!(
                                "{}:{}",
                                normalize_ws(&plain_inline_text(&t.title)),
                                fingerprint_blocks(&t.children)
                            )
                        })
                        .collect();
                    (
                        "tabs".to_owned(),
                        block.meta.title.clone(),
                        format!("tabs:{}", tab_fp.join("|")),
                    )
                }
                _ => (
                    "block".to_owned(),
                    block.meta.title.clone(),
                    format!("block:{}", fingerprint_block_value(&block.value)),
                ),
            };
            record_symbol(
                symbols,
                spans,
                ordinals,
                work_id,
                id,
                &kind,
                &block.meta.span.source,
                title,
                sha256_hex(fp.as_bytes()),
                Some(block.meta.span.clone()),
            );
        }

        match &block.value {
            BlockKind::Environment { body, .. } => {
                collect_block_history(work_id, body, symbols, spans, ordinals);
            }
            BlockKind::FigureGroup { figures, .. } => {
                for fig in figures {
                    if let Some(id) = &fig.meta.id {
                        let fp = format!(
                            "figure:{}:{}:{}",
                            fig.asset,
                            normalize_ws(&fig.alt),
                            normalize_ws(&plain_inline_text(&fig.caption))
                        );
                        record_symbol(
                            symbols,
                            spans,
                            ordinals,
                            work_id,
                            id,
                            "figure",
                            &fig.meta.span.source,
                            fig.meta.title.clone(),
                            sha256_hex(fp.as_bytes()),
                            Some(fig.meta.span.clone()),
                        );
                    }
                }
            }
            BlockKind::List { items, .. } => {
                for item in items {
                    collect_block_history(work_id, item, symbols, spans, ordinals);
                }
            }
            BlockKind::Quote { children }
            | BlockKind::Footnote { children, .. }
            | BlockKind::Callout { children, .. } => {
                collect_block_history(work_id, children, symbols, spans, ordinals);
            }
            BlockKind::Tabs { items, .. } => {
                for tab in items {
                    collect_block_history(work_id, &tab.children, symbols, spans, ordinals);
                }
            }
            BlockKind::Paragraph { .. }
            | BlockKind::Heading { .. }
            | BlockKind::Equation { .. }
            | BlockKind::Figure { .. }
            | BlockKind::Code { .. }
            | BlockKind::Output { .. }
            | BlockKind::Table { .. }
            | BlockKind::Bibliography
            | BlockKind::ThematicBreak => {}
        }
    }
}

fn fingerprint_blocks(blocks: &[BlockIr]) -> String {
    blocks
        .iter()
        .map(|b| fingerprint_block_value(&b.value))
        .collect::<Vec<_>>()
        .join("\n")
}

fn fingerprint_block_value(val: &BlockKind) -> String {
    match val {
        BlockKind::Paragraph { children } => format!("p:{}", fingerprint_inlines(children)),
        BlockKind::Heading { level, children } => {
            format!("h{level}:{}", fingerprint_inlines(children))
        }
        BlockKind::Equation { tex, .. } => format!("eq:{}", normalize_ws(tex)),
        BlockKind::Code { language, text } => {
            format!("code:{language}:{}", normalize_ws(text))
        }
        BlockKind::Environment { env, body, .. } => {
            format!("env:{env}:{}", fingerprint_blocks(body))
        }
        BlockKind::List { start, items } => {
            let body: Vec<String> = items.iter().map(|i| fingerprint_blocks(i)).collect();
            format!("list:{}:{};", start.is_some(), body.join(";"))
        }
        BlockKind::Quote { children } => format!("quote:{}", fingerprint_blocks(children)),
        BlockKind::Callout {
            callout_kind,
            title,
            children,
            ..
        } => format!(
            "callout:{callout_kind:?}:{}:{}",
            fingerprint_inlines(title),
            fingerprint_blocks(children)
        ),
        BlockKind::Table {
            caption,
            header,
            rows,
            ..
        } => {
            let mut out = vec![fingerprint_inlines(caption)];
            for c in header {
                out.push(fingerprint_inlines(c));
            }
            for r in rows {
                for c in r {
                    out.push(fingerprint_inlines(c));
                }
            }
            format!("tbl:{}", out.join("|"))
        }
        BlockKind::Figure {
            asset,
            alt,
            caption,
            ..
        } => format!(
            "fig:{}:{}:{}",
            asset,
            normalize_ws(alt),
            fingerprint_inlines(caption)
        ),
        BlockKind::FigureGroup {
            caption, figures, ..
        } => {
            let subs: Vec<String> = figures
                .iter()
                .map(|f| format!("{}:{}", f.asset, fingerprint_inlines(&f.caption)))
                .collect();
            format!("fg:{}:{}", fingerprint_inlines(caption), subs.join("|"))
        }
        BlockKind::Tabs { items, .. } => {
            let subs: Vec<String> = items
                .iter()
                .map(|t| {
                    format!(
                        "{}:{}",
                        fingerprint_inlines(&t.title),
                        fingerprint_blocks(&t.children)
                    )
                })
                .collect();
            format!("tabs:{}", subs.join("|"))
        }
        BlockKind::Footnote { name, children } => {
            format!("fn:{name}:{}", fingerprint_blocks(children))
        }
        BlockKind::Output { stream, text } => {
            format!("out:{stream:?}:{}", normalize_ws(text))
        }
        BlockKind::Bibliography => "bib".into(),
        BlockKind::ThematicBreak => "hr".into(),
    }
}

fn fingerprint_inlines(inlines: &[Inline]) -> String {
    let mut out = String::new();
    for inline in inlines {
        match &inline.value {
            InlineKind::Text { text } | InlineKind::Markup { text } => {
                out.push_str(&normalize_ws(text));
                out.push(' ');
            }
            InlineKind::Code { text } => {
                out.push('`');
                out.push_str(&normalize_ws(text));
                out.push_str("` ");
            }
            InlineKind::Math { tex } => {
                out.push('$');
                out.push_str(&normalize_ws(tex));
                out.push_str("$ ");
            }
            InlineKind::Emphasis { children }
            | InlineKind::Strong { children }
            | InlineKind::Strike { children }
            | InlineKind::Link { children, .. } => {
                out.push_str(&fingerprint_inlines(children));
            }
            InlineKind::Reference { raw } => {
                out.push_str("@ref(");
                out.push_str(raw.trim());
                out.push_str(") ");
            }
            InlineKind::Citation { raw } => {
                out.push_str("@cite(");
                out.push_str(raw.trim());
                out.push_str(") ");
            }
            InlineKind::Image { destination, .. } => {
                out.push_str("img:");
                out.push_str(destination);
                out.push(' ');
            }
            InlineKind::FootnoteRef { name } => {
                out.push_str("[^");
                out.push_str(name);
                out.push_str("] ");
            }
            InlineKind::TaskMarker { .. } | InlineKind::SoftBreak | InlineKind::HardBreak => {}
        }
    }
    normalize_ws(&out)
}

fn normalize_ws(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_ws = false;
    for ch in s.chars() {
        if ch.is_whitespace() {
            if !in_ws && !out.is_empty() {
                out.push(' ');
            }
            in_ws = true;
        } else {
            out.push(ch);
            in_ws = false;
        }
    }
    if out.ends_with(' ') {
        out.pop();
    }
    out
}

/// Match an unresolved reference target against previous and current symbol snapshots.
pub fn match_missing_target(
    current_work_id: &str,
    raw_target: &str,
    prev: &SymbolHistorySnapshot,
    curr: &SymbolHistorySnapshot,
    curr_spans: &BTreeMap<String, SourceSpan>,
) -> HistoryMatch {
    let has_qualifier = raw_target.contains("::");
    let old_qualified = if has_qualifier {
        raw_target.to_owned()
    } else {
        format!("{current_work_id}::{raw_target}")
    };
    let Some(old_sym) = prev.symbols.get(&old_qualified) else {
        return HistoryMatch::Unknown;
    };

    let added: Vec<&HistoricalSymbol> = curr
        .symbols
        .values()
        .filter(|s| !prev.symbols.contains_key(&s.qualified_id))
        .collect();

    let display_id = |cand: &HistoricalSymbol| -> String {
        if !has_qualifier && cand.work_id == current_work_id {
            cand.local_id.clone()
        } else {
            cand.qualified_id.clone()
        }
    };

    let make_renamed = |cand: &HistoricalSymbol| HistoryMatch::Renamed {
        new_display_id: display_id(cand),
        new_qualified_id: cand.qualified_id.clone(),
        kind: cand.kind.clone(),
        source: cand.source.clone(),
        new_span: curr_spans.get(&cand.qualified_id).cloned(),
    };

    // Tier 1: exact content hash + same work + same kind
    let tier1: Vec<&HistoricalSymbol> = added
        .iter()
        .copied()
        .filter(|c| {
            c.work_id == old_sym.work_id
                && c.kind == old_sym.kind
                && c.content_hash == old_sym.content_hash
        })
        .collect();
    if let Some(m) = disambiguate_exact(&tier1, old_sym, &display_id, &make_renamed) {
        return m;
    }

    // Tier 2: exact content hash + same kind across works
    let tier2: Vec<&HistoricalSymbol> = added
        .iter()
        .copied()
        .filter(|c| c.kind == old_sym.kind && c.content_hash == old_sym.content_hash)
        .collect();
    if let Some(m) = disambiguate_exact(&tier2, old_sym, &display_id, &make_renamed) {
        return m;
    }

    // Tier 3: same source + same kind + matching non-empty title
    if let Some(old_title) = &old_sym.title
        && !old_sym.source.is_empty()
    {
        let tier3: Vec<&HistoricalSymbol> = added
            .iter()
            .copied()
            .filter(|c| {
                c.source == old_sym.source
                    && c.kind == old_sym.kind
                    && c.title.as_deref() == Some(old_title.as_str())
            })
            .collect();
        if tier3.len() == 1 {
            return make_renamed(tier3[0]);
        }
    }

    // Tier 4: unique added symbol with same source + same kind + same ordinal
    if !old_sym.source.is_empty() {
        let tier4: Vec<&HistoricalSymbol> = added
            .iter()
            .copied()
            .filter(|c| {
                c.source == old_sym.source
                    && c.kind == old_sym.kind
                    && c.kind_ordinal == old_sym.kind_ordinal
            })
            .collect();
        if tier4.len() == 1 {
            return make_renamed(tier4[0]);
        }
    }

    HistoryMatch::Removed {
        previous_source: old_sym.source.clone(),
        kind: old_sym.kind.clone(),
    }
}

fn disambiguate_exact(
    matches: &[&HistoricalSymbol],
    old_sym: &HistoricalSymbol,
    display_id: &impl Fn(&HistoricalSymbol) -> String,
    make_renamed: &impl Fn(&HistoricalSymbol) -> HistoryMatch,
) -> Option<HistoryMatch> {
    if matches.is_empty() {
        return None;
    }
    if matches.len() == 1 {
        return Some(make_renamed(matches[0]));
    }
    let same_src: Vec<&HistoricalSymbol> = matches
        .iter()
        .copied()
        .filter(|c| !old_sym.source.is_empty() && c.source == old_sym.source)
        .collect();
    if same_src.len() == 1 {
        return Some(make_renamed(same_src[0]));
    }
    let same_ord: Vec<&HistoricalSymbol> = same_src
        .iter()
        .copied()
        .filter(|c| c.kind_ordinal == old_sym.kind_ordinal)
        .collect();
    if same_ord.len() == 1 {
        return Some(make_renamed(same_ord[0]));
    }
    let mut candidates: Vec<String> = matches.iter().map(|c| display_id(c)).collect();
    candidates.sort();
    candidates.dedup();
    Some(HistoryMatch::AmbiguousRename {
        candidates,
        previous_source: old_sym.source.clone(),
    })
}

fn safe_dir(path: &Path, create: bool) -> Result<Option<PathBuf>, String> {
    match fs::symlink_metadata(path) {
        Ok(meta) => {
            if is_symlink_or_reparse(&meta) || !meta.is_dir() {
                return Err(format!(
                    "Refusing symlink or non-directory cache path: {}",
                    path.file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or(".texel")
                ));
            }
            Ok(Some(path.to_path_buf()))
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            if !create {
                return Ok(None);
            }
            match fs::create_dir(path) {
                Ok(()) => Ok(Some(path.to_path_buf())),
                Err(ce) if ce.kind() == std::io::ErrorKind::AlreadyExists => {
                    let meta =
                        fs::symlink_metadata(path).map_err(|_| "Cannot inspect cache dir")?;
                    if is_symlink_or_reparse(&meta) || !meta.is_dir() {
                        return Err("Refusing symlink or non-directory cache path".into());
                    }
                    Ok(Some(path.to_path_buf()))
                }
                Err(_) => Err("Cannot create cache directory".into()),
            }
        }
        Err(_) => Err("Cannot inspect cache directory".into()),
    }
}

/// Safely load `.texel/cache/symbol-history.json` when present and valid.
/// Returns `Ok(None)` if missing, corrupted, or belonging to a different project root.
/// Returns `Err` only if `.texel`, `.texel/cache`, or the snapshot file is a symlink/reparse point.
pub fn load_symbol_history(
    project_root: &Path,
    canon_root: &Path,
) -> Result<Option<SymbolHistorySnapshot>, String> {
    let Some(texel_dir) = safe_dir(&project_root.join(".texel"), false)? else {
        return Ok(None);
    };
    let Some(cache_dir) = safe_dir(&texel_dir.join("cache"), false)? else {
        return Ok(None);
    };
    let path = cache_dir.join("symbol-history.json");
    match fs::symlink_metadata(&path) {
        Ok(meta) => {
            if is_symlink_or_reparse(&meta) || !meta.is_file() {
                return Err(
                    "Refusing symlink or non-regular file at .texel/cache/symbol-history.json"
                        .into(),
                );
            }
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(_) => return Ok(None),
    }
    let Ok(raw) = fs::read_to_string(&path) else {
        return Ok(None);
    };
    let Ok(snapshot) = serde_json::from_str::<SymbolHistorySnapshot>(&raw) else {
        return Ok(None);
    };
    if snapshot.schema_version != HISTORY_SCHEMA_VERSION
        || snapshot.root_hash != root_hash(canon_root)
    {
        return Ok(None);
    }
    Ok(Some(snapshot))
}

/// Atomically persist `.texel/cache/symbol-history.json` without writing private absolute paths.
pub fn save_symbol_history(
    project_root: &Path,
    snapshot: &SymbolHistorySnapshot,
) -> Result<(), String> {
    let texel_dir = safe_dir(&project_root.join(".texel"), true)?
        .ok_or_else(|| "Cannot create .texel directory".to_owned())?;
    let cache_dir = safe_dir(&texel_dir.join("cache"), true)?
        .ok_or_else(|| "Cannot create .texel/cache directory".to_owned())?;
    let target = cache_dir.join("symbol-history.json");
    if let Ok(meta) = fs::symlink_metadata(&target)
        && (is_symlink_or_reparse(&meta) || !meta.is_file())
    {
        return Err(
            "Refusing symlink or non-regular file at .texel/cache/symbol-history.json".into(),
        );
    }
    let json = serde_json::to_string_pretty(snapshot)
        .map_err(|e| format!("Failed to serialize symbol-history.json: {e}"))?;
    let seq = HISTORY_TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp = cache_dir.join(format!(".symbol-history.tmp.{}.{seq}", std::process::id()));
    fs::write(&tmp, json)
        .map_err(|_| "Failed to write temporary symbol history file".to_owned())?;

    let mut last_err = None;
    for attempt in 0..8u32 {
        match fs::rename(&tmp, &target) {
            Ok(()) => return Ok(()),
            Err(e) => {
                last_err = Some(e);
                let _ = fs::remove_file(&target);
                std::thread::sleep(Duration::from_millis(5 * u64::from(attempt + 1)));
            }
        }
    }
    let _ = fs::remove_file(&tmp);
    Err(format!(
        "Failed to commit symbol-history.json: {}",
        last_err
            .map(|e| e.to_string())
            .unwrap_or_else(|| "unknown error".into())
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn make_sym(
        work_id: &str,
        local_id: &str,
        kind: &str,
        source: &str,
        title: Option<&str>,
        content_hash: &str,
        kind_ordinal: usize,
    ) -> HistoricalSymbol {
        HistoricalSymbol {
            qualified_id: format!("{work_id}::{local_id}"),
            work_id: work_id.into(),
            local_id: local_id.into(),
            kind: kind.into(),
            source: source.into(),
            title: title.map(str::to_owned),
            content_hash: content_hash.into(),
            kind_ordinal,
        }
    }

    fn snap(syms: Vec<HistoricalSymbol>) -> SymbolHistorySnapshot {
        SymbolHistorySnapshot {
            schema_version: HISTORY_SCHEMA_VERSION,
            root_hash: "root".into(),
            symbols: syms
                .into_iter()
                .map(|s| (s.qualified_id.clone(), s))
                .collect(),
        }
    }

    #[test]
    fn tier3_matches_renamed_theorem_by_source_kind_and_title() {
        let prev = snap(vec![make_sym(
            "analysis",
            "thm-old",
            "theorem",
            "books/analysis/ch1.md",
            Some("Cauchy-Schwarz"),
            "hash-v1",
            0,
        )]);
        let curr = snap(vec![make_sym(
            "analysis",
            "thm-cs-ineq",
            "theorem",
            "books/analysis/ch1.md",
            Some("Cauchy-Schwarz"),
            "hash-v2-edited-body",
            1,
        )]);
        let m = match_missing_target("analysis", "thm-old", &prev, &curr, &BTreeMap::new());
        assert_eq!(
            m,
            HistoryMatch::Renamed {
                new_display_id: "thm-cs-ineq".into(),
                new_qualified_id: "analysis::thm-cs-ineq".into(),
                kind: "theorem".into(),
                source: "books/analysis/ch1.md".into(),
                new_span: None,
            }
        );
    }

    #[test]
    fn tier4_matches_renamed_equation_with_edited_tex_at_same_ordinal() {
        let prev = snap(vec![make_sym(
            "analysis",
            "eq-old",
            "equation",
            "books/analysis/ch1.md",
            None,
            "hash-v1",
            0,
        )]);
        let curr = snap(vec![make_sym(
            "analysis",
            "eq-completely-new",
            "equation",
            "books/analysis/ch1.md",
            None,
            "hash-v2-tweaked",
            0,
        )]);
        let m = match_missing_target("analysis", "eq-old", &prev, &curr, &BTreeMap::new());
        assert_eq!(
            m,
            HistoryMatch::Renamed {
                new_display_id: "eq-completely-new".into(),
                new_qualified_id: "analysis::eq-completely-new".into(),
                kind: "equation".into(),
                source: "books/analysis/ch1.md".into(),
                new_span: None,
            }
        );
    }

    #[test]
    fn ambiguous_duplicate_content_returns_sorted_candidates() {
        let prev = snap(vec![make_sym(
            "analysis",
            "eq-old",
            "equation",
            "books/analysis/ch1.md",
            None,
            "same-hash",
            0,
        )]);
        let curr = snap(vec![
            make_sym(
                "analysis",
                "eq-z",
                "equation",
                "books/analysis/ch2.md",
                None,
                "same-hash",
                0,
            ),
            make_sym(
                "analysis",
                "eq-a",
                "equation",
                "books/analysis/ch3.md",
                None,
                "same-hash",
                0,
            ),
        ]);
        let m = match_missing_target("analysis", "eq-old", &prev, &curr, &BTreeMap::new());
        assert_eq!(
            m,
            HistoryMatch::AmbiguousRename {
                candidates: vec!["eq-a".into(), "eq-z".into()],
                previous_source: "books/analysis/ch1.md".into(),
            }
        );
    }

    #[test]
    fn corrupt_history_file_is_ignored_cleanly() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir =
            std::env::temp_dir().join(format!("texel-hist-corrupt-{}-{nanos}", std::process::id()));
        fs::create_dir_all(dir.join(".texel/cache")).unwrap();
        fs::write(dir.join(".texel/cache/symbol-history.json"), "{not-json").unwrap();
        let canon = fs::canonicalize(&dir).unwrap();
        let loaded = load_symbol_history(&dir, &canon).expect("corrupt cache must not fail");
        assert!(loaded.is_none());
        let _ = fs::remove_dir_all(&dir);
    }
}
