//! nbformat v4 Notebook source adapter, `#|` cell directive parser, MIME priority pipeline,
//! HTML/SVG sanitization, trust enforcement, and content-addressed execution caching (NOTEBOOK_SPEC).

use crate::assets::{AssetStore, sanitize_svg};
use crate::fs_safe::{check_root_dir, read_safe_bytes, read_safe_utf8, sha256_hex};
use crate::lower::{LowerCtx, plain_inline_text};
use crate::notebook_proc::{execute_notebook, query_fingerprint};
use crate::notebook_trust::{WorkerOutput, is_trusted, read_cache, record_trust, write_cache};
use quick_xml::Reader;
use quick_xml::events::Event;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use texel_core::tr;
use texel_core::*;
use texel_parser::tex::validate_tex;

const MAX_OUTPUT_BYTES: usize = 32 * 1024 * 1024;
const MAX_NOTEBOOK_BYTES: usize = 128 * 1024 * 1024;

#[derive(Clone, Debug)]
struct CellOptions {
    echo: bool,
    output: bool,
    eval: bool,
    warning: bool,
    cache: bool,
    label: Option<String>,
    fig_cap: Option<String>,
    tbl_cap: Option<String>,
    tbl_style: Option<TableStyle>,
}

impl CellOptions {
    fn from_defaults(cfg: &NotebookConfig) -> Self {
        Self {
            echo: cfg.echo,
            output: cfg.output,
            eval: cfg.eval,
            warning: cfg.warning,
            cache: cfg.cache,
            label: None,
            fig_cap: None,
            tbl_cap: None,
            tbl_style: None,
        }
    }
}

struct ParsedCell {
    id: String,
    cell_type: String,
    raw_source: String,
    stripped_source: String,
    options: CellOptions,
    stored_outputs: Vec<WorkerOutput>,
    attachments: BTreeMap<String, BTreeMap<String, String>>,
}

struct ParsedNotebook {
    cells: Vec<ParsedCell>,
    code_hash: String,
}

/// Record trust for the reviewed `.ipynb` at `notebook_rel` under `project_root`.
/// This writes the current code fingerprint without executing the notebook.
/// Only call after explicit authorization. Future execution runs with the user's
/// permissions and requires a matching trust record.
///
/// # Errors
/// Returns a diagnostic for unsafe paths, invalid notebook data or failure to
/// read the notebook or persist the record.
pub fn trust_notebook(project_root: &Path, notebook_rel: &str) -> DiagResult<()> {
    let canon_root = check_root_dir(project_root)?;
    if !notebook_rel.ends_with(".ipynb") {
        return Err(Box::new(Diagnostic::error(
            "E0002",
            tr!(
                "trust 命令仅接受 .ipynb 相对路径",
                "trust requires a relative .ipynb path",
                "trust には .ipynb の相対パスを指定してください"
            ),
            Some(SourceSpan::new(notebook_rel, 0, 0)),
        )));
    }
    let nb_cfg = read_safe_utf8(project_root, &canon_root, "texel.toml")
        .ok()
        .and_then(|raw_cfg| {
            crate::publication::trust_config(project_root, &canon_root, &raw_cfg).ok()
        })
        .map(|c| c.notebook)
        .unwrap_or_default();
    let raw = read_safe_utf8(project_root, &canon_root, notebook_rel)?;
    let (parsed, diags) = parse_ipynb(notebook_rel, &raw, &nb_cfg);
    if let Some(err) = diags.into_iter().find(|d| d.severity == Severity::Error) {
        return Err(Box::new(err));
    }
    let Some(nb) = parsed else {
        return Err(Box::new(Diagnostic::error(
            "E0002",
            tr!(
                "Notebook 解析失败",
                "Cannot parse notebook",
                "Notebook を解析できません"
            ),
            Some(SourceSpan::new(notebook_rel, 0, 0)),
        )));
    };
    record_trust(project_root, &canon_root, notebook_rel, &nb.code_hash)
}

