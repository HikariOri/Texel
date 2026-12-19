//! Owned Markdown/GFM AST builder with original UTF-8 byte spans.

use crate::{attributes, options, tex};
use pulldown_cmark::{Alignment, CodeBlockKind, Event, HeadingLevel, Parser, Tag, TagEnd};
use std::ops::Range;
use texel_core::tr;
use texel_core::*;

const MAX_DEPTH: usize = 128;

pub fn parse(source: &SourceFile, range: Range<usize>) -> (Vec<AstNode>, Vec<Diagnostic>) {
    let slice = &source.text[range.clone()];
    let mut builder = Builder {
        source,
        base: range.start,
        blocks: vec![BlockFrame::Root(Vec::new())],
        inlines: Vec::new(),
        text_run: Vec::new(),
        diagnostics: Vec::new(),
        depth_exceeded: false,
    };

    for (event, rel_span) in Parser::new_ext(slice, options()).into_offset_iter() {
        let abs = (builder.base + rel_span.start)..(builder.base + rel_span.end);
        builder.handle(event, abs);
        if builder.depth_exceeded {
            break;
        }
    }
    builder.flush_text_run();
    while builder.blocks.len() > 1 {
        let end = range.end;
        builder.finish_top_block(end);
    }
    let root = match builder.blocks.pop() {
        Some(BlockFrame::Root(nodes)) => nodes,
        _ => Vec::new(),
    };
    (root, builder.diagnostics)
}

struct TextPart {
    span: Range<usize>,
    text: String,
    escaped: bool,
}

enum BlockFrame {
    Root(Vec<AstNode>),
    Paragraph {
        start: usize,
        inlines: Vec<Inline>,
    },
    Heading {
        start: usize,
        level: u8,
        inlines: Vec<Inline>,
    },
    CodeBlock {
        start: usize,
        language: String,
        text: String,
    },
    HtmlBlock {
        start: usize,
        text: String,
    },
    BlockQuote {
        start: usize,
        children: Vec<AstNode>,
    },
    List {
        start: usize,
        ordered_start: Option<u64>,
        items: Vec<Vec<AstNode>>,
    },
    ListItem {
        children: Vec<AstNode>,
        loose_start: Option<usize>,
        loose_end: usize,
        loose_inlines: Vec<Inline>,
    },
    Table {
        start: usize,
        align: Vec<Align>,
        header: Vec<Vec<Inline>>,
        rows: Vec<Vec<Vec<Inline>>>,
    },
    TableHead {
        cells: Vec<Vec<Inline>>,
    },
    TableRow {
        cells: Vec<Vec<Inline>>,
    },
    TableCell {
        inlines: Vec<Inline>,
    },
    Footnote {
        start: usize,
        name: String,
        children: Vec<AstNode>,
    },
}

enum InlineFrame {
    Emphasis {
        start: usize,
        children: Vec<Inline>,
    },
    Strong {
        start: usize,
        children: Vec<Inline>,
    },
    Strike {
        start: usize,
        children: Vec<Inline>,
    },
    Link {
        start: usize,
        destination: String,
        title: String,
        children: Vec<Inline>,
    },
    Image {
        start: usize,
        destination: String,
        title: String,
        children: Vec<Inline>,
    },
}

struct Builder<'a> {
    source: &'a SourceFile,
    base: usize,
    blocks: Vec<BlockFrame>,
    inlines: Vec<InlineFrame>,
    text_run: Vec<TextPart>,
    diagnostics: Vec<Diagnostic>,
    depth_exceeded: bool,
}

