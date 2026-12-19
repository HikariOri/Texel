//! AST -> SectionIr lowering and M3 structural/layout/asset validation.

use crate::assets::AssetStore;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use texel_core::tr;
use texel_core::*;
use texel_parser::citations::parse_citation;
use texel_parser::parse_inline_fragment;
use texel_parser::refs::parse_reference;

const RELATION_KEYS: &[&str] = &[
    "depends-on",
    "related-to",
    "derives-from",
    "generalizes",
    "specializes",
    "illustrates",
    "contradicts",
    "of",
];

/// Borrowed slice of AST blocks belonging to a single logical section.
pub(crate) struct SectionSlice<'a> {
    pub input: Section,
    pub heading: Option<&'a SourceSpan>,
    pub body: &'a [AstNode],
}

fn title_mismatch(span: &SourceSpan, level: u8, actual: &str, expected: &str) -> Diagnostic {
    let mut d = Diagnostic::error(
        "E0105",
        tr!(
            format,
            "H{level} 标题「{actual}」与清单标题「{expected}」不一致",
            "H{level} heading “{actual}” does not match the manifest title “{expected}”",
            "H{level} 見出し「{actual}」がマニフェストのタイトル「{expected}」と一致しません"
        ),
        Some(span.clone()),
    );
    d.reason = Some(DiagnosticReason::TitleMismatch);
    d.hint = Some(tr!(
        format,
        "请将 Markdown 的 H{level} 标题文字改为「{expected}」，或将 Frontmatter 中的 `title` 改为「{actual}」。",
        "Change the Markdown H{level} heading to “{expected}” or set `title` in frontmatter to “{actual}”.",
        "Markdown の H{level} 見出しを「{expected}」に変更するか、Frontmatter の `title` を「{actual}」に変更してください。"
    ));
    d
}

pub fn lower_section(
    slice: SectionSlice<'_>,
    config: &Config,
    project_root: &Path,
    canon_root: &Path,
    assets: &mut AssetStore,
) -> (SectionIr, Vec<Diagnostic>) {
    let section = &slice.input;
    let mut ctx = LowerCtx::new(section, config, project_root, canon_root, assets);
    if slice.heading.is_some() {
        ctx.enter_section();
    }
    let blocks = ctx.lower_blocks(slice.body);
    let sec_ir = SectionIr {
        heading_span: slice.heading.cloned(),
        id: section.id.clone(),
        title: section.title.clone(),
        source: section.source.clone(),
        blocks,
    };
    (sec_ir, ctx.diagnostics)
}

pub struct LowerCtx<'a> {
    section_id: &'a str,
    section_title: &'a str,
    section_source: &'a str,
    config: &'a Config,
    project_root: &'a Path,
    canon_root: &'a Path,
    pub assets: &'a mut AssetStore,
    ordinal: usize,
    seen_h1: bool,
    chapter_layout: bool,
    last_heading_level: u8,
    pub diagnostics: Vec<Diagnostic>,
}

impl<'a> LowerCtx<'a> {
    pub(super) fn enter_section(&mut self) {
        self.last_heading_level = 2;
        self.chapter_layout = true;
    }

    pub fn new(
        section: &'a Section,
        config: &'a Config,
        project_root: &'a Path,
        canon_root: &'a Path,
        assets: &'a mut AssetStore,
    ) -> Self {
        Self {
            section_id: &section.id,
            section_title: &section.title,
            section_source: &section.source,
            config,
            project_root,
            canon_root,
            assets,
            ordinal: 0,
            seen_h1: false,
            last_heading_level: 1,
            chapter_layout: false,
            diagnostics: Vec::new(),
        }
    }

    pub fn next_key(&mut self) -> String {
        let key = format!("{}:{}", self.section_id, self.ordinal);
        self.ordinal += 1;
        key
    }

    pub fn parse_caption_pub(&mut self, text: &str, span: &SourceSpan) -> Vec<Inline> {
        self.parse_caption_inlines(text, span)
    }

    fn lower_inlines(&mut self, inlines: &[Inline]) -> Vec<Inline> {
        let mut out = Vec::with_capacity(inlines.len());
        for inline in inlines {
            match &inline.value {
                InlineKind::Reference { raw } => {
                    if let Err(diag) = parse_reference(raw, &inline.span) {
                        self.diagnostics.push(*diag);
                    }
                    out.push(inline.clone());
                }
                InlineKind::Citation { raw } => {
                    if let Err(diag) = parse_citation(raw, &inline.span) {
                        self.diagnostics.push(*diag);
                    }
                    out.push(inline.clone());
                }
                InlineKind::Image {
                    destination,
                    title,
                    children,
                } => {
                    let lowered_children = self.lower_inlines(children);
                    match self.assets.load_image(
                        self.project_root,
                        self.canon_root,
                        self.section_source,
                        destination,
                        &inline.span,
                    ) {
                        Ok(asset_id) => out.push(Inline {
                            span: inline.span.clone(),
                            value: InlineKind::Image {
                                destination: asset_id,
                                title: title.clone(),
                                children: lowered_children,
                            },
                        }),
                        Err(diag) => self.diagnostics.push(*diag),
                    }
                }
                InlineKind::Emphasis { children } => out.push(Inline {
                    span: inline.span.clone(),
                    value: InlineKind::Emphasis {
                        children: self.lower_inlines(children),
                    },
                }),
                InlineKind::Strong { children } => out.push(Inline {
                    span: inline.span.clone(),
                    value: InlineKind::Strong {
                        children: self.lower_inlines(children),
                    },
                }),
                InlineKind::Strike { children } => out.push(Inline {
                    span: inline.span.clone(),
                    value: InlineKind::Strike {
                        children: self.lower_inlines(children),
                    },
                }),
                InlineKind::Link {
                    destination,
                    title,
                    children,
                } => out.push(Inline {
                    span: inline.span.clone(),
                    value: InlineKind::Link {
                        destination: destination.clone(),
                        title: title.clone(),
                        children: self.lower_inlines(children),
                    },
                }),
                InlineKind::Text { .. }
                | InlineKind::Markup { .. }
                | InlineKind::Code { .. }
                | InlineKind::Math { .. }
                | InlineKind::FootnoteRef { .. }
                | InlineKind::TaskMarker { .. }
                | InlineKind::SoftBreak
                | InlineKind::HardBreak => out.push(inline.clone()),
            }
        }
        out
    }

    fn parse_caption_inlines(&mut self, text: &str, span: &SourceSpan) -> Vec<Inline> {
        if text.trim().is_empty() {
            return Vec::new();
        }
        let (parsed, mut diags) = parse_inline_fragment(&span.source, text, span.start);
        self.diagnostics.append(&mut diags);
        self.lower_inlines(&parsed)
    }

    pub fn lower_blocks(&mut self, nodes: &[AstNode]) -> Vec<BlockIr> {
        let mut out = Vec::with_capacity(nodes.len());
        for node in nodes {
            if let Some(block) = self.lower_block(node) {
                out.push(block);
            }
        }
        out
    }