#[allow(clippy::too_many_arguments)]
pub fn compile_notebook_section(
    section: &Section,
    raw_json: &str,
    config: &Config,
    project_root: &Path,
    canon_root: &Path,
    execute: bool,
    no_cache: bool,
    assets: &mut AssetStore,
    chapter_layout: bool,
) -> (SectionIr, Vec<Diagnostic>) {
    let (parsed_opt, mut diagnostics) = parse_ipynb(&section.source, raw_json, &config.notebook);
    let Some(mut nb) = parsed_opt else {
        return (
            SectionIr {
                heading_span: None,
                id: section.id.clone(),
                title: section.title.clone(),
                source: section.source.clone(),
                blocks: Vec::new(),
            },
            diagnostics,
        );
    };

    // Execute via real Python worker only when --execute is set AND trust matches.
    let has_parse_error = diagnostics.iter().any(|d| d.severity == Severity::Error);
    if execute && !has_parse_error {
        if !is_trusted(project_root, canon_root, &section.source, &nb.code_hash) {
            diagnostics.push(Diagnostic::error(
                "E0501",
                tr!(format,
                    "Notebook 未授权执行或代码已变更（{}），请先运行 `texel trust {}` 确认信任（注意：信任授权不等于沙箱）",
                    "Notebook is untrusted or its code changed ({}). Review it before running `texel trust {}`. Trust does not provide a sandbox.",
                    "Notebook が未承認か、コードが変更されました（{}）。内容を確認してから `texel trust {}` を実行してください。信頼の承認によって実行環境が隔離されることはありません",
                    section.source, section.source
                ),
                Some(SourceSpan::new(&section.source, 0, 0)),
            ));
            return (
                SectionIr {
                    heading_span: None,
                    id: section.id.clone(),
                    title: section.title.clone(),
                    source: section.source.clone(),
                    blocks: Vec::new(),
                },
                diagnostics,
            );
        }

        let allow_cache = !no_cache
            && config.notebook.cache
            && nb
                .cells
                .iter()
                .filter(|c| c.cell_type == "code")
                .all(|c| c.options.cache);

        let eval_cells: Vec<bool> = nb
            .cells
            .iter()
            .filter(|c| c.cell_type == "code")
            .map(|c| c.options.eval)
            .collect();

        let cache_key = if allow_cache {
            match compute_cache_key(
                project_root,
                canon_root,
                &config.notebook,
                &nb.code_hash,
                &eval_cells,
            ) {
                Ok(k) => Some(k),
                Err(d) => {
                    diagnostics.push(*d);
                    None
                }
            }
        } else {
            None
        };

        if diagnostics.iter().any(|d| d.severity == Severity::Error) {
            return (
                SectionIr {
                    heading_span: None,
                    id: section.id.clone(),
                    title: section.title.clone(),
                    source: section.source.clone(),
                    blocks: Vec::new(),
                },
                diagnostics,
            );
        }

        let executed_cells = if let Some(key) = &cache_key
            && let Some(cached) = read_cache(project_root, key)
        {
            Ok(cached)
        } else {
            match execute_notebook(project_root, &section.source, &config.notebook, &eval_cells) {
                Ok(cells) => {
                    if let Some(key) = &cache_key {
                        write_cache(project_root, key, &cells);
                    }
                    Ok(cells)
                }
                Err(errs) => Err(errs),
            }
        };

        match executed_cells {
            Ok(results) => {
                let by_id: BTreeMap<String, Vec<WorkerOutput>> = results
                    .into_iter()
                    .map(|c| (c.cell_id, c.outputs))
                    .collect();
                for cell in &mut nb.cells {
                    if cell.cell_type == "code" {
                        if !cell.options.eval {
                            cell.stored_outputs.clear();
                        } else if let Some(outs) = by_id.get(&cell.id) {
                            cell.stored_outputs = outs.clone();
                        }
                    }
                }
            }
            Err(mut errs) => {
                diagnostics.append(&mut errs);
                return (
                    SectionIr {
                        heading_span: None,
                        id: section.id.clone(),
                        title: section.title.clone(),
                        source: section.source.clone(),
                        blocks: Vec::new(),
                    },
                    diagnostics,
                );
            }
        }
    }

    // Lower all cells into BlockIr using shared LowerCtx.
    let mut lower_ctx = LowerCtx::new(section, config, project_root, canon_root, assets);
    if chapter_layout {
        lower_ctx.enter_section();
    }
    let mut blocks: Vec<BlockIr> = Vec::new();
    let mut total_binary_bytes = 0usize;

    for cell in &nb.cells {
        let cell_span = SourceSpan {
            source: section.source.clone(),
            cell: Some(cell.id.clone()),
            start: 0,
            end: cell.raw_source.len(),
        };
        match cell.cell_type.as_str() {
            "markdown" => {
                let resolved_md = resolve_markdown_attachments(
                    &cell.raw_source,
                    &cell.attachments,
                    &cell_span,
                    lower_ctx.assets,
                    &mut total_binary_bytes,
                    &mut diagnostics,
                );
                let sf = SourceFile::new(section.source.clone(), resolved_md);
                let parsed = texel_parser::parse_with_envs(&sf, &config.environments);
                for mut d in parsed.diagnostics {
                    if let Some(sp) = &mut d.primary {
                        sp.cell = Some(cell.id.clone());
                    }
                    if d.position.is_none()
                        && let Some(sp) = &d.primary
                    {
                        d.position = sf.position(sp.start);
                    }
                    diagnostics.push(d);
                }
                let mut lowered =
                    lower_cell_markdown(&mut lower_ctx, &sf, &cell.id, &parsed.ast.blocks);
                attach_cell_id(&mut lowered, &cell.id);
                blocks.extend(lowered);
            }
            "raw" => {
                diagnostics.push(Diagnostic::warning(
                    "W0501",
                    tr!(
                        "Notebook 包含 raw cell，未执行并按纯文本显示",
                        "Raw notebook cell displayed as plain text without execution",
                        "Notebook の raw セルは実行せず、プレーンテキストとして表示します"
                    ),
                    Some(cell_span.clone()),
                ));
                blocks.push(BlockIr {
                    meta: Meta {
                        key: lower_ctx.next_key(),
                        id: None,
                        span: cell_span,
                        title: None,
                        numbered: false,
                        relations: Vec::new(),
                        custom_attrs: BTreeMap::new(),
                    },
                    value: BlockKind::Output {
                        stream: OutputKind::Raw,
                        text: cell.raw_source.clone(),
                    },
                });
            }
            "code" => {
                if cell.options.echo && !cell.stripped_source.trim().is_empty() {
                    blocks.push(BlockIr {
                        meta: Meta {
                            key: lower_ctx.next_key(),
                            id: None,
                            span: cell_span.clone(),
                            title: None,
                            numbered: false,
                            relations: Vec::new(),
                            custom_attrs: BTreeMap::new(),
                        },
                        value: BlockKind::Code {
                            language: "python".into(),
                            text: cell.stripped_source.clone(),
                        },
                    });
                }
                if !cell.options.output {
                    continue;
                }
                let mut cell_out_blocks = Vec::new();
                let mut numbered_fig_or_tbl_indices: Vec<usize> = Vec::new();

                for output in &cell.stored_outputs {
                    lower_worker_output(
                        section,
                        config,
                        cell,
                        output,
                        &cell_span,
                        &mut lower_ctx,
                        &mut total_binary_bytes,
                        &mut cell_out_blocks,
                        &mut numbered_fig_or_tbl_indices,
                        &mut diagnostics,
                    );
                }

                // Apply cell `#| label:` only when unambiguous (exactly one numbered figure/table).
                if let Some(label) = &cell.options.label {
                    if numbered_fig_or_tbl_indices.len() == 1 {
                        let idx = numbered_fig_or_tbl_indices[0];
                        cell_out_blocks[idx].meta.id = Some(label.clone());
                    } else if numbered_fig_or_tbl_indices.len() > 1 {
                        diagnostics.push(Diagnostic::error(
                            "E0103",
                            tr!(format,
                                "cell {} 产生多个可编号图表输出，#| label: {label} 存在歧义（请改用 Markdown MIME 显式分组）",
                                "Cell {} produced multiple numberable outputs. The #| label: {label} is ambiguous. Group outputs explicitly with Markdown MIME.",
                                "セル {} に採番可能な出力が複数あり、#| label: {label} が曖昧です。Markdown MIME で明示的にグループ化してください",
                                cell.id
                            ),
                            Some(cell_span),
                        ));
                    }
                }

                attach_cell_id(&mut cell_out_blocks, &cell.id);
                blocks.extend(cell_out_blocks);
            }
            other => {
                diagnostics.push(Diagnostic::error(
                    "E0103",
                    tr!(
                        format,
                        "不支持的 Notebook cell 类型：{other}",
                        "Unsupported notebook cell type {other}",
                        "未対応の Notebook セル型 {other} です"
                    ),
                    Some(cell_span),
                ));
            }
        }
    }

    diagnostics.append(&mut lower_ctx.diagnostics);
    (
        SectionIr {
            heading_span: None,
            id: section.id.clone(),
            title: section.title.clone(),
            source: section.source.clone(),
            blocks,
        },
        diagnostics,
    )
}