impl Builder<'_> {
    fn span(&self, r: Range<usize>) -> SourceSpan {
        SourceSpan::new(&self.source.id, r.start, r.end)
    }

    fn current_depth(&self) -> usize {
        self.blocks.len().saturating_sub(1) + self.inlines.len()
    }

    fn in_link(&self) -> bool {
        self.inlines
            .iter()
            .any(|frame| matches!(frame, InlineFrame::Link { .. }))
    }

    fn push_inline(&mut self, inline: Inline) {
        if let Some(frame) = self.inlines.last_mut() {
            match frame {
                InlineFrame::Emphasis { children, .. }
                | InlineFrame::Strong { children, .. }
                | InlineFrame::Strike { children, .. }
                | InlineFrame::Link { children, .. }
                | InlineFrame::Image { children, .. } => children.push(inline),
            }
            return;
        }
        match self.blocks.last_mut() {
            Some(BlockFrame::Paragraph { inlines, .. })
            | Some(BlockFrame::Heading { inlines, .. })
            | Some(BlockFrame::TableCell { inlines }) => inlines.push(inline),
            Some(BlockFrame::ListItem {
                loose_start,
                loose_end,
                loose_inlines,
                ..
            }) => {
                if loose_start.is_none() {
                    *loose_start = Some(inline.span.start);
                }
                *loose_end = inline.span.end;
                loose_inlines.push(inline);
            }
            _ => {
                let span = inline.span.clone();
                self.push_block(AstNode {
                    span,
                    value: Block::Paragraph {
                        children: vec![inline],
                    },
                });
            }
        }
    }

    fn flush_list_item_loose(&mut self) {
        let source_id = self.source.id.clone();
        if let Some(BlockFrame::ListItem {
            children,
            loose_start,
            loose_end,
            loose_inlines,
        }) = self.blocks.last_mut()
            && !loose_inlines.is_empty()
        {
            let start = loose_start.take().unwrap_or(0);
            let end = *loose_end;
            let inlines = std::mem::take(loose_inlines);
            children.push(AstNode {
                span: SourceSpan::new(&source_id, start, end),
                value: Block::Paragraph { children: inlines },
            });
        }
    }

    fn push_block(&mut self, node: AstNode) {
        self.flush_list_item_loose();
        match self.blocks.last_mut() {
            Some(BlockFrame::Root(nodes))
            | Some(BlockFrame::BlockQuote {
                children: nodes, ..
            })
            | Some(BlockFrame::ListItem {
                children: nodes, ..
            })
            | Some(BlockFrame::Footnote {
                children: nodes, ..
            }) => nodes.push(node),
            _ => {}
        }
    }

    fn flush_text_run(&mut self) {
        if self.text_run.is_empty() {
            return;
        }
        let parts = std::mem::take(&mut self.text_run);
        if matches!(
            self.blocks.last(),
            Some(BlockFrame::CodeBlock { .. } | BlockFrame::HtmlBlock { .. })
        ) {
            for part in parts {
                if let Some(
                    BlockFrame::CodeBlock { text, .. } | BlockFrame::HtmlBlock { text, .. },
                ) = self.blocks.last_mut()
                {
                    text.push_str(&part.text);
                }
            }
            return;
        }
        let in_link = self.in_link();
        let (inlines, mut diags) = scan_text_run(self.source, &parts, in_link);
        self.diagnostics.append(&mut diags);
        for inline in inlines {
            self.push_inline(inline);
        }
    }

    fn handle(&mut self, event: Event<'_>, abs: Range<usize>) {
        if !matches!(event, Event::Text(_)) {
            self.flush_text_run();
        }
        match event {
            Event::Start(tag) => {
                if self.current_depth() >= MAX_DEPTH {
                    self.diagnostics.push(Diagnostic::error(
                        "E0106",
                        tr!(
                            "Markdown 嵌套超过 128 层",
                            "Markdown nesting exceeds 128 levels",
                            "Markdown の入れ子が 128 階層を超えています"
                        ),
                        Some(self.span(abs)),
                    ));
                    self.depth_exceeded = true;
                    return;
                }
                match tag {
                    Tag::Paragraph => {
                        self.flush_list_item_loose();
                        self.blocks.push(BlockFrame::Paragraph {
                            start: abs.start,
                            inlines: Vec::new(),
                        });
                    }
                    Tag::Heading { level, .. } => {
                        self.flush_list_item_loose();
                        self.blocks.push(BlockFrame::Heading {
                            start: abs.start,
                            level: heading_level(level),
                            inlines: Vec::new(),
                        });
                    }
                    Tag::CodeBlock(kind) => {
                        self.flush_list_item_loose();
                        let language = match kind {
                            CodeBlockKind::Fenced(info) => {
                                info.split_whitespace().next().unwrap_or("").to_owned()
                            }
                            CodeBlockKind::Indented => String::new(),
                        };
                        self.blocks.push(BlockFrame::CodeBlock {
                            start: abs.start,
                            language,
                            text: String::new(),
                        });
                    }
                    Tag::HtmlBlock => {
                        self.flush_list_item_loose();
                        self.blocks.push(BlockFrame::HtmlBlock {
                            start: abs.start,
                            text: String::new(),
                        });
                    }
                    Tag::BlockQuote(_) => {
                        self.flush_list_item_loose();
                        self.blocks.push(BlockFrame::BlockQuote {
                            start: abs.start,
                            children: Vec::new(),
                        });
                    }
                    Tag::List(start_num) => {
                        self.flush_list_item_loose();
                        self.blocks.push(BlockFrame::List {
                            start: abs.start,
                            ordered_start: start_num,
                            items: Vec::new(),
                        });
                    }
                    Tag::Item => {
                        self.blocks.push(BlockFrame::ListItem {
                            children: Vec::new(),
                            loose_start: None,
                            loose_end: abs.start,
                            loose_inlines: Vec::new(),
                        });
                    }
                    Tag::Table(aligns) => {
                        self.flush_list_item_loose();
                        let align = aligns
                            .into_iter()
                            .map(|a| match a {
                                Alignment::None => Align::None,
                                Alignment::Left => Align::Left,
                                Alignment::Center => Align::Center,
                                Alignment::Right => Align::Right,
                            })
                            .collect();
                        self.blocks.push(BlockFrame::Table {
                            start: abs.start,
                            align,
                            header: Vec::new(),
                            rows: Vec::new(),
                        });
                    }
                    Tag::TableHead => {
                        self.blocks
                            .push(BlockFrame::TableHead { cells: Vec::new() });
                    }
                    Tag::TableRow => {
                        self.blocks.push(BlockFrame::TableRow { cells: Vec::new() });
                    }
                    Tag::TableCell => {
                        self.blocks.push(BlockFrame::TableCell {
                            inlines: Vec::new(),
                        });
                    }
                    Tag::FootnoteDefinition(name) => {
                        self.flush_list_item_loose();
                        self.blocks.push(BlockFrame::Footnote {
                            start: abs.start,
                            name: name.into_string(),
                            children: Vec::new(),
                        });
                    }
                    Tag::Emphasis => {
                        self.inlines.push(InlineFrame::Emphasis {
                            start: abs.start,
                            children: Vec::new(),
                        });
                    }
                    Tag::Strong => {
                        self.inlines.push(InlineFrame::Strong {
                            start: abs.start,
                            children: Vec::new(),
                        });
                    }
                    Tag::Strikethrough => {
                        self.inlines.push(InlineFrame::Strike {
                            start: abs.start,
                            children: Vec::new(),
                        });
                    }
                    Tag::Link {
                        link_type,
                        dest_url,
                        title,
                        ..
                    } => {
                        self.inlines.push(InlineFrame::Link {
                            start: abs.start,
                            destination: if link_type == pulldown_cmark::LinkType::Email {
                                format!("mailto:{dest_url}")
                            } else {
                                dest_url.into_string()
                            },
                            title: title.into_string(),
                            children: Vec::new(),
                        });
                    }
                    Tag::Image {
                        dest_url, title, ..
                    } => {
                        self.inlines.push(InlineFrame::Image {
                            start: abs.start,
                            destination: dest_url.into_string(),
                            title: title.into_string(),
                            children: Vec::new(),
                        });
                    }
                    Tag::MetadataBlock(_)
                    | Tag::DefinitionList
                    | Tag::DefinitionListTitle
                    | Tag::DefinitionListDefinition
                    | Tag::Superscript
                    | Tag::Subscript => {}
                }
            }
            Event::End(end_tag) => match end_tag {
                TagEnd::Emphasis => {
                    if let Some(InlineFrame::Emphasis { start, children }) = self.inlines.pop() {
                        self.push_inline(Inline {
                            span: self.span(start..abs.end),
                            value: InlineKind::Emphasis { children },
                        });
                    }
                }
                TagEnd::Strong => {
                    if let Some(InlineFrame::Strong { start, children }) = self.inlines.pop() {
                        self.push_inline(Inline {
                            span: self.span(start..abs.end),
                            value: InlineKind::Strong { children },
                        });
                    }
                }
                TagEnd::Strikethrough => {
                    if let Some(InlineFrame::Strike { start, children }) = self.inlines.pop() {
                        self.push_inline(Inline {
                            span: self.span(start..abs.end),
                            value: InlineKind::Strike { children },
                        });
                    }
                }
                TagEnd::Link => {
                    if let Some(InlineFrame::Link {
                        start,
                        destination,
                        title,
                        children,
                    }) = self.inlines.pop()
                    {
                        self.push_inline(Inline {
                            span: self.span(start..abs.end),
                            value: InlineKind::Link {
                                destination,
                                title,
                                children,
                            },
                        });
                    }
                }
                TagEnd::Image => {
                    if let Some(InlineFrame::Image {
                        start,
                        destination,
                        title,
                        children,
                    }) = self.inlines.pop()
                    {
                        self.push_inline(Inline {
                            span: self.span(start..abs.end),
                            value: InlineKind::Image {
                                destination,
                                title,
                                children,
                            },
                        });
                    }
                }
                TagEnd::Paragraph
                | TagEnd::Heading(_)
                | TagEnd::CodeBlock
                | TagEnd::HtmlBlock
                | TagEnd::BlockQuote(_)
                | TagEnd::List(_)
                | TagEnd::Item
                | TagEnd::Table
                | TagEnd::TableHead
                | TagEnd::TableRow
                | TagEnd::TableCell
                | TagEnd::FootnoteDefinition => {
                    self.finish_top_block(abs.end);
                }
                TagEnd::MetadataBlock(_)
                | TagEnd::DefinitionList
                | TagEnd::DefinitionListTitle
                | TagEnd::DefinitionListDefinition
                | TagEnd::Superscript
                | TagEnd::Subscript => {}
            },
            Event::Text(t) => {
                let raw = self.source.text.get(abs.clone()).unwrap_or("");
                let escaped = (raw.len() == 2 && raw.starts_with('\\') && t.len() == 1)
                    || (t.len() == 1
                        && raw.len() == 1
                        && has_odd_preceding_backslashes(&self.source.text, abs.start));
                self.text_run.push(TextPart {
                    span: abs,
                    text: t.into_string(),
                    escaped,
                });
            }
            Event::Code(code) => {
                self.push_inline(Inline {
                    span: self.span(abs),
                    value: InlineKind::Code {
                        text: code.into_string(),
                    },
                });
            }
            Event::InlineMath(_) => {
                // ADR 0002: extract raw TeX from original source span, not decoded GFM payload.
                let raw = self.source.text.get(abs.clone()).unwrap_or("");
                let inner = raw
                    .strip_prefix('$')
                    .and_then(|s| s.strip_suffix('$'))
                    .unwrap_or(raw);
                if inner.contains('\n') || inner.contains('\r') {
                    self.diagnostics.push(Diagnostic::error(
                        "E0103",
                        tr!(
                            "行内数学不得跨行",
                            "Inline math cannot span multiple lines",
                            "インライン数式に改行は使用できません"
                        ),
                        Some(self.span(abs.clone())),
                    ));
                } else if inner.is_empty()
                    || inner.starts_with(char::is_whitespace)
                    || inner.ends_with(char::is_whitespace)
                {
                    self.diagnostics.push(Diagnostic::error(
                        "E0103",
                        tr!(
                            "行内数学 $ 定界符内侧不能有空白或为空",
                            "Inline math cannot be empty or have whitespace just inside the $ delimiters",
                            "インライン数式を空にしたり、$ のすぐ内側に空白を入れたりすることはできません"
                        ),
                        Some(self.span(abs.clone())),
                    ));
                } else if let Err(msg) = tex::validate_tex(inner) {
                    self.diagnostics.push(Diagnostic::error(
                        "E0103",
                        msg,
                        Some(self.span(abs.clone())),
                    ));
                }
                self.push_inline(Inline {
                    span: self.span(abs),
                    value: InlineKind::Math {
                        tex: inner.to_owned(),
                    },
                });
            }
            Event::DisplayMath(_) => {
                self.diagnostics.push(Diagnostic::error(
                    "E0103",
                    tr!(
                        "行间数学必须独占行以 $$ 开始和结束",
                        "Delimit display math with $$ on separate lines",
                        "別行立て数式の前後にそれぞれ $$ だけの行を置いてください"
                    ),
                    Some(self.span(abs.clone())),
                ));
                self.push_inline(Inline {
                    span: self.span(abs.clone()),
                    value: InlineKind::Text {
                        text: self.source.text[abs].to_owned(),
                    },
                });
            }
            Event::Html(html) => {
                if let Some(BlockFrame::HtmlBlock { text, .. }) = self.blocks.last_mut() {
                    text.push_str(&html);
                } else {
                    self.push_inline(Inline {
                        span: self.span(abs),
                        value: InlineKind::Markup {
                            text: html.into_string(),
                        },
                    });
                }
            }
            Event::InlineHtml(html) => {
                self.push_inline(Inline {
                    span: self.span(abs),
                    value: InlineKind::Markup {
                        text: html.into_string(),
                    },
                });
            }
            Event::FootnoteReference(name) => {
                self.push_inline(Inline {
                    span: self.span(abs),
                    value: InlineKind::FootnoteRef {
                        name: name.into_string(),
                    },
                });
            }
            Event::SoftBreak => {
                self.push_inline(Inline {
                    span: self.span(abs),
                    value: InlineKind::SoftBreak,
                });
            }
            Event::HardBreak => {
                self.push_inline(Inline {
                    span: self.span(abs),
                    value: InlineKind::HardBreak,
                });
            }
            Event::Rule => {
                self.push_block(AstNode {
                    span: self.span(abs),
                    value: Block::ThematicBreak,
                });
            }
            Event::TaskListMarker(checked) => {
                self.push_inline(Inline {
                    span: self.span(abs),
                    value: InlineKind::TaskMarker { checked },
                });
            }
        }
    }

    fn finish_top_block(&mut self, end: usize) {
        let Some(frame) = self.blocks.pop() else {
            return;
        };
        match frame {
            BlockFrame::Root(nodes) => {
                self.blocks.push(BlockFrame::Root(nodes));
            }
            BlockFrame::Paragraph { start, inlines } => {
                if let Some((fig_nodes, mut errs)) =
                    try_extract_figures(self.source, start, end, &inlines)
                {
                    self.diagnostics.append(&mut errs);
                    for node in fig_nodes {
                        self.push_block(node);
                    }
                } else {
                    self.push_block(AstNode {
                        span: self.span(start..end),
                        value: Block::Paragraph { children: inlines },
                    });
                }
            }
            BlockFrame::Heading {
                start,
                level,
                mut inlines,
            } => {
                let (attrs, mut errs) = extract_heading_attrs(self.source, &mut inlines);
                self.diagnostics.append(&mut errs);
                self.push_block(AstNode {
                    span: self.span(start..end),
                    value: Block::Heading {
                        level,
                        children: inlines,
                        attrs,
                    },
                });
            }
            BlockFrame::CodeBlock {
                start,
                language,
                text,
            } => {
                self.push_block(AstNode {
                    span: self.span(start..end),
                    value: Block::Code { language, text },
                });
            }
            BlockFrame::HtmlBlock { start, text } => {
                // Keep the token distinct from escaped text. It is never trusted.
                let span = self.span(start..end);
                self.push_block(AstNode {
                    span: span.clone(),
                    value: Block::Paragraph {
                        children: vec![Inline {
                            span,
                            value: InlineKind::Markup {
                                text: text.trim_end_matches(['\r', '\n']).to_owned(),
                            },
                        }],
                    },
                });
            }
            BlockFrame::BlockQuote { start, children } => {
                let span = self.span(start..end);
                let value = self.finish_blockquote(children);
                self.push_block(AstNode { span, value });
            }
            BlockFrame::List {
                start,
                ordered_start,
                items,
            } => {
                self.push_block(AstNode {
                    span: self.span(start..end),
                    value: Block::List {
                        start: ordered_start,
                        items,
                    },
                });
            }
            BlockFrame::ListItem {
                mut children,
                loose_start,
                loose_end,
                loose_inlines,
            } => {
                if !loose_inlines.is_empty() {
                    let s = loose_start.unwrap_or(end);
                    children.push(AstNode {
                        span: self.span(s..loose_end),
                        value: Block::Paragraph {
                            children: loose_inlines,
                        },
                    });
                }
                if let Some(BlockFrame::List { items, .. }) = self.blocks.last_mut() {
                    items.push(children);
                }
            }
            BlockFrame::Table {
                start,
                align,
                header,
                rows,
            } => {
                self.push_block(AstNode {
                    span: self.span(start..end),
                    value: Block::Table {
                        align,
                        header,
                        rows,
                    },
                });
            }
            BlockFrame::TableHead { cells } => {
                if let Some(BlockFrame::Table { header, .. }) = self.blocks.last_mut() {
                    *header = cells;
                }
            }
            BlockFrame::TableRow { cells } => {
                if let Some(BlockFrame::Table { rows, .. }) = self.blocks.last_mut() {
                    rows.push(cells);
                }
            }
            BlockFrame::TableCell { inlines } => {
                if let Some(BlockFrame::TableHead { cells } | BlockFrame::TableRow { cells }) =
                    self.blocks.last_mut()
                {
                    cells.push(inlines);
                }
            }
            BlockFrame::Footnote {
                start,
                name,
                children,
            } => {
                self.push_block(AstNode {
                    span: self.span(start..end),
                    value: Block::Footnote { name, children },
                });
            }
        }
    }

    fn finish_blockquote(&mut self, mut children: Vec<AstNode>) -> Block {
        let Some(first_para) = children.first() else {
            return Block::Quote { children };
        };
        let Block::Paragraph { children: inlines } = &first_para.value else {
            return Block::Quote { children };
        };
        let Some(first_inline) = inlines.first() else {
            return Block::Quote { children };
        };
        let InlineKind::Text { text } = &first_inline.value else {
            return Block::Quote { children };
        };
        // Respect escaped `\[!note]`: raw source at span.start must begin with "[!"
        // and not be preceded by an odd number of backslashes.
        let raw_head = self
            .source
            .text
            .get(first_inline.span.start..)
            .unwrap_or("");
        let mut slashes = 0usize;
        let mut pos = first_inline.span.start;
        while pos > 0 && self.source.text.as_bytes()[pos - 1] == b'\\' {
            slashes += 1;
            pos -= 1;
        }
        if slashes % 2 == 1 || !raw_head.starts_with("[!") || !text.starts_with("[!") {
            return Block::Quote { children };
        }
        let first_line = text.split('\n').next().unwrap_or(text.as_str());
        let Some(close_idx) = first_line.find(']') else {
            return Block::Quote { children };
        };
        let raw_kind = &first_line[2..close_idx];
        if raw_kind.is_empty()
            || !raw_kind
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        {
            return Block::Quote { children };
        }
        let after_bracket = &first_line[close_idx + 1..];
        let (fold, after_marker_offset) = if after_bracket.starts_with('+') {
            (CalloutFold::Open, close_idx + 2)
        } else if after_bracket.starts_with('-') {
            (CalloutFold::Closed, close_idx + 2)
        } else {
            (CalloutFold::None, close_idx + 1)
        };
        let rest_of_text = &text[after_marker_offset..];
        let boundary_ok = if rest_of_text.is_empty() {
            inlines.len() == 1
                || matches!(
                    inlines.get(1).map(|i| &i.value),
                    Some(InlineKind::SoftBreak | InlineKind::HardBreak)
                )
        } else {
            rest_of_text.chars().next().is_some_and(char::is_whitespace)
        };
        if !boundary_ok {
            return Block::Quote { children };
        }

        let marker_span = SourceSpan::new(
            &self.source.id,
            first_inline.span.start,
            (first_inline.span.start + after_marker_offset).min(first_inline.span.end),
        );
        let Some(callout_kind) = CalloutKind::parse(raw_kind) else {
            let mut diag = Diagnostic::error(
                "E0103",
                tr!(
                    format,
                    "未知的 Callout 类型：{raw_kind}",
                    "Unknown callout type: {raw_kind}",
                    "未知の Callout 種別です：{raw_kind}"
                ),
                Some(marker_span),
            );
            diag.hint = Some(tr!(
                format,
                "支持的 Callout 类型：{}",
                "Supported callout types: {}",
                "対応している Callout 種別：{}",
                CalloutKind::VALID_NAMES
            ));
            self.diagnostics.push(diag);
            return Block::Quote { children };
        };

        let trimmed_owned = rest_of_text.trim_start_matches([' ', '\t']).to_owned();
        let leading_ws = rest_of_text.len() - trimmed_owned.len();

        let para_node = children.remove(0);
        let para_span_end = para_node.span.end;
        let Block::Paragraph {
            children: mut mut_inlines,
        } = para_node.value
        else {
            unreachable!()
        };
        let first_span = mut_inlines[0].span.clone();
        if trimmed_owned.is_empty() {
            mut_inlines.remove(0);
        } else {
            let new_start =
                (first_span.start + after_marker_offset + leading_ws).min(first_span.end);
            mut_inlines[0] = Inline {
                span: SourceSpan::new(&self.source.id, new_start, first_span.end),
                value: InlineKind::Text {
                    text: trimmed_owned,
                },
            };
        }

        let mut title = Vec::new();
        let mut body_inlines = Vec::new();
        let mut split_found = false;
        for inline in mut_inlines {
            if !split_found && matches!(inline.value, InlineKind::SoftBreak | InlineKind::HardBreak)
            {
                split_found = true;
                continue;
            }
            if split_found {
                body_inlines.push(inline);
            } else {
                title.push(inline);
            }
        }
        if let Some(last) = title.last_mut()
            && let InlineKind::Text { text } = &mut last.value
        {
            let trimmed_end = text.trim_end_matches([' ', '\t']);
            if trimmed_end.len() != text.len() {
                *text = trimmed_end.to_owned();
            }
        }
        if matches!(
            title.last().map(|i| &i.value),
            Some(InlineKind::Text { text }) if text.is_empty()
        ) {
            title.pop();
        }

        if !body_inlines.is_empty() {
            let body_start = body_inlines[0].span.start;
            let body_end = body_inlines
                .last()
                .map(|i| i.span.end)
                .unwrap_or(para_span_end);
            children.insert(
                0,
                AstNode {
                    span: SourceSpan::new(&self.source.id, body_start, body_end),
                    value: Block::Paragraph {
                        children: body_inlines,
                    },
                },
            );
        }

        Block::Callout {
            callout_kind,
            title,
            fold,
            children,
        }
    }
}