    fn lower_block(&mut self, node: &AstNode) -> Option<BlockIr> {
        match &node.value {
            Block::Invalid { .. } => None,
            Block::Paragraph { children } => {
                let lowered = self.lower_inlines(children);
                Some(BlockIr {
                    meta: self.plain_meta(&node.span),
                    value: BlockKind::Paragraph { children: lowered },
                })
            }
            Block::Heading {
                level,
                children,
                attrs,
            } => {
                let lowered = self.lower_inlines(children);
                if self.chapter_layout && *level <= 2 {
                    self.diagnostics.push(Diagnostic::error(
                        "E0105",
                        tr!(
                            "章、节标题已由书籍结构提供，节内标题请从 H3 开始",
                            "The book structure supplies chapter and section headings. Start at H3 inside a section.",
                            "章と節の見出しは書籍の構成から生成されます。節内の見出しは H3 から始めてください"
                        ),
                        Some(node.span.clone()),
                    ));
                    return None;
                }
                if *level == 1 {
                    let heading_text = plain_inline_text(&lowered);
                    if self.seen_h1 {
                        self.diagnostics.push(Diagnostic::error(
                            "E0105",
                            tr!(
                                "单页文档不允许多个 H1 标题",
                                "A single-page document can have only one H1 heading",
                                "単一ページの文書で使用できる H1 見出しは 1 つだけです"
                            ),
                            Some(node.span.clone()),
                        ));
                    } else if !self.config.publication.as_ref().is_some_and(|p| p.about)
                        && heading_text.trim() != self.section_title.trim()
                    {
                        self.diagnostics.push(title_mismatch(
                            &node.span,
                            1,
                            heading_text.trim(),
                            self.section_title.trim(),
                        ));
                    }
                    self.seen_h1 = true;
                    self.last_heading_level = 1;
                } else {
                    if *level > self.last_heading_level + 1 {
                        self.diagnostics.push(Diagnostic::error(
                            "E0105",
                            tr!(
                                format,
                                "标题层级不允许跳级（从 H{} 跳至 H{}）",
                                "Skipped heading level from H{} to H{}",
                                "H{} から H{} に見出し階層が飛んでいます",
                                self.last_heading_level,
                                level
                            ),
                            Some(node.span.clone()),
                        ));
                    }
                    self.last_heading_level = *level;
                }
                let id = extract_id(attrs);
                Some(BlockIr {
                    meta: Meta {
                        key: self.next_key(),
                        id: id.map(|(v, _)| v),
                        span: node.span.clone(),
                        title: None,
                        numbered: false,
                        relations: Vec::new(),
                        custom_attrs: BTreeMap::new(),
                    },
                    value: BlockKind::Heading {
                        level: *level,
                        children: lowered,
                    },
                })
            }
            Block::Figure {
                destination,
                alt,
                attrs,
                ..
            } => {
                let asset = self.image_asset(&node.span, destination)?;
                self.lower_standalone_figure(&node.span, asset, alt, attrs, None)
            }
            Block::Container {
                env,
                attrs,
                children,
            } => match env.as_str() {
                "table" => self.lower_named_table(&node.span, attrs, children),
                "embed" => self.lower_embed(&node.span, attrs, children),
                "callout" => self.lower_callout(&node.span, attrs, children),
                "tabs" => self.lower_tabs(&node.span, attrs, children),
                "tab" => {
                    self.diagnostics.push(Diagnostic::error(
                        "E0103",
                        tr!(
                            "::: tab 必须直接放在 :::: tabs 容器内部",
                            "::: tab must be placed directly inside a :::: tabs container",
                            "::: tab は :::: tabs コンテナの直下に配置してください"
                        ),
                        Some(node.span.clone()),
                    ));
                    None
                }
                "figure-group" => self.lower_figure_group(&node.span, attrs, children),
                "bibliography" => self.lower_bibliography(&node.span, children),
                _ => {
                    let id = extract_id(attrs);
                    let title = extract_string_attr(attrs, "title").map(|(s, _)| s);
                    let numbered = extract_bool_attr(attrs, "numbered")
                        .unwrap_or_else(|| self.config.env_default_numbered(env));
                    let relations = extract_relations(attrs);
                    let mut custom_attrs =
                        extract_custom_attrs(attrs, self.config.environments.get(env));
                    if let Some((fold, span)) = extract_string_attr(attrs, "fold") {
                        let fold = fold.to_ascii_lowercase();
                        if !matches!(fold.as_str(), "none" | "open" | "closed") {
                            self.diagnostics.push(Diagnostic::error(
                                "E0103",
                                tr!(
                                    "fold 仅支持 none、open、closed",
                                    "fold accepts none, open or closed",
                                    "fold は none、open、closed のみ使用可能です"
                                ),
                                Some(span),
                            ));
                            return None;
                        }
                        custom_attrs.insert("fold".into(), AttrValue::String(fold));
                    }
                    let key = self.next_key();
                    let body = self.lower_blocks(children);
                    Some(BlockIr {
                        meta: Meta {
                            key,
                            id: id.map(|(v, _)| v),
                            span: node.span.clone(),
                            title,
                            numbered,
                            relations,
                            custom_attrs,
                        },
                        value: BlockKind::Environment {
                            env: env.clone(),
                            body,
                        },
                    })
                }
            },
            Block::DisplayMath { tex, attrs } => {
                let id = extract_id(attrs);
                let title = extract_string_attr(attrs, "title").map(|(v, _)| v);
                let numbered = extract_bool_attr(attrs, "numbered").unwrap_or(true);
                Some(BlockIr {
                    meta: Meta {
                        key: self.next_key(),
                        id: id.map(|(v, _)| v),
                        span: node.span.clone(),
                        title,
                        numbered,
                        relations: Vec::new(),
                        custom_attrs: BTreeMap::new(),
                    },
                    value: BlockKind::Equation { tex: tex.clone() },
                })
            }
            Block::Code { language, text } => Some(BlockIr {
                meta: self.plain_meta(&node.span),
                value: BlockKind::Code {
                    language: language.clone(),
                    text: text.clone(),
                },
            }),
            Block::Table {
                align,
                header,
                rows,
            } => {
                let header = header.iter().map(|c| self.lower_inlines(c)).collect();
                let rows = rows
                    .iter()
                    .map(|r| r.iter().map(|c| self.lower_inlines(c)).collect())
                    .collect();
                Some(BlockIr {
                    meta: Meta {
                        key: self.next_key(),
                        id: None,
                        span: node.span.clone(),
                        title: None,
                        numbered: true,
                        relations: Vec::new(),
                        custom_attrs: BTreeMap::new(),
                    },
                    value: BlockKind::Table {
                        caption: Vec::new(),
                        align: align.clone(),
                        header,
                        rows,
                        style: None,
                    },
                })
            }
            Block::List { start, items } => {
                let key = self.next_key();
                let lowered_items = items.iter().map(|item| self.lower_blocks(item)).collect();
                Some(BlockIr {
                    meta: Meta {
                        key,
                        id: None,
                        span: node.span.clone(),
                        title: None,
                        numbered: false,
                        relations: Vec::new(),
                        custom_attrs: BTreeMap::new(),
                    },
                    value: BlockKind::List {
                        start: *start,
                        items: lowered_items,
                    },
                })
            }
            Block::Quote { children } => {
                let key = self.next_key();
                let lowered = self.lower_blocks(children);
                Some(BlockIr {
                    meta: Meta {
                        key,
                        id: None,
                        span: node.span.clone(),
                        title: None,
                        numbered: false,
                        relations: Vec::new(),
                        custom_attrs: BTreeMap::new(),
                    },
                    value: BlockKind::Quote { children: lowered },
                })
            }
            Block::Callout {
                callout_kind,
                title,
                fold,
                children,
            } => {
                let key = self.next_key();
                let lowered_title = self.lower_inlines(title);
                let title_plain = if lowered_title.is_empty() {
                    Some(
                        callout_kind
                            .default_label(&self.config.project.language)
                            .to_owned(),
                    )
                } else {
                    Some(plain_inline_text(&lowered_title))
                };
                let lowered = self.lower_blocks(children);
                Some(BlockIr {
                    meta: Meta {
                        key,
                        id: None,
                        span: node.span.clone(),
                        title: title_plain,
                        numbered: false,
                        relations: Vec::new(),
                        custom_attrs: BTreeMap::new(),
                    },
                    value: BlockKind::Callout {
                        callout_kind: *callout_kind,
                        title: lowered_title,
                        fold: *fold,
                        children: lowered,
                    },
                })
            }
            Block::Footnote { name, children } => {
                let key = self.next_key();
                let lowered = self.lower_blocks(children);
                Some(BlockIr {
                    meta: Meta {
                        key,
                        id: None,
                        span: node.span.clone(),
                        title: None,
                        numbered: false,
                        relations: Vec::new(),
                        custom_attrs: BTreeMap::new(),
                    },
                    value: BlockKind::Footnote {
                        name: name.clone(),
                        children: lowered,
                    },
                })
            }
            Block::ThematicBreak => Some(BlockIr {
                meta: self.plain_meta(&node.span),
                value: BlockKind::ThematicBreak,
            }),
        }
    }