#[allow(clippy::too_many_arguments)]
fn lower_worker_output(
    section: &Section,
    config: &Config,
    cell: &ParsedCell,
    output: &WorkerOutput,
    cell_span: &SourceSpan,
    lower_ctx: &mut LowerCtx<'_>,
    total_binary_bytes: &mut usize,
    out_blocks: &mut Vec<BlockIr>,
    numbered_targets: &mut Vec<usize>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    match output.output_type.as_str() {
        "stream" => {
            let name = output.name.as_deref().unwrap_or("stdout");
            let text = output.text.clone().unwrap_or_default();
            if name == "stderr" && !cell.options.warning {
                return;
            }
            let stream = if name == "stderr" {
                OutputKind::Stderr
            } else {
                OutputKind::Stream
            };
            out_blocks.push(BlockIr {
                meta: Meta {
                    key: lower_ctx.next_key(),
                    id: None,
                    span: cell_span.clone(),
                    title: None,
                    numbered: false,
                    relations: Vec::new(),
                    custom_attrs: BTreeMap::new(),
                },
                value: BlockKind::Output { stream, text },
            });
        }
        "error" => {
            let ename = output.ename.as_deref().unwrap_or("Error");
            let evalue = output.evalue.as_deref().unwrap_or("");
            diagnostics.push(Diagnostic::error(
                "E0502",
                tr!(
                    format,
                    "Notebook 执行错误：{ename}: {evalue}",
                    "Notebook execution failed ({ename}: {evalue})",
                    "Notebook の実行に失敗しました（{ename}: {evalue}）"
                ),
                Some(cell_span.clone()),
            ));
        }
        "display_data" | "execute_result" => {
            let Some(data) = &output.data else {
                return;
            };
            // MIME priority (NOTEBOOK_SPEC):
            // text/markdown -> image/svg+xml -> image/png -> image/jpeg -> text/latex -> text/html -> text/plain
            if let Some(md) = data.get("text/markdown") {
                let sf = SourceFile::new(section.source.clone(), md.clone());
                let parsed = texel_parser::parse_with_envs(&sf, &config.environments);
                for mut d in parsed.diagnostics {
                    if let Some(sp) = &mut d.primary {
                        sp.cell = Some(cell.id.clone());
                    }
                    diagnostics.push(d);
                }
                let lowered = lower_cell_markdown(lower_ctx, &sf, &cell.id, &parsed.ast.blocks);
                out_blocks.extend(lowered);
            } else if let Some(svg_raw) = data.get("image/svg+xml") {
                let raw_len = svg_raw.len();
                if check_size_limit(raw_len, total_binary_bytes, cell_span, diagnostics).is_err() {
                    return;
                }
                match sanitize_svg(svg_raw, cell_span) {
                    Ok(clean) => {
                        let asset = lower_ctx.assets.store_bytes("svg", clean.into_bytes());
                        push_cell_figure(
                            asset,
                            cell,
                            cell_span,
                            lower_ctx,
                            out_blocks,
                            numbered_targets,
                        );
                    }
                    Err(d) => diagnostics.push(*d),
                }
            } else if let Some(png_b64) = data.get("image/png") {
                if let Some(bytes) =
                    decode_base64_checked(png_b64, total_binary_bytes, cell_span, diagnostics)
                {
                    if !bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
                        diagnostics.push(Diagnostic::error(
                            "E0702",
                            tr!(
                                "Notebook PNG 输出字节头非法",
                                "Invalid PNG header in notebook output",
                                "Notebook 出力の PNG ヘッダーが無効です"
                            ),
                            Some(cell_span.clone()),
                        ));
                        return;
                    }
                    let asset = lower_ctx.assets.store_bytes("png", bytes);
                    push_cell_figure(
                        asset,
                        cell,
                        cell_span,
                        lower_ctx,
                        out_blocks,
                        numbered_targets,
                    );
                }
            } else if let Some(jpg_b64) = data.get("image/jpeg") {
                if let Some(bytes) =
                    decode_base64_checked(jpg_b64, total_binary_bytes, cell_span, diagnostics)
                {
                    let asset = lower_ctx.assets.store_bytes("jpg", bytes);
                    push_cell_figure(
                        asset,
                        cell,
                        cell_span,
                        lower_ctx,
                        out_blocks,
                        numbered_targets,
                    );
                }
            } else if let Some(latex_raw) = data.get("text/latex") {
                let tex = strip_outer_latex_delimiters(latex_raw);
                if let Err(msg) = validate_tex(tex) {
                    diagnostics.push(Diagnostic::error("E0103", msg, Some(cell_span.clone())));
                    return;
                }
                out_blocks.push(BlockIr {
                    meta: Meta {
                        key: lower_ctx.next_key(),
                        id: None,
                        span: cell_span.clone(),
                        title: None,
                        numbered: true,
                        relations: Vec::new(),
                        custom_attrs: BTreeMap::new(),
                    },
                    value: BlockKind::Equation {
                        tex: tex.to_owned(),
                    },
                });
            } else if let Some(html_raw) = data.get("text/html") {
                if let Some((header, rows)) = extract_safe_html_table(html_raw) {
                    let caption = cell
                        .options
                        .tbl_cap
                        .as_deref()
                        .map(|c| lower_ctx.parse_caption_pub(c, cell_span))
                        .unwrap_or_default();
                    let title = (!caption.is_empty()).then(|| plain_inline_text(&caption));
                    let align = vec![Align::None; header.len()];
                    let idx = out_blocks.len();
                    out_blocks.push(BlockIr {
                        meta: Meta {
                            key: lower_ctx.next_key(),
                            id: None,
                            span: cell_span.clone(),
                            title,
                            numbered: true,
                            relations: Vec::new(),
                            custom_attrs: BTreeMap::new(),
                        },
                        value: BlockKind::Table {
                            caption,
                            align,
                            header,
                            rows,
                            style: cell.options.tbl_style,
                        },
                    });
                    numbered_targets.push(idx);
                } else {
                    let safe_text = strip_html_to_plain_text(html_raw);
                    if !safe_text.is_empty() {
                        out_blocks.push(BlockIr {
                            meta: Meta {
                                key: lower_ctx.next_key(),
                                id: None,
                                span: cell_span.clone(),
                                title: None,
                                numbered: false,
                                relations: Vec::new(),
                                custom_attrs: BTreeMap::new(),
                            },
                            value: BlockKind::Output {
                                stream: OutputKind::Text,
                                text: safe_text,
                            },
                        });
                    }
                }
            } else if let Some(plain) = data.get("text/plain") {
                out_blocks.push(BlockIr {
                    meta: Meta {
                        key: lower_ctx.next_key(),
                        id: None,
                        span: cell_span.clone(),
                        title: None,
                        numbered: false,
                        relations: Vec::new(),
                        custom_attrs: BTreeMap::new(),
                    },
                    value: BlockKind::Output {
                        stream: OutputKind::Text,
                        text: plain.clone(),
                    },
                });
            } else if data
                .keys()
                .any(|k| k.starts_with("application/vnd.jupyter.widget"))
            {
                diagnostics.push(Diagnostic::warning(
                    "W0502",
                    tr!(
                        "不支持交互式 Jupyter widget 输出，已跳过",
                        "Skipped unsupported interactive Jupyter widget output",
                        "未対応の対話型 Jupyter ウィジェット出力をスキップしました"
                    ),
                    Some(cell_span.clone()),
                ));
            }
        }
        _ => {}
    }
}