fn try_extract_figures(
    source: &SourceFile,
    para_start: usize,
    para_end: usize,
    inlines: &[Inline],
) -> Option<(Vec<AstNode>, Vec<Diagnostic>)> {
    if inlines.is_empty() {
        return None;
    }
    // Split paragraph inlines into logical lines separated by SoftBreak.
    let mut lines: Vec<&[Inline]> = Vec::new();
    let mut line_start = 0;
    for (idx, inline) in inlines.iter().enumerate() {
        if matches!(inline.value, InlineKind::SoftBreak) {
            lines.push(&inlines[line_start..idx]);
            line_start = idx + 1;
        }
    }
    lines.push(&inlines[line_start..]);

    let mut parsed_lines = Vec::with_capacity(lines.len());
    for line in lines {
        if line.is_empty() {
            return None;
        }
        let InlineKind::Image {
            destination,
            title,
            children,
        } = &line[0].value
        else {
            return None;
        };
        let fig_start = line[0].span.start;
        let (fig_end, attr_span) = match line.len() {
            1 => (line[0].span.end, None),
            2 => {
                let InlineKind::Text { text } = &line[1].value else {
                    return None;
                };
                let trimmed = text.trim();
                if !trimmed.starts_with('{') || !trimmed.ends_with('}') {
                    return None;
                }
                (line[1].span.end, Some(line[1].span.clone()))
            }
            _ => return None,
        };
        let alt = collect_inline_alt(children);
        parsed_lines.push((
            fig_start,
            fig_end,
            destination.clone(),
            alt,
            title.clone(),
            attr_span,
        ));
    }

    let mut nodes = Vec::with_capacity(parsed_lines.len());
    let mut diags = Vec::new();
    for (f_start, f_end, destination, alt, title, attr_span) in parsed_lines {
        let span = SourceSpan::new(&source.id, f_start.max(para_start), f_end.min(para_end));
        if let Some(a_span) = attr_span {
            let raw = source.text.get(a_span.start..a_span.end).unwrap_or("");
            let (attrs, mut errs) = attributes::parse(&source.id, raw, a_span.start, "figure");
            if errs.is_empty() {
                nodes.push(AstNode {
                    span,
                    value: Block::Figure {
                        destination,
                        alt,
                        title,
                        attrs,
                    },
                });
            } else {
                diags.append(&mut errs);
                let raw_fig = source
                    .text
                    .get(span.start..span.end)
                    .unwrap_or("")
                    .to_owned();
                nodes.push(AstNode {
                    span,
                    value: Block::Invalid { raw: raw_fig },
                });
            }
        } else {
            nodes.push(AstNode {
                span,
                value: Block::Figure {
                    destination,
                    alt,
                    title,
                    attrs: Vec::new(),
                },
            });
        }
    }
    Some((nodes, diags))
}

