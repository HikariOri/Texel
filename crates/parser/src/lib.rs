//! Stack-delimited Texel blocks with original UTF-8 offsets and owned Markdown AST.
//!
//! Use [`parse`] for built-in syntax and [`parse_with_envs`] for projects with
//! custom environments. [`refs::parse_reference`] and [`citations::parse_citation`]
//! decode individual expressions before compiler lookup.
mod attributes;
pub mod citations;
/// Byte-span-preserving YAML Frontmatter parser for Texel v2.
pub mod frontmatter;
mod markdown;
pub mod refs;
pub mod tex;

/// Parse paragraph content from `text` under `source_id`, concatenating the inline
/// children of paragraphs and ignoring other blocks. `base_offset` is the fragment's
/// starting byte in the parent source and must leave room for `text.len()` bytes.
/// Returns inlines and diagnostics with primary spans shifted to the parent source.
///
/// ```
/// use texel_parser::parse_inline_fragment;
/// let (nodes, findings) = parse_inline_fragment("a.md", "甲", 6);
/// assert!(findings.is_empty());
/// assert_eq!(nodes[0].span.start..nodes[0].span.end, 6..9);
/// ```
pub fn parse_inline_fragment(
    source_id: &str,
    text: &str,
    base_offset: usize,
) -> (Vec<Inline>, Vec<Diagnostic>) {
    if text.is_empty() {
        return (Vec::new(), Vec::new());
    }
    const PREFIX: &str = "x ";
    let mut prefixed = String::with_capacity(PREFIX.len() + text.len());
    prefixed.push_str(PREFIX);
    prefixed.push_str(text);
    let synthetic = SourceFile::new(source_id, prefixed);
    let (blocks, mut diags) = markdown::parse(&synthetic, 0..synthetic.text.len());
    let mut inlines = Vec::new();
    for block in blocks {
        if let Block::Paragraph { children } = block.value {
            inlines.extend(children);
        }
    }
    if let Some(first) = inlines.first_mut()
        && let InlineKind::Text { text: first_text } = &mut first.value
        && first_text.starts_with(PREFIX)
    {
        if first_text.len() == PREFIX.len() {
            inlines.remove(0);
        } else {
            first_text.drain(..PREFIX.len());
            first.span.start += PREFIX.len();
        }
    }
    shift_inline_spans(&mut inlines, base_offset, PREFIX.len());
    for d in &mut diags {
        if let Some(span) = &mut d.primary {
            span.start = span.start.saturating_sub(PREFIX.len()) + base_offset;
            span.end = span.end.saturating_sub(PREFIX.len()) + base_offset;
        }
    }
    (inlines, diags)
}

fn shift_inline_spans(inlines: &mut [Inline], base_offset: usize, trim: usize) {
    for inline in inlines {
        inline.span.start = inline.span.start.saturating_sub(trim) + base_offset;
        inline.span.end = inline.span.end.saturating_sub(trim) + base_offset;
        match &mut inline.value {
            InlineKind::Emphasis { children }
            | InlineKind::Strong { children }
            | InlineKind::Strike { children }
            | InlineKind::Link { children, .. }
            | InlineKind::Image { children, .. } => shift_inline_spans(children, base_offset, trim),
            _ => {}
        }
    }
}
use pulldown_cmark::{Event, Options, Parser, Tag};
use std::collections::BTreeMap;
use std::ops::Range;
use texel_core::tr;
use texel_core::*;

pub(crate) fn options() -> Options {
    Options::ENABLE_TABLES
        | Options::ENABLE_MATH
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_FOOTNOTES
}
/// Parse one UTF-8 source using built-in environments. Inspect the returned
/// [`ParseResult::diagnostics`] even when the AST contains usable blocks.
/// The parser records include directives without opening the referenced files.
///
/// ```
/// use texel_core::{Block, SourceFile};
/// let source = SourceFile::new("notes.md", "# Title\n\nBody".into());
/// let result = texel_parser::parse(&source);
/// assert!(result.diagnostics.is_empty());
/// assert!(matches!(result.ast.blocks[0].value, Block::Heading { level: 1, .. }));
/// assert_eq!(result.ast.blocks[1].span.start, 9);
/// ```
pub fn parse(source: &SourceFile) -> ParseResult {
    parse_with_envs(source, &BTreeMap::new())
}