fn push_cell_figure(
    asset: String,
    cell: &ParsedCell,
    cell_span: &SourceSpan,
    lower_ctx: &mut LowerCtx<'_>,
    out_blocks: &mut Vec<BlockIr>,
    numbered_targets: &mut Vec<usize>,
) {
    let caption = cell
        .options
        .fig_cap
        .as_deref()
        .map(|c| lower_ctx.parse_caption_pub(c, cell_span))
        .unwrap_or_default();
    let title = (!caption.is_empty()).then(|| plain_inline_text(&caption));
    let alt = title.clone().unwrap_or_else(|| "Notebook output".into());
    let idx = out_blocks.len();
    out_blocks.push(BlockIr {
        meta: Meta {
            key: lower_ctx.next_key(),
            id: None,
            span: cell_span.clone(),
            title,
            numbered: true,
            relations: Vec::new(),
            custom_attrs: BTreeMap::new(),
        },
        value: BlockKind::Figure {
            embed: None,
            asset,
            alt,
            caption,
            layout: FigureLayout::default(),
        },
    });
    numbered_targets.push(idx);
}

fn parse_ipynb(
    source_rel: &str,
    raw_json: &str,
    defaults: &NotebookConfig,
) -> (Option<ParsedNotebook>, Vec<Diagnostic>) {
    let mut diags = Vec::new();
    let root: Value = match serde_json::from_str(raw_json) {
        Ok(v) => v,
        Err(_) => {
            diags.push(Diagnostic::error(
                "E0002",
                tr!(
                    format,
                    "Notebook JSON 格式无效：{source_rel}",
                    "Invalid notebook JSON ({source_rel})",
                    "Notebook の JSON が無効です（{source_rel}）"
                ),
                Some(SourceSpan::new(source_rel, 0, 0)),
            ));
            return (None, diags);
        }
    };
    if root.get("nbformat").and_then(Value::as_u64) != Some(4) {
        diags.push(Diagnostic::error(
            "E0002",
            tr!(
                format,
                "仅支持 nbformat v4：{source_rel}",
                "Only nbformat v4 is supported ({source_rel})",
                "nbformat v4 のみ対応しています（{source_rel}）"
            ),
            Some(SourceSpan::new(source_rel, 0, 0)),
        ));
        return (None, diags);
    }
    let Some(raw_cells) = root.get("cells").and_then(Value::as_array) else {
        diags.push(Diagnostic::error(
            "E0002",
            tr!(
                format,
                "Notebook 缺少 cells 数组：{source_rel}",
                "Notebook is missing the cells array ({source_rel})",
                "Notebook に cells 配列がありません（{source_rel}）"
            ),
            Some(SourceSpan::new(source_rel, 0, 0)),
        ));
        return (None, diags);
    };

    let mut seen_ids: BTreeSet<String> = BTreeSet::new();
    let mut cells = Vec::with_capacity(raw_cells.len());
    let mut canonical_code_items: Vec<Value> = Vec::new();

    for (idx, cell) in raw_cells.iter().enumerate() {
        let cell_type = cell
            .get("cell_type")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        let explicit_id = cell
            .get("id")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty());
        let id = explicit_id
            .map(String::from)
            .unwrap_or_else(|| format!("cell-{idx}"));
        if !seen_ids.insert(id.clone()) {
            let mut sp = SourceSpan::new(source_rel, 0, 0);
            sp.cell = Some(id.clone());
            diags.push(Diagnostic::error(
                "E0202",
                tr!(
                    format,
                    "Notebook 中存在重复 cell id：{id}",
                    "Duplicate notebook cell ID {id}",
                    "Notebook のセル ID {id} が重複しています"
                ),
                Some(sp),
            ));
        }

        let raw_source = json_lines_to_string(cell.get("source"));
        let mut options = CellOptions::from_defaults(defaults);
        let mut cell_span = SourceSpan::new(source_rel, 0, raw_source.len());
        cell_span.cell = Some(id.clone());

        if let Some(meta_mb) = cell
            .get("metadata")
            .and_then(|m| m.get("texel"))
            .and_then(Value::as_object)
        {
            apply_metadata_options(&mut options, meta_mb, &cell_span, &mut diags);
        }

        let stripped_source = if cell_type == "code" {
            let stripped =
                parse_leading_directives(&raw_source, &mut options, &cell_span, &mut diags);
            canonical_code_items.push(serde_json::json!({
                "id": id,
                "source": raw_source,
                "eval": options.eval,
            }));
            stripped
        } else {
            raw_source.clone()
        };

        let stored_outputs = cell
            .get("outputs")
            .and_then(Value::as_array)
            .map(|arr| arr.iter().map(parse_stored_output).collect())
            .unwrap_or_default();

        let mut attachments = BTreeMap::new();
        if let Some(att_obj) = cell.get("attachments").and_then(Value::as_object) {
            for (name, mime_val) in att_obj {
                if let Some(mime_map) = mime_val.as_object() {
                    let mut m = BTreeMap::new();
                    for (mime, payload) in mime_map {
                        m.insert(mime.clone(), json_lines_to_string(Some(payload)));
                    }
                    attachments.insert(name.clone(), m);
                }
            }
        }

        cells.push(ParsedCell {
            id,
            cell_type,
            raw_source,
            stripped_source,
            options,
            stored_outputs,
            attachments,
        });
    }

    let code_hash = sha256_hex(
        serde_json::to_string(&canonical_code_items)
            .unwrap_or_default()
            .as_bytes(),
    );

    (Some(ParsedNotebook { cells, code_hash }), diags)
}