fn collect_inline_alt(inlines: &[Inline]) -> String {
    let mut out = String::new();
    for inline in inlines {
        match &inline.value {
            InlineKind::Text { text } | InlineKind::Code { text } | InlineKind::Markup { text } => {
                out.push_str(text)
            }
            InlineKind::Math { tex } => {
                out.push('$');
                out.push_str(tex);
                out.push('$');
            }
            InlineKind::Emphasis { children }
            | InlineKind::Strong { children }
            | InlineKind::Strike { children }
            | InlineKind::Link { children, .. }
            | InlineKind::Image { children, .. } => out.push_str(&collect_inline_alt(children)),
            InlineKind::SoftBreak | InlineKind::HardBreak => out.push(' '),
            InlineKind::Reference { raw } | InlineKind::Citation { raw } => out.push_str(raw),
            InlineKind::FootnoteRef { .. } | InlineKind::TaskMarker { .. } => {}
        }
    }
    out
}

fn has_odd_preceding_backslashes(text: &str, byte_pos: usize) -> bool {
    let bytes = text.as_bytes();
    let mut count = 0usize;
    let mut i = byte_pos;
    while i > 0 && bytes[i - 1] == b'\\' {
        count += 1;
        i -= 1;
    }
    count % 2 == 1
}

fn heading_level(level: HeadingLevel) -> u8 {
    match level {
        HeadingLevel::H1 => 1,
        HeadingLevel::H2 => 2,
        HeadingLevel::H3 => 3,
        HeadingLevel::H4 => 4,
        HeadingLevel::H5 => 5,
        HeadingLevel::H6 => 6,
    }
}