    fn lower_named_table(
        &mut self,
        span: &SourceSpan,
        attrs: &[Attr],
        children: &[AstNode],
    ) -> Option<BlockIr> {
        if children.len() != 1 {
            self.diagnostics.push(Diagnostic::error(
                "E0103",
                tr!(
                    "::: table 容器必须且仅能包含一个 GFM 表格，不允许额外正文",
                    "A ::: table container must contain exactly one GFM table and no other text",
                    "::: table コンテナには GFM 表を 1 つだけ置き、他の本文は入れないでください"
                ),
                Some(span.clone()),
            ));
            return None;
        }
        let Block::Table {
            align,
            header,
            rows,
        } = &children[0].value
        else {
            self.diagnostics.push(Diagnostic::error(
                "E0103",
                tr!(
                    "::: table 容器内部必须是一个 GFM 表格",
                    "A ::: table container requires a GFM table",
                    "::: table コンテナには GFM 表が必要です"
                ),
                Some(children[0].span.clone()),
            ));
            return None;
        };
        let id = extract_id(attrs);
        let numbered = extract_bool_attr(attrs, "numbered").unwrap_or(true);
        let relations = extract_relations(attrs);
        let style = match extract_string_attr(attrs, "style") {
            Some((raw, sspan)) => match TableStyle::parse(&raw) {
                Some(parsed) => Some(parsed),
                None => {
                    let mut diag = Diagnostic::error(
                        "E0103",
                        tr!(
                            format,
                            "未知的表格样式：{raw}",
                            "Unknown table style: {raw}",
                            "未知のテーブルスタイルです：{raw}"
                        ),
                        Some(sspan),
                    );
                    diag.hint = Some(tr!(
                        format,
                        "支持的表格样式：{}",
                        "Supported table styles: {}",
                        "対応しているテーブルスタイル：{}",
                        TableStyle::VALID_NAMES
                    ));
                    self.diagnostics.push(diag);
                    return None;
                }
            },
            None => None,
        };
        let (caption_inlines, caption_plain) = match extract_string_attr(attrs, "caption") {
            Some((raw, cspan)) => {
                let inlines = self.parse_caption_inlines(&raw, &cspan);
                let plain = plain_inline_text(&inlines);
                (inlines, Some(plain))
            }
            None => (Vec::new(), None),
        };
        let header = header.iter().map(|c| self.lower_inlines(c)).collect();
        let rows = rows
            .iter()
            .map(|r| r.iter().map(|c| self.lower_inlines(c)).collect())
            .collect();
        Some(BlockIr {
            meta: Meta {
                key: self.next_key(),
                id: id.map(|(v, _)| v),
                span: span.clone(),
                title: caption_plain,
                numbered,
                relations,
                custom_attrs: BTreeMap::new(),
            },
            value: BlockKind::Table {
                caption: caption_inlines,
                align: align.clone(),
                header,
                rows,
                style,
            },
        })
    }

