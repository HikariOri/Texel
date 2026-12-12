use texel_core::{Block, SourceFile};
use texel_parser::parse;

#[test]
fn include_is_a_top_level_block_with_original_byte_offsets() {
    let before = "中文 \\include{inline.md}\r\n\r\n~~~-text\r\n\\include{code.md}\r\n~~~\r\n\r\n$$\r\n\\include{math.md}\r\n$$\r\n\r\n";
    let directive = "\\include{小节.md}  \r\n";
    let file = SourceFile::new("part.md", format!("{before}{directive}"));
    let result = parse(&file);
    assert!(result.diagnostics.is_empty(), "{:?}", result.diagnostics);
    let mut includes = result
        .ast
        .blocks
        .iter()
        .filter(|n| matches!(n.value, Block::Include { .. }));
    let node = includes.next().unwrap();
    assert!(matches!(&node.value, Block::Include { path } if path == "小节.md"));
    assert_eq!(node.span.start, before.len());
    assert_eq!(node.span.end, before.len() + directive.len());
    assert!(includes.next().is_none());
}

#[test]
fn invalid_or_nested_includes_are_diagnosed() {
    for text in [
        "\\include{a.md} trailing",
        "\\include{a.md",
        "::: theorem\n\\include{a.md}\n:::\n",
    ] {
        let result = parse(&SourceFile::new("chapter.md", text.to_owned()));
        assert!(
            result.diagnostics.iter().any(|d| d.code == "E0106"),
            "{text}"
        );
    }
}