fn extract_heading_attrs(
    source: &SourceFile,
    inlines: &mut Vec<Inline>,
) -> (Vec<Attr>, Vec<Diagnostic>) {
    let Some(last) = inlines.last() else {
        return (Vec::new(), Vec::new());
    };
    let InlineKind::Text { text } = &last.value else {
        return (Vec::new(), Vec::new());
    };
    let trimmed = text.trim_end_matches([' ', '\t']);
    if !trimmed.ends_with('}') {
        return (Vec::new(), Vec::new());
    }
    let Some(open_rel) = trimmed.rfind('{') else {
        return (Vec::new(), Vec::new());
    };
    // Ensure `{` was not escaped in original source.
    let raw_slice = source
        .text
        .get(last.span.start..last.span.end)
        .unwrap_or("");
    if raw_slice.trim_end().ends_with(r"\}") {
        return (Vec::new(), Vec::new());
    }
    // Check raw source position of `{`.
    let raw_trimmed = raw_slice.trim_end_matches([' ', '\t']);
    let Some(raw_open) = raw_trimmed.rfind('{') else {
        return (Vec::new(), Vec::new());
    };
    if raw_open > 0 && raw_trimmed.as_bytes()[raw_open - 1] == b'\\' {
        return (Vec::new(), Vec::new());
    }
    let attr_start = last.span.start + raw_open;
    let attr_raw = &raw_trimmed[raw_open..];
    let (attrs, diags) = attributes::parse(&source.id, attr_raw, attr_start, "heading");
    let before = trimmed[..open_rel].trim_end_matches([' ', '\t']).to_owned();
    let new_end = last.span.start + raw_trimmed[..raw_open].trim_end_matches([' ', '\t']).len();
    if before.is_empty() {
        inlines.pop();
    } else if let Some(last_mut) = inlines.last_mut() {
        last_mut.span.end = new_end;
        last_mut.value = InlineKind::Text { text: before };
    }
    (attrs, diags)
}