    fn lower_callout(
        &mut self,
        span: &SourceSpan,
        attrs: &[Attr],
        children: &[AstNode],
    ) -> Option<BlockIr> {
        let Some((raw_type, type_span)) = extract_string_attr(attrs, "type") else {
            let mut diag = Diagnostic::error(
                "E0103",
                tr!(
                    "::: callout 必须指定 type 属性",
                    "::: callout requires a type attribute",
                    "::: callout には type 属性が必要です"
                ),
                Some(span.clone()),
            );
            diag.hint = Some(tr!(
                format,
                "支持的 Callout 类型：{}",
                "Supported callout types: {}",
                "対応している Callout 種別：{}",
                CalloutKind::VALID_NAMES
            ));
            self.diagnostics.push(diag);
            return None;
        };
        let Some(callout_kind) = CalloutKind::parse(&raw_type) else {
            let mut diag = Diagnostic::error(
                "E0103",
                tr!(
                    format,
                    "未知的 Callout 类型：{raw_type}",
                    "Unknown callout type: {raw_type}",
                    "未知の Callout 種別です：{raw_type}"
                ),
                Some(type_span),
            );
            diag.hint = Some(tr!(
                format,
                "支持的 Callout 类型：{}",
                "Supported callout types: {}",
                "対応している Callout 種別：{}",
                CalloutKind::VALID_NAMES
            ));
            self.diagnostics.push(diag);
            return None;
        };
        let fold = match extract_string_attr(attrs, "fold") {
            None => CalloutFold::None,
            Some((raw_fold, fold_span)) => match raw_fold.trim().to_ascii_lowercase().as_str() {
                "none" => CalloutFold::None,
                "open" => CalloutFold::Open,
                "closed" => CalloutFold::Closed,
                _ => {
                    let mut diag = Diagnostic::error(
                        "E0103",
                        tr!(
                            format,
                            "无效的 Callout 折叠属性 fold=\"{raw_fold}\"",
                            "Invalid callout fold value \"{raw_fold}\"",
                            "無効な Callout 折りたたみ設定 fold=\"{raw_fold}\" です"
                        ),
                        Some(fold_span),
                    );
                    diag.hint = Some(
                        tr!(
                            "可选值：none、open 或 closed",
                            "Allowed values: none, open, or closed",
                            "指定できる値：none、open、closed"
                        )
                        .to_owned(),
                    );
                    self.diagnostics.push(diag);
                    return None;
                }
            },
        };
        let id = extract_id(attrs);
        let relations = extract_relations(attrs);
        let (title_inlines, title_plain) = match extract_string_attr(attrs, "title") {
            Some((raw, tspan)) => {
                let inlines = self.parse_caption_inlines(&raw, &tspan);
                let plain = plain_inline_text(&inlines);
                (inlines, Some(plain))
            }
            None => (
                Vec::new(),
                Some(
                    callout_kind
                        .default_label(&self.config.project.language)
                        .to_owned(),
                ),
            ),
        };
        let key = self.next_key();
        let lowered = self.lower_blocks(children);
        Some(BlockIr {
            meta: Meta {
                key,
                id: id.map(|(v, _)| v),
                span: span.clone(),
                title: title_plain,
                numbered: false,
                relations,
                custom_attrs: BTreeMap::new(),
            },
            value: BlockKind::Callout {
                callout_kind,
                title: title_inlines,
                fold,
                children: lowered,
            },
        })
    }

    fn lower_tabs(
        &mut self,
        span: &SourceSpan,
        attrs: &[Attr],
        children: &[AstNode],
    ) -> Option<BlockIr> {
        let sync = match extract_string_attr(attrs, "sync") {
            None => None,
            Some((raw, sspan)) => {
                let trimmed = raw.trim();
                if trimmed.is_empty() {
                    self.diagnostics.push(Diagnostic::error(
                        "E0103",
                        tr!(
                            "tabs 的 sync 属性不能为空",
                            "tabs `sync` attribute cannot be empty",
                            "tabs の sync 属性は空にできません"
                        ),
                        Some(sspan),
                    ));
                    return None;
                }
                Some(trimmed.to_owned())
            }
        };

        if children.is_empty() {
            self.diagnostics.push(Diagnostic::error(
                "E0103",
                tr!(
                    ":::: tabs 至少需要包含一个 ::: tab 子块",
                    ":::: tabs must contain at least one ::: tab block",
                    ":::: tabs には 1 つ以上の ::: tab ブロックが必要です"
                ),
                Some(span.clone()),
            ));
            return None;
        }

        let mut items: Vec<TabItem> = Vec::new();
        let mut plain_titles: Vec<String> = Vec::new();
        let mut had_error = false;

        for child in children {
            match &child.value {
                Block::Container {
                    env,
                    attrs: tab_attrs,
                    children: tab_children,
                } if env == "tab" => {
                    let Some((raw_title, tspan)) = extract_string_attr(tab_attrs, "title") else {
                        self.diagnostics.push(Diagnostic::error(
                            "E0103",
                            tr!(
                                "::: tab 必须指定非空的 title 属性",
                                "::: tab requires a non-empty `title` attribute",
                                "::: tab には空でない title 属性が必要です"
                            ),
                            Some(child.span.clone()),
                        ));
                        had_error = true;
                        continue;
                    };
                    if raw_title.trim().is_empty() {
                        self.diagnostics.push(Diagnostic::error(
                            "E0103",
                            tr!(
                                "::: tab 的 title 属性不能为空",
                                "::: tab `title` attribute cannot be empty",
                                "::: tab の title 属性は空にできません"
                            ),
                            Some(tspan),
                        ));
                        had_error = true;
                        continue;
                    }
                    let title_inlines = self.parse_caption_inlines(&raw_title, &tspan);
                    let plain_title = plain_inline_text(&title_inlines).trim().to_owned();
                    let tab_key = match extract_string_attr(tab_attrs, "key") {
                        None => plain_title.clone(),
                        Some((k, kspan)) => {
                            let kt = k.trim();
                            if kt.is_empty() {
                                self.diagnostics.push(Diagnostic::error(
                                    "E0103",
                                    tr!(
                                        "::: tab 的 key 属性不能为空",
                                        "::: tab `key` attribute cannot be empty",
                                        "::: tab の key 属性は空にできません"
                                    ),
                                    Some(kspan),
                                ));
                                had_error = true;
                                continue;
                            }
                            kt.to_owned()
                        }
                    };
                    let lowered_body = self.lower_blocks(tab_children);
                    plain_titles.push(plain_title);
                    items.push(TabItem {
                        key: tab_key,
                        title: title_inlines,
                        children: lowered_body,
                    });
                }
                _ => {
                    self.diagnostics.push(Diagnostic::error(
                        "E0103",
                        tr!(
                            ":::: tabs 内部只允许直接包含 ::: tab 子块",
                            ":::: tabs may only contain direct ::: tab child blocks",
                            ":::: tabs の直下には ::: tab ブロックのみ配置できます"
                        ),
                        Some(child.span.clone()),
                    ));
                    had_error = true;
                }
            }
        }

        if had_error || items.is_empty() {
            return None;
        }

        let default_index = match attrs.iter().find(|a| a.key == "default") {
            None => 0,
            Some(attr) => match &attr.value {
                AttrValue::Int(n) => {
                    if let Ok(index) = usize::try_from(*n)
                        && index < items.len()
                    {
                        index
                    } else {
                        self.diagnostics.push(Diagnostic::error(
                            "E0103",
                            tr!(
                                format,
                                "tabs 的 default={n} 超出范围（应为 0..{}，不含上限）",
                                "tabs default={n} is out of range (expected 0..{}, exclusive)",
                                "tabs の default={n} が範囲外です（0..{}、上限を除く）",
                                items.len()
                            ),
                            Some(attr.span.clone()),
                        ));
                        return None;
                    }
                }
                AttrValue::String(s) => {
                    let needle = s.trim();
                    if let Some(pos) = items
                        .iter()
                        .zip(plain_titles.iter())
                        .position(|(it, pt)| it.key == needle || pt == needle)
                    {
                        pos
                    } else {
                        self.diagnostics.push(Diagnostic::error(
                            "E0103",
                            tr!(
                                format,
                                "tabs 的 default=\"{needle}\" 未匹配任何 tab 的 key 或 title",
                                "tabs default=\"{needle}\" does not match any tab key or title",
                                "tabs の default=\"{needle}\" に一致する tab の key または title がありません"
                            ),
                            Some(attr.span.clone()),
                        ));
                        return None;
                    }
                }
                _ => 0,
            },
        };

        let id = extract_id(attrs);
        let relations = extract_relations(attrs);
        let key = self.next_key();
        Some(BlockIr {
            meta: Meta {
                key,
                id: id.map(|(v, _)| v),
                span: span.clone(),
                title: plain_titles.first().cloned(),
                numbered: false,
                relations,
                custom_attrs: BTreeMap::new(),
            },
            value: BlockKind::Tabs {
                sync,
                default_index,
                items,
            },
        })
    }