fn json_lines_to_string(val: Option<&Value>) -> String {
    match val {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Array(arr)) => arr
            .iter()
            .filter_map(Value::as_str)
            .collect::<Vec<_>>()
            .join(""),
        _ => String::new(),
    }
}

fn parse_stored_output(val: &Value) -> WorkerOutput {
    let output_type = val
        .get("output_type")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    let name = val.get("name").and_then(Value::as_str).map(String::from);
    let text = val.get("text").map(|v| json_lines_to_string(Some(v)));
    let data = val.get("data").and_then(Value::as_object).map(|obj| {
        obj.iter()
            .map(|(k, v)| (k.clone(), json_lines_to_string(Some(v))))
            .collect()
    });
    let ename = val.get("ename").and_then(Value::as_str).map(String::from);
    let evalue = val.get("evalue").and_then(Value::as_str).map(String::from);
    let traceback = val.get("traceback").and_then(Value::as_array).map(|arr| {
        arr.iter()
            .filter_map(Value::as_str)
            .map(String::from)
            .collect()
    });
    WorkerOutput {
        output_type,
        name,
        text,
        data,
        ename,
        evalue,
        traceback,
    }
}

fn apply_metadata_options(
    options: &mut CellOptions,
    map: &serde_json::Map<String, Value>,
    span: &SourceSpan,
    diags: &mut Vec<Diagnostic>,
) {
    for (key, val) in map {
        match key.as_str() {
            "echo" => match val.as_bool() {
                Some(b) => options.echo = b,
                None => diags.push(Diagnostic::error(
                    "E0103",
                    tr!(
                        "cell metadata echo 必须为 bool",
                        "Cell metadata echo must be a boolean",
                        "セルのメタデータの echo は真偽値にしてください"
                    ),
                    Some(span.clone()),
                )),
            },
            "output" => match val.as_bool() {
                Some(b) => options.output = b,
                None => diags.push(Diagnostic::error(
                    "E0103",
                    tr!(
                        "cell metadata output 必须为 bool",
                        "Cell metadata output must be a boolean",
                        "セルのメタデータの output は真偽値にしてください"
                    ),
                    Some(span.clone()),
                )),
            },
            "eval" => match val.as_bool() {
                Some(b) => options.eval = b,
                None => diags.push(Diagnostic::error(
                    "E0103",
                    tr!(
                        "cell metadata eval 必须为 bool",
                        "Cell metadata eval must be a boolean",
                        "セルのメタデータの eval は真偽値にしてください"
                    ),
                    Some(span.clone()),
                )),
            },
            "warning" => match val.as_bool() {
                Some(b) => options.warning = b,
                None => diags.push(Diagnostic::error(
                    "E0103",
                    tr!(
                        "cell metadata warning 必须为 bool",
                        "Cell metadata warning must be a boolean",
                        "セルのメタデータの warning は真偽値にしてください"
                    ),
                    Some(span.clone()),
                )),
            },
            "cache" => match val.as_bool() {
                Some(b) => options.cache = b,
                None => diags.push(Diagnostic::error(
                    "E0103",
                    tr!(
                        "cell metadata cache 必须为 bool",
                        "Cell metadata cache must be a boolean",
                        "セルのメタデータの cache は真偽値にしてください"
                    ),
                    Some(span.clone()),
                )),
            },
            "label" => match val.as_str() {
                Some(s) if valid_id(s) => options.label = Some(s.to_owned()),
                _ => diags.push(Diagnostic::error(
                    "E0206",
                    tr!(
                        "cell metadata label 非法",
                        "Invalid label in cell metadata",
                        "セルのメタデータの label が無効です"
                    ),
                    Some(span.clone()),
                )),
            },
            "fig-cap" => match val.as_str() {
                Some(s) => options.fig_cap = Some(s.to_owned()),
                None => diags.push(Diagnostic::error(
                    "E0103",
                    tr!(
                        "cell metadata fig-cap 必须为字符串",
                        "Cell metadata fig-cap must be a string",
                        "セルのメタデータの fig-cap は文字列にしてください"
                    ),
                    Some(span.clone()),
                )),
            },
            "tbl-cap" => match val.as_str() {
                Some(s) => options.tbl_cap = Some(s.to_owned()),
                None => diags.push(Diagnostic::error(
                    "E0103",
                    tr!(
                        "cell metadata tbl-cap 必须为字符串",
                        "Cell metadata tbl-cap must be a string",
                        "セルのメタデータの tbl-cap は文字列にしてください"
                    ),
                    Some(span.clone()),
                )),
            },
            "tbl-style" => match val.as_str().and_then(TableStyle::parse) {
                Some(parsed) => options.tbl_style = Some(parsed),
                None => {
                    let mut diag = Diagnostic::error(
                        "E0103",
                        tr!(
                            "cell metadata tbl-style 无效",
                            "Invalid cell metadata tbl-style",
                            "セルのメタデータの tbl-style が無効です"
                        ),
                        Some(span.clone()),
                    );
                    diag.hint = Some(tr!(
                        format,
                        "支持的表格样式：{}",
                        "Supported table styles: {}",
                        "対応しているテーブルスタイル：{}",
                        TableStyle::VALID_NAMES
                    ));
                    diags.push(diag);
                }
            },
            other => diags.push(Diagnostic::error(
                "E0103",
                tr!(
                    format,
                    "未知 cell metadata.texel 键：{other}",
                    "Unknown cell metadata.texel key {other}",
                    "セルの metadata.texel に未知のキー {other} があります"
                ),
                Some(span.clone()),
            )),
        }
    }
}