#[derive(Clone)]
struct CharUnit {
    ch: char,
    start: usize,
    end: usize,
    escaped: bool,
}

fn scan_text_run(
    source: &SourceFile,
    parts: &[TextPart],
    in_link: bool,
) -> (Vec<Inline>, Vec<Diagnostic>) {
    let mut units: Vec<CharUnit> = Vec::new();
    for part in parts {
        if part.escaped {
            if let Some(ch) = part.text.chars().next() {
                units.push(CharUnit {
                    ch,
                    start: part.span.start,
                    end: part.span.end,
                    escaped: true,
                });
            }
        } else {
            let mut offset = part.span.start;
            for ch in part.text.chars() {
                let len = ch.len_utf8();
                let next = (offset + len).min(part.span.end);
                let char_escaped = has_odd_preceding_backslashes(&source.text, offset);
                units.push(CharUnit {
                    ch,
                    start: offset,
                    end: next,
                    escaped: char_escaped,
                });
                offset = next;
            }
        }
    }

    let mut out = Vec::new();
    let mut diags = Vec::new();
    let mut text_buf = String::new();
    let mut text_start: Option<usize> = None;
    let mut text_end: usize = 0;

    let flush_buf =
        |out: &mut Vec<Inline>, buf: &mut String, t_start: &mut Option<usize>, t_end: usize| {
            if !buf.is_empty() {
                let start = t_start.take().unwrap_or(t_end);
                out.push(Inline {
                    span: SourceSpan::new(&source.id, start, t_end),
                    value: InlineKind::Text {
                        text: std::mem::take(buf),
                    },
                });
            } else {
                *t_start = None;
            }
        };

    let mut i = 0;
    while i < units.len() {
        let u = &units[i];

        // Unescaped `$` that pulldown-cmark did not pair as valid InlineMath.
        if !u.escaped && u.ch == '$' {
            diags.push(Diagnostic::error(
                "E0101",
                tr!(
                    "行内数学 $ 未闭合或定界符非法（字面美元符号请写 \\$）",
                    "Unclosed or invalid $ delimiter for inline math. Write \\$ for a literal dollar sign.",
                    "インライン数式の $ が閉じていないか無効です。ドル記号は \\$ と書いてください"
                ),
                Some(SourceSpan::new(&source.id, u.start, u.end)),
            ));
            if text_start.is_none() {
                text_start = Some(u.start);
            }
            text_buf.push(u.ch);
            text_end = u.end;
            i += 1;
            continue;
        }

        // Citation syntax: `[@...]` (outside explicit link text).
        if !in_link
            && !u.escaped
            && u.ch == '['
            && units
                .get(i + 1)
                .is_some_and(|next| !next.escaped && next.ch == '@')
            && let Some(close_idx) =
                ((i + 2)..units.len()).find(|&j| !units[j].escaped && units[j].ch == ']')
        {
            flush_buf(&mut out, &mut text_buf, &mut text_start, text_end);
            let span_start = units[i].start;
            let span_end = units[close_idx].end;
            let raw: String = units[i..=close_idx].iter().map(|c| c.ch).collect();
            out.push(Inline {
                span: SourceSpan::new(&source.id, span_start, span_end),
                value: InlineKind::Citation { raw },
            });
            i = close_idx + 1;
            continue;
        }

        // Cross-reference syntax: `@ref(...)`, `@refs(...)`, or `@<id>` at boundary.
        if !in_link && !u.escaped && u.ch == '@' {
            let prev_blocks = i > 0 && {
                let p = units[i - 1].ch;
                p.is_ascii_alphanumeric() || p == '_' || p == '@'
            };
            let inside_url = is_inside_url(&units, i);
            if !prev_blocks && !inside_url {
                // Check `@ref(` or `@refs(`
                let rest_head: String = units[i..].iter().take(6).map(|c| c.ch).collect();
                if rest_head.starts_with("@ref(") || rest_head.starts_with("@refs(") {
                    if let Some((end_idx, raw)) = match_explicit_ref(&units, i) {
                        flush_buf(&mut out, &mut text_buf, &mut text_start, text_end);
                        let span_start = units[i].start;
                        let span_end = units[end_idx - 1].end;
                        out.push(Inline {
                            span: SourceSpan::new(&source.id, span_start, span_end),
                            value: InlineKind::Reference { raw },
                        });
                        i = end_idx;
                        continue;
                    }
                    diags.push(Diagnostic::error(
                        "E0101",
                        tr!(
                            "显式引用 @ref(...) 或 @refs(...) 未闭合",
                            "Unclosed @ref(...) or @refs(...) reference",
                            "@ref(...) または @refs(...) が閉じていません"
                        ),
                        Some(SourceSpan::new(
                            &source.id,
                            units[i].start,
                            units.last().map_or(units[i].end, |c| c.end),
                        )),
                    ));
                    i += 1;
                    continue;
                }
                // Check shorthand `@<valid-id>`
                if let Some((end_idx, raw)) = match_shorthand_ref(&units, i) {
                    flush_buf(&mut out, &mut text_buf, &mut text_start, text_end);
                    let span_start = units[i].start;
                    let span_end = units[end_idx - 1].end;
                    out.push(Inline {
                        span: SourceSpan::new(&source.id, span_start, span_end),
                        value: InlineKind::Reference { raw },
                    });
                    i = end_idx;
                    continue;
                }
            }
        }

        if text_start.is_none() {
            text_start = Some(u.start);
        }
        text_buf.push(u.ch);
        text_end = u.end;
        i += 1;
    }

    flush_buf(&mut out, &mut text_buf, &mut text_start, text_end);
    (out, diags)
}