    fn lower_embed(
        &mut self,
        span: &SourceSpan,
        attrs: &[Attr],
        children: &[AstNode],
    ) -> Option<BlockIr> {
        let kind = extract_string_attr(attrs, "type");
        let src = extract_string_attr(attrs, "src");
        let (Some(kind), Some((path, location))) = (kind.as_ref().map(|(s, _)| s.as_str()), src)
        else {
            self.diagnostics.push(Diagnostic::error(
                "E0103",
                tr!(
                    "embed 需要 type 和 src 属性",
                    "embed requires type and src",
                    "embed には type と src が必要です"
                ),
                Some(span.clone()),
            ));
            return None;
        };
        if !children.is_empty() || path.trim().is_empty() {
            self.diagnostics.push(Diagnostic::error(
                "E0103",
                tr!(
                    "embed 的 src 不能为空，块内不能有正文",
                    "Provide a nonempty src and leave the embed body empty",
                    "src にパスを指定し、embed の本文は空にしてください"
                ),
                Some(span.clone()),
            ));
            return None;
        }
        if kind != "video" {
            let title = extract_string_attr(attrs, "title")
                .map(|(s, _)| s)
                .unwrap_or_default();
            let Some(embed) = remote_embed(kind, &path).filter(|_| {
                !title.trim().is_empty() && extract_string_attr(attrs, "poster").is_none()
            }) else {
                self.diagnostics.push(Diagnostic::error("E0103", tr!(
                    "交互媒体需要有效的类型、来源和非空标题，不能指定 poster",
                    "Remote embeds require a valid type, source and title, without poster",
                    "外部メディアには有効な種類、ソース、タイトルが必要です。poster は指定できません"
                ),Some(location)));
                return None;
            };
            return self.lower_standalone_figure(span, String::new(), &title, attrs, Some(embed));
        }
        let resolve = |dest: &str, pos: &SourceSpan| {
            crate::assets::resolve_source_relative_posix(self.section_source, dest)
                .ok()
                .filter(|p| !crate::fs_safe::paths_overlap(p, &self.config.project.output))
                .ok_or_else(|| {
                    Box::new(Diagnostic::error(
                        "E0702",
                        tr!(
                            format,
                            "嵌入资源路径非法或与输出目录重叠：{dest}",
                            "Invalid embed path or output overlap ({dest})",
                            "埋め込みパスが無効か出力先と重複しています（{dest}）"
                        ),
                        Some(pos.clone()),
                    ))
                })
        };
        let rel = resolve(&path, &location)
            .map_err(|d| self.diagnostics.push(*d))
            .ok()?;
        let asset = self
            .assets
            .load_video(self.project_root, self.canon_root, &rel, &location)
            .map_err(|d| self.diagnostics.push(*d))
            .ok()?;
        let poster = match extract_string_attr(attrs, "poster") {
            Some((dest, pos)) => {
                resolve(&dest, &pos)
                    .map_err(|d| self.diagnostics.push(*d))
                    .ok()?;
                Some(self.image_asset(&pos, &dest)?)
            }
            None => None,
        };
        let title = extract_string_attr(attrs, "title")
            .map(|(s, _)| s)
            .unwrap_or_default();
        self.lower_standalone_figure(span, asset, &title, attrs, Some(Embed::Video { poster }))
    }

    fn lower_standalone_figure(
        &mut self,
        span: &SourceSpan,
        asset: String,
        alt: &str,
        attrs: &[Attr],
        embed: Option<Embed>,
    ) -> Option<BlockIr> {
        let fig = self.lower_figure_ir(span, asset, alt, attrs, false, true)?;
        Some(BlockIr {
            meta: fig.meta,
            value: BlockKind::Figure {
                embed,
                asset: fig.asset,
                alt: fig.alt,
                caption: fig.caption,
                layout: fig.layout,
            },
        })
    }

    fn image_asset(&mut self, span: &SourceSpan, destination: &str) -> Option<String> {
        self.assets
            .load_image(
                self.project_root,
                self.canon_root,
                self.section_source,
                destination,
                span,
            )
            .map_err(|d| self.diagnostics.push(*d))
            .ok()
    }

    fn lower_figure_ir(
        &mut self,
        span: &SourceSpan,
        asset: String,
        alt: &str,
        attrs: &[Attr],
        in_group: bool,
        default_num: bool,
    ) -> Option<FigureIr> {
        let id = extract_id(attrs);
        let numbered = extract_bool_attr(attrs, "numbered").unwrap_or(default_num);
        let relations = extract_relations(attrs);

        let width = match extract_string_attr(attrs, "width") {
            Some((w, wspan)) => match parse_width_percent(&w) {
                Ok(v) => Some(v),
                Err(msg) => {
                    self.diagnostics
                        .push(Diagnostic::error("E0701", msg, Some(wspan)));
                    None
                }
            },
            None => None,
        };
        let align = match extract_string_attr(attrs, "align") {
            Some((a, aspan)) => match a.as_str() {
                "left" => Some(FigureAlign::Left),
                "center" => Some(FigureAlign::Center),
                "right" => Some(FigureAlign::Right),
                _ => {
                    self.diagnostics.push(Diagnostic::error(
                        "E0701",
                        tr!(
                            format,
                            "图片 align 仅支持 left/center/right：{a}",
                            "Image align must be left, center or right ({a})",
                            "画像の align は left、center、right のいずれかにしてください（{a}）"
                        ),
                        Some(aspan),
                    ));
                    None
                }
            },
            None => None,
        };
        let area = match extract_string_attr(attrs, "area") {
            Some((area_name, aspan)) => {
                if !in_group {
                    self.diagnostics.push(Diagnostic::error(
                        "E0701",
                        tr!(
                            "area 属性仅允许用于 figure-group 内的子图",
                            "Only images inside figure-group can use area",
                            "area は figure-group 内の子図にのみ指定できます"
                        ),
                        Some(aspan),
                    ));
                    None
                } else if !valid_area_name(&area_name) {
                    self.diagnostics.push(Diagnostic::error(
                        "E0701",
                        tr!(
                            format,
                            "非法区域名称：{area_name}",
                            "Invalid area name {area_name}",
                            "領域名 {area_name} が無効です"
                        ),
                        Some(aspan),
                    ));
                    None
                } else {
                    Some(area_name)
                }
            }
            None => None,
        };

        let (caption, title) = match extract_string_attr(attrs, "caption") {
            Some((raw, cspan)) => {
                let inlines = self.parse_caption_inlines(&raw, &cspan);
                let plain = plain_inline_text(&inlines);
                (inlines, (!plain.trim().is_empty()).then_some(plain))
            }
            None => {
                let inlines = self.parse_caption_inlines(alt, span);
                let plain = plain_inline_text(&inlines);
                (inlines, (!plain.trim().is_empty()).then_some(plain))
            }
        };

        Some(FigureIr {
            meta: Meta {
                key: self.next_key(),
                id: id.map(|(v, _)| v),
                span: span.clone(),
                title,
                numbered,
                relations,
                custom_attrs: BTreeMap::new(),
            },
            asset,
            alt: alt.to_owned(),
            caption,
            layout: FigureLayout { width, align, area },
        })
    }

