use texel_core::{Block, Severity, SourceFile};
use texel_parser::parse;

#[test]
fn v2_parser_rejects_legacy_include_directive_with_e0106() {
    let src = SourceFile::new(
        "books/demo/ch01.md",
        "# Chapter 1\n\n\\include{other.md}\n".into(),
    );
    let parsed = parse(&src);
    assert!(
        parsed
            .diagnostics
            .iter()
            .any(|d| d.severity == Severity::Error && d.code == "E0106"),
        "expected E0106 diagnostic for removed \\include directive, got {:?}",
        parsed.diagnostics
    );
    assert!(
        parsed
            .ast
            .blocks
            .iter()
            .any(|b| matches!(b.value, Block::Invalid { .. })),
        "expected Block::Invalid recovery node for \\include"
    );
}

#[test]
fn include_inside_fenced_code_block_is_literal_text() {
    let src = SourceFile::new(
        "books/demo/ch01.md",
        "# Chapter 1\n\n```tex\n\\include{example.tex}\n```\n".into(),
    );
    let parsed = parse(&src);
    assert!(
        parsed.diagnostics.is_empty(),
        "code block example must not trigger E0106: {:?}",
        parsed.diagnostics
    );
}