/// Parse `source` with the additional environment declarations from
/// [`Config::environments`]. Returns a recovered AST and diagnostics, preserving
/// byte positions even for input containing CRLF line breaks.
pub fn parse_with_envs(
    source: &SourceFile,
    custom_envs: &BTreeMap<String, EnvironmentConfig>,
) -> ParseResult {
    let events: Vec<_> = Parser::new_ext(&source.text, options())
        .into_offset_iter()
        .collect();
    let protected = events
        .iter()
        .filter_map(|(e, r)| match e {
            Event::Start(Tag::CodeBlock(_)) | Event::Code(_) | Event::InlineMath(_) => {
                Some(r.clone())
            }
            _ => None,
        })
        .collect();
    let containers = events
        .iter()
        .filter_map(|(e, r)| match e {
            Event::Start(Tag::BlockQuote(_) | Tag::List(_)) => Some(r.clone()),
            _ => None,
        })
        .collect();
    let mut start = 0;
    let lines = source
        .text
        .split_inclusive('\n')
        .map(|s| {
            let r = start..start + s.len();
            start += s.len();
            r
        })
        .collect();
    let mut scanner = Scanner {
        source,
        lines,
        protected,
        containers,
        custom_envs,
        diagnostics: vec![],
    };
    let mut i = 0;
    let (blocks, _) = scanner.blocks(&mut i, None, 0);
    for diagnostic in &mut scanner.diagnostics {
        if let Some(span) = &diagnostic.primary {
            diagnostic.position = source.position(span.start);
        }
    }
    ParseResult {
        ast: Document {
            source: source.id.clone(),
            blocks,
        },
        diagnostics: scanner.diagnostics,
    }
}