    fn lower_figure_group(
        &mut self,
        span: &SourceSpan,
        attrs: &[Attr],
        children: &[AstNode],
    ) -> Option<BlockIr> {
        let id = extract_id(attrs);
        let numbered = extract_bool_attr(attrs, "numbered").unwrap_or(true);
        let relations = extract_relations(attrs);
        let key = self.next_key();

        let cols_attr = attrs.iter().find(|a| a.key == "columns");
        let layout_attr = attrs.iter().find(|a| a.key == "layout");
        if cols_attr.is_some() && layout_attr.is_some() {
            self.diagnostics.push(Diagnostic::error(
                "E0701",
                tr!(
                    "figure-group 不能同时指定 columns 与 layout",
                    "A figure-group cannot specify both columns and layout",
                    "figure-group に columns と layout は同時に指定できません"
                ),
                Some(span.clone()),
            ));
        }
        let explicit_columns = match cols_attr.or(layout_attr) {
            Some(a) => match parse_columns_attr(&a.value) {
                Ok(c) => Some(c),
                Err(msg) => {
                    self.diagnostics
                        .push(Diagnostic::error("E0701", msg, Some(a.span.clone())));
                    None
                }
            },
            None => None,
        };

        let gap_px = match extract_string_attr(attrs, "gap") {
            Some((raw, gspan)) => match parse_gap_px(&raw) {
                Ok(px) => px,
                Err(msg) => {
                    self.diagnostics
                        .push(Diagnostic::error("E0701", msg, Some(gspan)));
                    16
                }
            },
            None => 16,
        };

        let parsed_areas = match extract_string_attr(attrs, "areas") {
            Some((raw, aspan)) => match parse_and_validate_areas(&raw, explicit_columns.as_deref())
            {
                Ok(grid) => Some(grid),
                Err(msg) => {
                    self.diagnostics
                        .push(Diagnostic::error("E0701", msg, Some(aspan)));
                    None
                }
            },
            None => None,
        };

        let mut figures = Vec::new();
        for child in children {
            match &child.value {
                Block::Figure {
                    destination,
                    alt,
                    attrs: f_attrs,
                    ..
                } => {
                    if let Some(asset) = self.image_asset(&child.span, destination)
                        && let Some(fig) =
                            self.lower_figure_ir(&child.span, asset, alt, f_attrs, true, numbered)
                    {
                        figures.push(fig);
                    }
                }
                Block::Invalid { .. } => {}
                _ => {
                    self.diagnostics.push(Diagnostic::error(
                        "E0701",
                        tr!(
                            "figure-group 内仅允许包含独立图片行",
                            "A figure-group accepts only standalone image lines",
                            "figure-group 内には画像のみを 1 行に 1 つずつ配置してください"
                        ),
                        Some(child.span.clone()),
                    ));
                }
            }
        }

        if figures.is_empty() {
            self.diagnostics.push(Diagnostic::error(
                "E0701",
                tr!(
                    "figure-group 至少需要一张图片",
                    "A figure-group needs at least one image",
                    "figure-group には少なくとも 1 つの画像が必要です"
                ),
                Some(span.clone()),
            ));
        }

        if let Some(grid) = &parsed_areas {
            let mut declared: BTreeSet<&str> = BTreeSet::new();
            for row in grid {
                for cell in row {
                    declared.insert(cell.as_str());
                }
            }
            let mut used: BTreeSet<&str> = BTreeSet::new();
            for fig in &figures {
                match &fig.layout.area {
                    Some(area_name) => {
                        if !declared.contains(area_name.as_str()) {
                            self.diagnostics.push(Diagnostic::error(
                                "E0701",
                                tr!(
                                    format,
                                    "子图引用的区域 \"{area_name}\" 未在 areas 中声明",
                                    "Image area \"{area_name}\" is missing from areas",
                                    "子図の領域 \"{area_name}\" が areas に宣言されていません"
                                ),
                                Some(fig.meta.span.clone()),
                            ));
                        } else if !used.insert(area_name.as_str()) {
                            self.diagnostics.push(Diagnostic::error(
                                "E0701",
                                tr!(
                                    format,
                                    "figure-group 区域 \"{area_name}\" 被多个子图重复占用",
                                    "Multiple images use area \"{area_name}\" in this figure-group",
                                    "figure-group 内の複数の子図が領域 \"{area_name}\" を使用しています"
                                ),
                                Some(fig.meta.span.clone()),
                            ));
                        }
                    }
                    None => {
                        self.diagnostics.push(Diagnostic::error(
                            "E0701",
                            tr!(
                                "指定 areas 时，figure-group 内每张子图必须声明 area 属性",
                                "When areas is set, every image in figure-group needs an area",
                                "areas を指定した場合、figure-group の各子図に area が必要です"
                            ),
                            Some(fig.meta.span.clone()),
                        ));
                    }
                }
            }
            for unused in declared.difference(&used) {
                self.diagnostics.push(Diagnostic::error(
                    "E0701",
                    tr!(
                        format,
                        "figure-group 存在未使用的 areas 区域：{unused}",
                        "Unused figure-group areas ({unused})",
                        "figure-group に未使用の領域があります（{unused}）"
                    ),
                    Some(span.clone()),
                ));
            }
        } else if extract_string_attr(attrs, "areas").is_none() {
            for fig in &figures {
                if fig.layout.area.is_some() {
                    self.diagnostics.push(Diagnostic::error(
                        "E0701",
                        tr!(
                            "未声明 areas 时，子图不能指定 area 属性",
                            "Declare areas before assigning an area to an image",
                            "子図に area を指定するには areas の宣言が必要です"
                        ),
                        Some(fig.meta.span.clone()),
                    ));
                }
            }
        }

        let columns = explicit_columns.unwrap_or_else(|| {
            if let Some(grid) = &parsed_areas {
                vec!["1fr".to_owned(); grid[0].len()]
            } else {
                vec!["1fr".to_owned(); figures.len().clamp(1, 6)]
            }
        });

        let (caption, title) = match extract_string_attr(attrs, "caption") {
            Some((raw, cspan)) => {
                let inlines = self.parse_caption_inlines(&raw, &cspan);
                let plain = plain_inline_text(&inlines);
                (inlines, (!plain.trim().is_empty()).then_some(plain))
            }
            None => (Vec::new(), None),
        };

        Some(BlockIr {
            meta: Meta {
                key,
                id: id.map(|(v, _)| v),
                span: span.clone(),
                title,
                numbered,
                relations,
                custom_attrs: BTreeMap::new(),
            },
            value: BlockKind::FigureGroup {
                caption,
                layout: GridLayout {
                    columns,
                    areas: parsed_areas,
                    gap_px,
                },
                figures,
            },
        })
    }