fn parse_leading_directives(
    raw: &str,
    options: &mut CellOptions,
    span: &SourceSpan,
    diags: &mut Vec<Diagnostic>,
) -> String {
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut body_start = 0usize;
    let mut pos = 0usize;

    for line in raw.split_inclusive('\n') {
        let trimmed = line.trim_end_matches(['\r', '\n']);
        let Some(rest) = trimmed.strip_prefix("#|") else {
            break;
        };
        body_start = pos + line.len();
        pos += line.len();
        let entry = rest.trim();
        if entry.is_empty() {
            continue;
        }
        let Some((k, v)) = entry.split_once(':') else {
            diags.push(Diagnostic::error(
                "E0103",
                tr!(
                    format,
                    "无效 #| 指令语法（需要 key: value）：{entry}",
                    "Invalid #| directive ({entry}). Use key: value.",
                    "#| 指令（{entry}）が無効です。key: value 形式を使用してください"
                ),
                Some(span.clone()),
            ));
            continue;
        };
        let key = k.trim();
        let val = unquote_scalar(v.trim());
        if !seen.insert(key.to_owned()) {
            diags.push(Diagnostic::error(
                "E0102",
                tr!(
                    format,
                    "重复的 #| cell 指令：{key}",
                    "Duplicate #| cell directive {key}",
                    "#| セル指令 {key} が重複しています"
                ),
                Some(span.clone()),
            ));
            continue;
        }
        match key {
            "echo" => parse_bool_directive("echo", &val, &mut options.echo, span, diags),
            "output" => parse_bool_directive("output", &val, &mut options.output, span, diags),
            "eval" => parse_bool_directive("eval", &val, &mut options.eval, span, diags),
            "warning" => parse_bool_directive("warning", &val, &mut options.warning, span, diags),
            "cache" => parse_bool_directive("cache", &val, &mut options.cache, span, diags),
            "label" => {
                if valid_id(&val) {
                    options.label = Some(val);
                } else {
                    diags.push(Diagnostic::error(
                        "E0206",
                        tr!(
                            format,
                            "无效 #| label：{val}",
                            "Invalid #| label {val}",
                            "#| label {val} が無効です"
                        ),
                        Some(span.clone()),
                    ));
                }
            }
            "fig-cap" => options.fig_cap = Some(val),
            "tbl-cap" => options.tbl_cap = Some(val),
            "tbl-style" => match TableStyle::parse(&val) {
                Some(parsed) => options.tbl_style = Some(parsed),
                None => {
                    let mut diag = Diagnostic::error(
                        "E0103",
                        tr!(
                            format,
                            "无效 #| tbl-style：{val}",
                            "Invalid #| tbl-style {val}",
                            "#| tbl-style {val} が無効です"
                        ),
                        Some(span.clone()),
                    );
                    diag.hint = Some(tr!(
                        format,
                        "支持的表格样式：{}",
                        "Supported table styles: {}",
                        "対応しているテーブルスタイル：{}",
                        TableStyle::VALID_NAMES
                    ));
                    diags.push(diag);
                }
            },
            other => diags.push(Diagnostic::error(
                "E0103",
                tr!(
                    format,
                    "未知 #| cell 指令：{other}",
                    "Unknown #| cell directive {other}",
                    "未知の #| セル指令 {other} です"
                ),
                Some(span.clone()),
            )),
        }
    }
    raw[body_start..].to_owned()
}

fn parse_bool_directive(
    name: &str,
    val: &str,
    target: &mut bool,
    span: &SourceSpan,
    diags: &mut Vec<Diagnostic>,
) {
    match val {
        "true" => *target = true,
        "false" => *target = false,
        _ => diags.push(Diagnostic::error(
            "E0103",
            tr!(
                format,
                "#| {name} 必须为 true 或 false：{val}",
                "#| {name} must be true or false ({val})",
                "#| {name} は true または false にしてください（{val}）"
            ),
            Some(span.clone()),
        )),
    }
}

fn unquote_scalar(s: &str) -> String {
    if s.starts_with('"')
        && s.ends_with('"')
        && s.len() >= 2
        && let Ok(decoded) = serde_json::from_str::<String>(s)
    {
        return decoded;
    }
    if s.starts_with('\'') && s.ends_with('\'') && s.len() >= 2 {
        return s[1..s.len() - 1].to_owned();
    }
    s.to_owned()
}

fn compute_cache_key(
    project_root: &Path,
    canon_root: &Path,
    cfg: &NotebookConfig,
    code_hash: &str,
    eval_cells: &[bool],
) -> DiagResult<String> {
    let fp = query_fingerprint(project_root, cfg)?;
    let mut input_hashes: Vec<(String, String)> = Vec::new();
    for inp in &cfg.inputs {
        let content = read_safe_bytes(project_root, canon_root, inp)?;
        input_hashes.push((inp.clone(), sha256_hex(&content)));
    }
    let key_payload = serde_json::json!({
        "schema_version": 1,
        "code_hash": code_hash,
        "eval_cells": eval_cells,
        "fingerprint": fp,
        "inputs": input_hashes,
        "timeout_sec": cfg.timeout_sec,
        "total_timeout_sec": cfg.total_timeout_sec,
    });
    Ok(sha256_hex(key_payload.to_string().as_bytes()))
}