fn is_inside_url(units: &[CharUnit], at_idx: usize) -> bool {
    let mut start = at_idx;
    while start > 0 && !units[start - 1].ch.is_whitespace() {
        start -= 1;
    }
    let token: String = units[start..at_idx].iter().map(|c| c.ch).collect();
    token.contains("://") || token.starts_with("mailto:")
}

fn match_explicit_ref(units: &[CharUnit], at_idx: usize) -> Option<(usize, String)> {
    let rest: String = units[at_idx..].iter().take(6).map(|c| c.ch).collect();
    let prefix_len = if rest.starts_with("@refs(") {
        6
    } else if rest.starts_with("@ref(") {
        5
    } else {
        return None;
    };
    let mut quoted = false;
    let mut escape = false;
    for j in (at_idx + prefix_len)..units.len() {
        let ch = units[j].ch;
        if escape {
            escape = false;
            continue;
        }
        if quoted && ch == '\\' {
            escape = true;
            continue;
        }
        if ch == '"' {
            quoted = !quoted;
            continue;
        }
        if !quoted && !units[j].escaped && ch == ')' {
            let raw: String = units[at_idx..=j].iter().map(|c| c.ch).collect();
            return Some((j + 1, raw));
        }
    }
    None
}

fn match_shorthand_ref(units: &[CharUnit], at_idx: usize) -> Option<(usize, String)> {
    let first = units.get(at_idx + 1)?;
    if first.escaped || !first.ch.is_ascii_lowercase() {
        return None;
    }
    let mut j = at_idx + 1;
    while j < units.len() && !units[j].escaped {
        let ch = units[j].ch;
        if ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '-' || ch == '_' {
            j += 1;
        } else {
            break;
        }
    }
    // Reject if immediately followed by ASCII uppercase (e.g. mixed-case non-ID token).
    if units
        .get(j)
        .is_some_and(|next| next.ch.is_ascii_alphabetic() || next.ch == '@')
    {
        return None;
    }
    let id: String = units[(at_idx + 1)..j].iter().map(|c| c.ch).collect();
    if !valid_id(&id) {
        return None;
    }
    let raw: String = units[at_idx..j].iter().map(|c| c.ch).collect();
    Some((j, raw))
}