    fn lower_bibliography(&mut self, span: &SourceSpan, children: &[AstNode]) -> Option<BlockIr> {
        if !children.is_empty() {
            self.diagnostics.push(Diagnostic::error(
                "E0103",
                tr!(
                    "::: bibliography 块必须为空，不能包含正文内容",
                    "A ::: bibliography block must be empty",
                    "::: bibliography ブロックは空にしてください"
                ),
                Some(span.clone()),
            ));
            return None;
        }
        Some(BlockIr {
            meta: self.plain_meta(span),
            value: BlockKind::Bibliography,
        })
    }

    fn plain_meta(&mut self, span: &SourceSpan) -> Meta {
        Meta {
            key: self.next_key(),
            id: None,
            span: span.clone(),
            title: None,
            numbered: false,
            relations: Vec::new(),
            custom_attrs: BTreeMap::new(),
        }
    }
}

fn extract_custom_attrs(
    attrs: &[Attr],
    custom_env: Option<&EnvironmentConfig>,
) -> BTreeMap<String, AttrValue> {
    let mut out = BTreeMap::new();
    let Some(cfg) = custom_env else {
        return out;
    };
    for attr in attrs {
        if cfg.attributes.contains_key(&attr.key) {
            out.insert(attr.key.clone(), attr.value.clone());
        }
    }
    out
}

fn parse_width_percent(raw: &str) -> Result<u8, String> {
    let num_str = raw.trim().strip_suffix('%').ok_or_else(|| {
        tr!(
            format,
            "图片 width 必须为 1%–100% 百分比：{raw}",
            "Image width must be a percentage from 1% to 100% ({raw})",
            "画像の width は 1%～100% で指定してください（{raw}）"
        )
    })?;
    let val: u8 = num_str.parse().map_err(|_| {
        tr!(
            format,
            "图片 width 必须为 1%–100% 整数百分比：{raw}",
            "Image width must be an integer percentage from 1% to 100% ({raw})",
            "画像の width は 1%～100% の整数で指定してください（{raw}）"
        )
    })?;
    if !(1..=100).contains(&val) {
        return Err(tr!(
            format,
            "图片 width 超出 1%–100% 范围：{raw}",
            "Image width is outside 1%–100% ({raw})",
            "画像の width が 1%～100% の範囲外です（{raw}）"
        ));
    }
    Ok(val)
}

fn parse_gap_px(raw: &str) -> Result<u8, String> {
    let num_str = raw.trim().strip_suffix("px").ok_or_else(|| {
        tr!(
            format,
            "figure-group gap 必须为 0px–64px：{raw}",
            "figure-group gap must be 0px–64px ({raw})",
            "figure-group の gap は 0px～64px にしてください（{raw}）"
        )
    })?;
    let val: u8 = num_str.parse().map_err(|_| {
        tr!(
            format,
            "figure-group gap 必须为 0–64 整数像素：{raw}",
            "figure-group gap must be an integer from 0 to 64 pixels ({raw})",
            "figure-group の gap は 0～64 ピクセルの整数で指定してください（{raw}）"
        )
    })?;
    if val > 64 {
        return Err(tr!(
            format,
            "figure-group gap 超出 0–64px 范围：{raw}",
            "figure-group gap is outside 0px–64px ({raw})",
            "figure-group の gap が 0px～64px の範囲外です（{raw}）"
        ));
    }
    Ok(val)
}

fn parse_columns_attr(val: &AttrValue) -> Result<Vec<String>, String> {
    match val {
        AttrValue::Int(n) => {
            if !(1..=6).contains(n) {
                return Err(tr!(
                    format,
                    "columns 整数必须在 1–6 之间：{n}",
                    "Integer columns must be between 1 and 6 ({n})",
                    "columns の整数値は 1～6 にしてください（{n}）"
                ));
            }
            Ok(vec!["1fr".to_owned(); *n as usize])
        }
        AttrValue::String(s) => {
            let trimmed = s.trim();
            if let Ok(n) = trimmed.parse::<usize>() {
                if !(1..=6).contains(&n) {
                    return Err(tr!(
                        format,
                        "columns 整数必须在 1–6 之间：{n}",
                        "Integer columns must be between 1 and 6 ({n})",
                        "columns の整数値は 1～6 にしてください（{n}）"
                    ));
                }
                return Ok(vec!["1fr".to_owned(); n]);
            }
            let tokens: Vec<&str> = trimmed.split_whitespace().collect();
            if tokens.is_empty() || tokens.len() > 6 {
                return Err(tr!(
                    format,
                    "columns 权重数量必须在 1–6 之间：{s}",
                    "Specify 1 to 6 column weights ({s})",
                    "columns の重みは 1～6 個指定してください（{s}）"
                ));
            }
            let mut cols = Vec::with_capacity(tokens.len());
            for tok in tokens {
                let Some(num_part) = tok.strip_suffix("fr") else {
                    return Err(tr!(
                        format,
                        "columns 仅支持整数或正数 fr 权重：{s}",
                        "Use an integer or positive fr weights for columns ({s})",
                        "columns は整数または正の fr 値で指定してください（{s}）"
                    ));
                };
                let parsed: f64 = num_part.parse().map_err(|_| {
                    tr!(
                        format,
                        "无效 fr 权重：{tok}",
                        "Invalid fr weight {tok}",
                        "fr の重み {tok} が無効です"
                    )
                })?;
                if !parsed.is_finite() || parsed <= 0.0 {
                    return Err(tr!(
                        format,
                        "fr 权重必须为正数：{tok}",
                        "fr weights must be positive ({tok})",
                        "fr の重みは正の値にしてください（{tok}）"
                    ));
                }
                cols.push(tok.to_owned());
            }
            Ok(cols)
        }
        AttrValue::Bool(_) => Err(tr!(
            "columns 类型必须为整数或字符串",
            "columns must be an integer or string",
            "columns には整数または文字列を指定してください"
        )
        .into()),
    }
}