fn resolve_markdown_attachments(
    md: &str,
    attachments: &BTreeMap<String, BTreeMap<String, String>>,
    cell_span: &SourceSpan,
    assets: &mut AssetStore,
    total_binary_bytes: &mut usize,
    diagnostics: &mut Vec<Diagnostic>,
) -> String {
    if attachments.is_empty() || !md.contains("attachment:") {
        return md.to_owned();
    }
    let mut out = md.to_owned();
    for (name, mime_map) in attachments {
        let needle = format!("attachment:{name}");
        if !out.contains(&needle) {
            continue;
        }
        let stored = if let Some(svg) = mime_map.get("image/svg+xml") {
            if check_size_limit(svg.len(), total_binary_bytes, cell_span, diagnostics).is_ok() {
                sanitize_svg(svg, cell_span)
                    .ok()
                    .map(|clean| assets.store_bytes("svg", clean.into_bytes()))
            } else {
                None
            }
        } else if let Some(png_b64) = mime_map.get("image/png") {
            decode_base64_checked(png_b64, total_binary_bytes, cell_span, diagnostics)
                .map(|b| assets.store_bytes("png", b))
        } else if let Some(jpg_b64) = mime_map.get("image/jpeg") {
            decode_base64_checked(jpg_b64, total_binary_bytes, cell_span, diagnostics)
                .map(|b| assets.store_bytes("jpg", b))
        } else {
            None
        };
        if let Some(asset_id) = stored {
            // Rewrite to a placeholder handled as a pre-stored asset? Better: keep markdown syntax
            // by not rewriting to disk paths (markdown cells still go through AssetStore).
            // Since attachments are already in AssetStore, mark as `texel-asset:` or handle inline.
            out = out.replace(&needle, &format!("texel-asset:{asset_id}"));
        }
    }
    out
}

fn lower_cell_markdown(
    ctx: &mut LowerCtx<'_>,
    file: &SourceFile,
    cell: &str,
    nodes: &[AstNode],
) -> Vec<BlockIr> {
    let start = ctx.diagnostics.len();
    let blocks = ctx.lower_blocks(nodes);
    for d in &mut ctx.diagnostics[start..] {
        if let Some(span) = &mut d.primary {
            span.cell = Some(cell.to_owned());
            d.position = file.position(span.start);
        }
    }
    blocks
}

fn attach_cell_id(blocks: &mut [BlockIr], cell_id: &str) {
    for b in blocks {
        b.meta.span.cell = Some(cell_id.to_owned());
        match &mut b.value {
            BlockKind::Paragraph { children } | BlockKind::Heading { children, .. } => {
                attach_inline_cell_id(children, cell_id);
            }
            BlockKind::Environment { body, .. } => attach_cell_id(body, cell_id),
            BlockKind::List { items, .. } => {
                for item in items {
                    attach_cell_id(item, cell_id);
                }
            }
            BlockKind::Quote { children }
            | BlockKind::Footnote { children, .. }
            | BlockKind::Callout { children, .. } => {
                attach_cell_id(children, cell_id);
            }
            BlockKind::Table {
                caption,
                header,
                rows,
                ..
            } => {
                attach_inline_cell_id(caption, cell_id);
                for c in header {
                    attach_inline_cell_id(c, cell_id);
                }
                for r in rows {
                    for c in r {
                        attach_inline_cell_id(c, cell_id);
                    }
                }
            }
            BlockKind::Figure { caption, .. } => attach_inline_cell_id(caption, cell_id),
            BlockKind::FigureGroup {
                caption, figures, ..
            } => {
                attach_inline_cell_id(caption, cell_id);
                for f in figures {
                    f.meta.span.cell = Some(cell_id.to_owned());
                    attach_inline_cell_id(&mut f.caption, cell_id);
                }
            }
            _ => {}
        }
    }
}

fn attach_inline_cell_id(inlines: &mut [Inline], cell_id: &str) {
    for inline in inlines {
        inline.span.cell = Some(cell_id.to_owned());
        match &mut inline.value {
            InlineKind::Emphasis { children }
            | InlineKind::Strong { children }
            | InlineKind::Strike { children }
            | InlineKind::Link { children, .. }
            | InlineKind::Image { children, .. } => attach_inline_cell_id(children, cell_id),
            _ => {}
        }
    }
}

fn strip_outer_latex_delimiters(raw: &str) -> &str {
    let t = raw.trim();
    if let Some(inner) = t.strip_prefix("$$").and_then(|s| s.strip_suffix("$$")) {
        inner.trim()
    } else if let Some(inner) = t.strip_prefix(r"\[").and_then(|s| s.strip_suffix(r"\]")) {
        inner.trim()
    } else if let Some(inner) = t.strip_prefix(r"\(").and_then(|s| s.strip_suffix(r"\)")) {
        inner.trim()
    } else if let Some(inner) = t.strip_prefix('$').and_then(|s| s.strip_suffix('$')) {
        inner.trim()
    } else {
        t
    }
}

fn check_size_limit(
    size: usize,
    total: &mut usize,
    span: &SourceSpan,
    diags: &mut Vec<Diagnostic>,
) -> Result<(), ()> {
    if size > MAX_OUTPUT_BYTES {
        diags.push(Diagnostic::error(
            "E0505",
            tr!(
                format,
                "单个 Notebook 输出大小（{size} bytes）超过 32 MiB 限制",
                "Notebook output ({size} bytes) exceeds the 32 MiB limit",
                "Notebook の単一出力（{size} バイト）が上限の 32 MiB を超えています"
            ),
            Some(span.clone()),
        ));
        return Err(());
    }
    *total = total.saturating_add(size);
    if *total > MAX_NOTEBOOK_BYTES {
        diags.push(Diagnostic::error(
            "E0505",
            tr!(
                format,
                "Notebook 输出总大小（{} bytes）超过 128 MiB 限制",
                "Total notebook output ({} bytes) exceeds the 128 MiB limit",
                "Notebook の出力合計（{} バイト）が上限の 128 MiB を超えています",
                *total
            ),
            Some(span.clone()),
        ));
        return Err(());
    }
    Ok(())
}