struct Scanner<'a> {
    source: &'a SourceFile,
    lines: Vec<Range<usize>>,
    protected: Vec<Range<usize>>,
    containers: Vec<Range<usize>>,
    custom_envs: &'a BTreeMap<String, EnvironmentConfig>,
    diagnostics: Vec<Diagnostic>,
}
impl Scanner<'_> {
    fn span(&self, r: Range<usize>) -> SourceSpan {
        SourceSpan::new(&self.source.id, r.start, r.end)
    }
    fn invalid(&mut self, code: &str, message: &str, r: Range<usize>) -> AstNode {
        self.diagnostics
            .push(Diagnostic::error(code, message, Some(self.span(r.clone()))));
        AstNode {
            span: self.span(r.clone()),
            value: Block::Invalid {
                raw: self.source.text[r].into(),
            },
        }
    }
    fn flush(&mut self, result: &mut Vec<AstNode>, range: Range<usize>) {
        if range.is_empty() {
            return;
        }
        let (mut nodes, mut diagnostics) = markdown::parse(self.source, range);
        result.append(&mut nodes);
        self.diagnostics.append(&mut diagnostics);
    }
    fn blocks(
        &mut self,
        i: &mut usize,
        expected: Option<usize>,
        depth: usize,
    ) -> (Vec<AstNode>, bool) {
        let mut result = vec![];
        let mut plain = self
            .lines
            .get(*i)
            .map_or(self.source.text.len(), |r| r.start);
        while *i < self.lines.len() {
            let range = self.lines[*i].clone();
            let line = self.source.text[range.clone()].trim_end_matches(['\r', '\n']);
            if self.protected.iter().any(|r| r.contains(&range.start)) {
                *i += 1;
                continue;
            }
            if self.containers.iter().any(|r| r.contains(&range.start))
                && let Some(pos) = line.find(":::")
                && pos > 0
                && line[..pos].bytes().all(|b| {
                    b.is_ascii_whitespace() || b.is_ascii_digit() || b">*+-.()".contains(&b)
                })
            {
                let after = &line[pos..];
                let w = after.bytes().take_while(|&b| b == b':').count();
                if after[w..].starts_with(' ') {
                    self.flush(&mut result, plain..range.start);
                    result.push(self.invalid(
                        "E0104",
                        tr!(
                            "列表或引用内不支持自定义块",
                            "Custom blocks are unsupported inside lists and block quotes",
                            "リストや引用内ではカスタムブロックを使用できません"
                        ),
                        range.clone(),
                    ));
                    *i += 1;
                    plain = range.end;
                    continue;
                }
            }
            if line.starts_with("\\include")
                && line["\\include".len()..]
                    .chars()
                    .next()
                    .is_none_or(|c| c == '{' || c.is_whitespace())
                && !self.containers.iter().any(|r| r.contains(&range.start))
            {
                self.flush(&mut result, plain..range.start);
                let node = self.invalid(
                    "E0106",
                    tr!(
                        "Texel v2 已移除 \\include 语法，请在 YAML Frontmatter 的 chapters 列表中组织单文件章",
                        "`\\include` is removed in Texel v2; declare single-file chapters in YAML frontmatter `chapters`",
                        "Texel v2 では \\include 構文は廃止されました。YAML Frontmatter の `chapters` で章を宣言してください"
                    ),
                    range.clone(),
                );
                result.push(node);
                *i += 1;
                plain = range.end;
                continue;
            }
            if line == "$$" {
                self.flush(&mut result, plain..range.start);
                let content = range.end;
                *i += 1;
                let mut close = None;
                while *i < self.lines.len() {
                    let r = self.lines[*i].clone();
                    let closing = self.source.text[r.clone()].trim_end_matches(['\r', '\n']);
                    if closing == "$$" || closing.starts_with("$$ ") {
                        close = Some(r);
                        break;
                    }
                    *i += 1;
                }
                if let Some(r) = close {
                    let raw = self.source.text[r.clone()].trim_end_matches(['\r', '\n']);
                    let (attrs, mut errors) =
                        attributes::parse(&self.source.id, &raw[2..], r.start + 2, "equation");
                    let node_span = range.start..r.end;
                    let tex_str = self.source.text[content..r.start].to_owned();
                    if let Err(msg) = tex::validate_tex(&tex_str) {
                        errors.push(Diagnostic::error(
                            "E0103",
                            msg,
                            Some(self.span(node_span.clone())),
                        ));
                    }
                    if errors.is_empty() {
                        result.push(AstNode {
                            span: self.span(node_span),
                            value: Block::DisplayMath {
                                tex: tex_str,
                                attrs,
                            },
                        });
                    } else {
                        self.diagnostics.append(&mut errors);
                        result.push(AstNode {
                            span: self.span(node_span.clone()),
                            value: Block::Invalid {
                                raw: self.source.text[node_span].into(),
                            },
                        });
                    }
                    *i += 1;
                    plain = r.end;
                    continue;
                }
                result.push(self.invalid(
                    "E0101",
                    tr!(
                        "行间数学未闭合",
                        "Unclosed display math",
                        "別行立て数式が閉じていません"
                    ),
                    range.start..self.source.text.len(),
                ));
                plain = self.source.text.len();
                break;
            }
            let width = line.bytes().take_while(|&b| b == b':').count();
            if width < 3 {
                *i += 1;
                continue;
            }
            let rest = &line[width..];
            if rest.is_empty() {
                self.flush(&mut result, plain..range.start);
                if expected == Some(width) {
                    *i += 1;
                    return (result, true);
                }
                result.push(self.invalid(
                    "E0101",
                    tr!(
                        "关闭 fence 长度不匹配或没有对应开块",
                        "Closing fence has the wrong length or no matching opener",
                        "終了フェンスの長さが違うか、対応する開始フェンスがありません"
                    ),
                    range.clone(),
                ));
                *i += 1;
                plain = range.end;
                continue;
            }
            if !rest.starts_with(' ') {
                *i += 1;
                continue;
            }
            self.flush(&mut result, plain..range.start);
            if depth >= 128 {
                result.push(self.invalid(
                    "E0106",
                    tr!(
                        "扩展块嵌套超过 128 层",
                        "Extension blocks exceed 128 levels of nesting",
                        "拡張ブロックの入れ子が 128 階層を超えています"
                    ),
                    range.start..self.source.text.len(),
                ));
                *i = self.lines.len();
                return (result, false);
            }
            let header = rest.trim_start_matches(' ');
            let kind_end = header.find(char::is_whitespace).unwrap_or(header.len());
            let env = header[..kind_end].to_owned();
            let attrs_start = range.start + line.len() - header.len() + kind_end;
            let mut header_end = range.end;
            let mut brace = 0_i32;
            let mut quoted = false;
            let mut escape = false;
            let mut scan_start = attrs_start;
            loop {
                for ch in self.source.text[scan_start..header_end].chars() {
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
                    }
                    if !quoted {
                        if ch == '{' {
                            brace += 1;
                        }
                        if ch == '}' {
                            brace -= 1;
                        }
                    }
                }
                *i += 1;
                if (brace <= 0 && !quoted) || *i >= self.lines.len() {
                    break;
                }
                scan_start = header_end;
                header_end = self.lines[*i].end;
            }
            let custom_env = self.custom_envs.get(&env);
            let (attrs, mut errors) = attributes::parse_with_custom(
                &self.source.id,
                &self.source.text[attrs_start..header_end],
                attrs_start,
                &env,
                custom_env,
            );
            if !ENVIRONMENTS.contains(&env.as_str())
                && !CONTAINERS.contains(&env.as_str())
                && custom_env.is_none()
            {
                errors.push(Diagnostic::error(
                    "E0103",
                    tr!(
                        "未知环境或容器类型",
                        "Unknown environment or container type",
                        "未知の環境またはコンテナの種類です"
                    ),
                    Some(self.span(range.clone())),
                ));
            }
            if expected.is_some_and(|outer| width >= outer) {
                errors.push(Diagnostic::error(
                    "E0101",
                    tr!(
                        "嵌套 fence 必须短于外层",
                        "A nested fence must be shorter than its parent",
                        "内側のフェンスを外側より短くしてください"
                    ),
                    Some(self.span(range.clone())),
                ));
            }
            let (children, closed) = self.blocks(i, Some(width), depth + 1);
            let end = if *i == 0 {
                header_end
            } else {
                self.lines.get(*i - 1).map_or(header_end, |r| r.end)
            };
            if !closed {
                errors.push(Diagnostic::error(
                    "E0101",
                    tr!(
                        "自定义块未闭合",
                        "Unclosed custom block",
                        "カスタムブロックが閉じていません"
                    ),
                    Some(self.span(range.start..end)),
                ));
            }
            let value = if errors.is_empty() {
                Block::Container {
                    env,
                    attrs,
                    children,
                }
            } else {
                Block::Invalid {
                    raw: self.source.text[range.start..end].into(),
                }
            };
            self.diagnostics.append(&mut errors);
            result.push(AstNode {
                span: self.span(range.start..end),
                value,
            });
            plain = end;
        }
        self.flush(&mut result, plain..self.source.text.len());
        (result, expected.is_none())
    }
}