fn valid_area_name(name: &str) -> bool {
    name.as_bytes().first().is_some_and(u8::is_ascii_alphabetic)
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

fn parse_and_validate_areas(
    raw: &str,
    explicit_columns: Option<&[String]>,
) -> Result<Vec<Vec<String>>, String> {
    let mut grid: Vec<Vec<String>> = Vec::new();
    for row_raw in raw.split(';') {
        let trimmed = row_raw.trim();
        if trimmed.is_empty() {
            return Err(tr!(
                "areas 不能包含空行",
                "areas cannot contain empty rows",
                "areas に空行は使用できません"
            )
            .into());
        }
        let cells: Vec<String> = trimmed.split_whitespace().map(String::from).collect();
        if cells.is_empty() || cells.len() > 6 {
            return Err(tr!(
                "areas 每行列数必须在 1–6 之间",
                "Each row in areas must have 1 to 6 columns",
                "areas の各行は 1～6 列にしてください"
            )
            .into());
        }
        for cell in &cells {
            if !valid_area_name(cell) {
                return Err(tr!(
                    format,
                    "areas 包含非法区域名：{cell}",
                    "Invalid area name {cell} in areas",
                    "areas の領域名 {cell} が無効です"
                ));
            }
        }
        grid.push(cells);
    }
    if grid.is_empty() {
        return Err(tr!(
            "areas 不能为空",
            "areas cannot be empty",
            "areas は空にできません"
        )
        .into());
    }
    let width = grid[0].len();
    if grid.iter().any(|r| r.len() != width) {
        return Err(tr!(
            "areas 每行列数必须一致",
            "All rows in areas must have the same number of columns",
            "areas の各行の列数を揃えてください"
        )
        .into());
    }
    if let Some(cols) = explicit_columns
        && cols.len() != width
    {
        return Err(tr!(
            format,
            "areas 列数（{width}）与 columns 列数（{}）不一致",
            "The width of areas ({width}) differs from columns ({})",
            "areas の列数（{width}）が columns の列数（{}）と一致しません",
            cols.len()
        ));
    }

    let mut bounds: BTreeMap<&str, (usize, usize, usize, usize)> = BTreeMap::new();
    for (r, row) in grid.iter().enumerate() {
        for (c, name) in row.iter().enumerate() {
            bounds
                .entry(name.as_str())
                .and_modify(|b| {
                    b.0 = b.0.min(r);
                    b.1 = b.1.max(r);
                    b.2 = b.2.min(c);
                    b.3 = b.3.max(c);
                })
                .or_insert((r, r, c, c));
        }
    }
    for (name, (r0, r1, c0, c1)) in bounds {
        for row in &grid[r0..=r1] {
            for cell in &row[c0..=c1] {
                if cell != name {
                    return Err(tr!(
                        format,
                        "areas 区域 \"{name}\" 不是连续矩形",
                        "Area \"{name}\" must form a contiguous rectangle",
                        "領域 \"{name}\" は連続した長方形にしてください"
                    ));
                }
            }
        }
    }
    Ok(grid)
}

pub(super) fn extract_id(attrs: &[Attr]) -> Option<(String, SourceSpan)> {
    extract_string_attr(attrs, "id")
}

fn extract_string_attr(attrs: &[Attr], key: &str) -> Option<(String, SourceSpan)> {
    attrs.iter().find_map(|a| {
        if a.key == key
            && let AttrValue::String(s) = &a.value
        {
            return Some((s.clone(), a.span.clone()));
        }
        None
    })
}

fn extract_bool_attr(attrs: &[Attr], key: &str) -> Option<bool> {
    attrs.iter().find_map(|a| {
        if a.key == key
            && let AttrValue::Bool(b) = a.value
        {
            return Some(b);
        }
        None
    })
}

fn extract_relations(attrs: &[Attr]) -> Vec<Relation> {
    let mut relations = Vec::new();
    for attr in attrs {
        if RELATION_KEYS.contains(&attr.key.as_str())
            && let AttrValue::String(raw) = &attr.value
        {
            let kind = attr.key.replace('-', "_");
            for target in raw.split(',') {
                let trimmed = target.trim();
                if !trimmed.is_empty() {
                    relations.push(Relation {
                        kind: kind.clone(),
                        target: trimmed.to_owned(),
                    });
                }
            }
        }
    }
    relations
}

pub fn plain_inline_text(inlines: &[Inline]) -> String {
    inline_text_with_labels(inlines, &std::collections::BTreeMap::new())
}

pub fn inline_text_with_labels(
    inlines: &[Inline],
    labels: &std::collections::BTreeMap<&SourceSpan, String>,
) -> String {
    let mut out = String::new();
    for inline in inlines {
        match &inline.value {
            InlineKind::Text { text } | InlineKind::Code { text } | InlineKind::Markup { text } => {
                out.push_str(text)
            }
            InlineKind::Math { tex } => out.push_str(tex),
            InlineKind::Emphasis { children }
            | InlineKind::Strong { children }
            | InlineKind::Strike { children }
            | InlineKind::Link { children, .. }
            | InlineKind::Image { children, .. } => {
                out.push_str(&inline_text_with_labels(children, labels))
            }
            InlineKind::SoftBreak | InlineKind::HardBreak => out.push(' '),
            InlineKind::Reference { raw } | InlineKind::Citation { raw } => {
                out.push_str(labels.get(&inline.span).unwrap_or(raw))
            }
            InlineKind::FootnoteRef { .. } | InlineKind::TaskMarker { .. } => {}
        }
    }
    out
}

fn remote_embed(kind: &str, src: &str) -> Option<Embed> {
    let (provider, id) = match kind {
        "sketchfab" if src.len() == 32 && src.bytes().all(|c| c.is_ascii_hexdigit()) => {
            (MediaProvider::Sketchfab, src)
        }
        "youtube"
            if src.len() == 11
                && src
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_')) =>
        {
            (MediaProvider::Youtube, src)
        }
        "desmos" => {
            let path = src.strip_prefix("https://www.desmos.com/")?;
            let (view, tail) = path.split_once('/')?;
            let id = tail.strip_suffix("?embed").unwrap_or(tail);
            if id.is_empty() || !id.bytes().all(|c| c.is_ascii_alphanumeric()) {
                return None;
            }
            (
                match view {
                    "calculator" => MediaProvider::Desmos,
                    "3d" => MediaProvider::Desmos3d,
                    _ => return None,
                },
                id,
            )
        }
        _ => return None,
    };
    Some(Embed::Remote {
        provider,
        id: id.to_owned(),
    })
}

#[test]
fn restrict_remote_sources() {
    for src in [
        "https://www.desmos.com.evil/calculator/a",
        "https://www.desmos.com@host/3d/a",
        "https://www.desmos.com:80/3d/a",
        "http://www.desmos.com/3d/a",
        "https://www.desmos.com/calculator/a?embed&x",
        "https://www.desmos.com/3d/../a",
        "https://www.desmos.com/3d/",
    ] {
        assert!(remote_embed("desmos", src).is_none());
    }
    assert!(remote_embed("youtube", "1234567890!").is_none());
    assert!(remote_embed("sketchfab", "abc").is_none());
    assert!(remote_embed("iframe", "M7lc1UVf-VE").is_none());
}