fn decode_base64_checked(
    encoded: &str,
    total: &mut usize,
    span: &SourceSpan,
    diags: &mut Vec<Diagnostic>,
) -> Option<Vec<u8>> {
    let Some(bytes) = decode_base64(encoded) else {
        diags.push(Diagnostic::error(
            "E0702",
            tr!(
                "Notebook 二进制输出 base64 编码非法",
                "Invalid base64 in notebook binary output",
                "Notebook のバイナリ出力の base64 が無効です"
            ),
            Some(span.clone()),
        ));
        return None;
    };
    if check_size_limit(bytes.len(), total, span, diags).is_err() {
        return None;
    }
    Some(bytes)
}

fn decode_base64(input: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(input.len() * 3 / 4);
    let mut buf = [0u8; 4];
    let mut len = 0usize;
    let mut pad = 0usize;
    for b in input.bytes() {
        if b.is_ascii_whitespace() {
            continue;
        }
        let val = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            b'=' => {
                pad += 1;
                0
            }
            _ => return None,
        };
        buf[len] = val;
        len += 1;
        if len == 4 {
            out.push((buf[0] << 2) | (buf[1] >> 4));
            if pad < 2 {
                out.push((buf[1] << 4) | (buf[2] >> 2));
            }
            if pad < 1 {
                out.push((buf[2] << 6) | buf[3]);
            }
            len = 0;
            pad = 0;
        }
    }
    if len != 0 {
        return None;
    }
    Some(out)
}

type ExtractedTable = (Vec<Vec<Inline>>, Vec<Vec<Vec<Inline>>>);

fn extract_safe_html_table(html: &str) -> Option<ExtractedTable> {
    let mut reader = Reader::from_str(html);
    reader.config_mut().check_end_names = false;
    let mut skip_depth = 0usize;
    let mut in_table = false;
    let mut table_count = 0usize;
    let mut in_thead = false;
    let mut in_cell = false;
    let mut cell_buf = String::new();
    let mut cur_row: Vec<Vec<Inline>> = Vec::new();
    let mut cur_row_has_th = false;
    let mut header: Vec<Vec<Inline>> = Vec::new();
    let mut rows: Vec<Vec<Vec<Inline>>> = Vec::new();

    loop {
        match reader.read_event() {
            Ok(Event::Eof) => break,
            Ok(Event::Start(e)) => {
                let tag = e.name().as_ref().to_ascii_lowercase();
                if skip_depth > 0
                    || matches!(
                        tag.as_str(),
                        "script" | "style" | "iframe" | "object" | "embed"
                    )
                {
                    skip_depth += 1;
                    continue;
                }
                match tag.as_str() {
                    "table" => {
                        table_count += 1;
                        in_table = true;
                    }
                    "thead" if in_table => in_thead = true,
                    "tr" if in_table => {
                        cur_row.clear();
                        cur_row_has_th = false;
                    }
                    "th" if in_table => {
                        in_cell = true;
                        cur_row_has_th = true;
                        cell_buf.clear();
                    }
                    "td" if in_table => {
                        in_cell = true;
                        cell_buf.clear();
                    }
                    _ => {}
                }
            }
            Ok(Event::End(e)) => {
                let tag = e.name().as_ref().to_ascii_lowercase();
                if skip_depth > 0 {
                    skip_depth -= 1;
                    continue;
                }
                match tag.as_str() {
                    "table" => in_table = false,
                    "thead" => in_thead = false,
                    "th" | "td" if in_cell => {
                        let text = cell_buf.trim().to_owned();
                        cur_row.push(vec![Inline {
                            span: SourceSpan::new("", 0, 0),
                            value: InlineKind::Text { text },
                        }]);
                        in_cell = false;
                    }
                    "tr" if in_table && !cur_row.is_empty() => {
                        if (in_thead || cur_row_has_th) && header.is_empty() {
                            header = std::mem::take(&mut cur_row);
                        } else {
                            rows.push(std::mem::take(&mut cur_row));
                        }
                    }
                    _ => {}
                }
            }
            Ok(Event::Text(t)) if skip_depth == 0 && in_cell => {
                cell_buf.push_str(t.as_ref());
            }
            Ok(_) => {}
            Err(_) => return None,
        }
    }

    if table_count == 1 && (!header.is_empty() || !rows.is_empty()) {
        if header.is_empty() && !rows.is_empty() {
            header = rows.remove(0);
        }
        Some((header, rows))
    } else {
        None
    }
}

fn strip_html_to_plain_text(html: &str) -> String {
    let mut reader = Reader::from_str(html);
    reader.config_mut().check_end_names = false;
    let mut skip_depth = 0usize;
    let mut out = String::new();
    loop {
        match reader.read_event() {
            Ok(Event::Eof) | Err(_) => break,
            Ok(Event::Start(e)) => {
                let tag = e.name().as_ref().to_ascii_lowercase();
                if skip_depth > 0
                    || matches!(
                        tag.as_str(),
                        "script" | "style" | "iframe" | "object" | "embed"
                    )
                {
                    skip_depth += 1;
                }
            }
            Ok(Event::End(_)) => {
                skip_depth = skip_depth.saturating_sub(1);
            }
            Ok(Event::Text(t)) if skip_depth == 0 => {
                let s = t.as_ref().trim();
                if !s.is_empty() {
                    if !out.is_empty() {
                        out.push(' ');
                    }
                    out.push_str(s);
                }
            }
            Ok(_) => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn html_sanitizer_strips_scripts_and_extracts_safe_table() {
        let evil = "<script>alert(1)</script><table><thead><tr><th>X</th><th>Y</th></tr></thead><tbody><tr><td>1</td><td>2</td></tr></tbody></table>";
        let (header, rows) = extract_safe_html_table(evil).expect("safe table");
        assert_eq!(header.len(), 2);
        assert_eq!(rows.len(), 1);
        let plain = strip_html_to_plain_text("<script>alert(1)</script><div>Safe text</div>");
        assert_eq!(plain, "Safe text");
    }
}
