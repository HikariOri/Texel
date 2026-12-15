use texel_core::*;
use texel_parser::{parse, parse_with_envs};

#[test]
fn t01_ordinary_markdown_code_protection_table_raw_tex_and_html_text() {
    let raw = include_str!("../../../tests/m1/fixtures/markdown.md");
    let source = SourceFile::new("notes/intro.md", raw.into());
    let res = parse(&source);
    assert!(
        res.diagnostics.is_empty(),
        "diagnostics: {:?}",
        res.diagnostics
    );

    // Code block keeps ::: theorem and @thm-hidden literally.
    assert!(res.ast.blocks.iter().any(|b| matches!(
        &b.value,
        Block::Code { text, .. } if text.contains("::: theorem") && text.contains("@thm-hidden")
    )));

    // Table inline math retains original raw TeX `\|x\|` (not decoded `|x|`).
    let mut found_norm = false;
    for b in &res.ast.blocks {
        if let Block::Table { rows, .. } = &b.value {
            for row in rows {
                for cell in row {
                    for inline in cell {
                        if let InlineKind::Math { tex } = &inline.value
                            && tex == r"\|x\|"
                        {
                            found_norm = true;
                            assert_eq!(
                                &source.text[inline.span.start..inline.span.end],
                                r"$\|x\|$"
                            );
                        }
                    }
                }
            }
        }
    }
    assert!(found_norm, "must retain raw table TeX \\|x\\|");

    // Raw HTML `<script>alert(1)</script>` is preserved strictly as InlineKind::Text.
    assert!(res.ast.blocks.iter().any(|b| matches!(
        &b.value,
        Block::Paragraph { children } if children.iter().any(|i| matches!(
            &i.value,
            InlineKind::Text { text } if text.contains("<script>alert(1)</script>")
        ))
    )));
}

#[test]
fn t02_nested_fences_chinese_crlf_and_quoted_brace() {
    let raw = include_str!("../../../tests/m1/fixtures/nested.md");
    let source = SourceFile::new("notes/nested.md", raw.into());
    let res = parse(&source);
    assert!(
        res.diagnostics.is_empty(),
        "diagnostics: {:?}",
        res.diagnostics
    );
    assert_eq!(res.ast.blocks.len(), 1);
    let outer = &res.ast.blocks[0];
    assert_eq!(&source.text[outer.span.start..outer.span.end], raw);
    let Block::Container {
        env,
        attrs,
        children,
    } = &outer.value
    else {
        panic!("expected theorem container");
    };
    assert_eq!(env, "theorem");
    assert_eq!(
        attrs_map(attrs).get("id"),
        Some(&&AttrValue::String("thm-a".into()))
    );
    assert_eq!(
        attrs_map(attrs).get("title"),
        Some(&&AttrValue::String("中文 } 标题".into()))
    );
    assert_eq!(children.len(), 2);
    assert!(matches!(&children[1].value, Block::Container { env, .. } if env == "proof"));
}

#[test]
fn t03_unclosed_and_duplicate_attrs_recover_into_invalid() {
    let unclosed = SourceFile::new(
        "notes/unclosed.md",
        include_str!("../../../tests/m1/fixtures/unclosed.md").into(),
    );
    let res = parse(&unclosed);
    assert!(res.diagnostics.iter().any(|d| d.code == "E0101"));
    assert!(
        res.ast
            .blocks
            .iter()
            .any(|b| matches!(b.value, Block::Invalid { .. }))
    );

    let dup = SourceFile::new(
        "notes/duplicate.md",
        include_str!("../../../tests/m1/fixtures/duplicate.md").into(),
    );
    let res = parse(&dup);
    let d = res
        .diagnostics
        .iter()
        .find(|d| d.code == "E0102")
        .expect("expected E0102");
    assert_eq!(d.related.len(), 1);
    assert!(
        res.ast
            .blocks
            .iter()
            .any(|b| matches!(b.value, Block::Invalid { .. }))
    );
}

#[test]
fn list_inside_theorem_closes_cleanly_while_block_inside_list_is_e0104() {
    let valid = SourceFile::new(
        "notes/ok.md",
        "::: theorem {#thm-list}\n- item 1\n- item 2\n:::\n".into(),
    );
    let res = parse(&valid);
    assert!(
        res.diagnostics.is_empty(),
        "diagnostics: {:?}",
        res.diagnostics
    );
    assert!(matches!(&res.ast.blocks[0].value, Block::Container { env, .. } if env == "theorem"));

    for bad in ["> ::: theorem\n> x\n> :::\n", "- ::: theorem\n  x\n  :::\n"] {
        let src = SourceFile::new("notes/bad.md", bad.into());
        let res = parse(&src);
        assert!(
            res.diagnostics.iter().any(|d| d.code == "E0104"),
            "expected E0104 for {bad:?}, got {:?}",
            res.diagnostics
        );
    }
}

#[test]
fn depth_limit_128_reports_e0106_without_panic() {
    let mut text = String::new();
    for depth in 0..130 {
        let colons = ":".repeat(135 - depth);
        text.push_str(&format!("{colons} theorem\n"));
    }
    let src = SourceFile::new("notes/deep.md", text);
    let res = parse(&src);
    assert!(res.diagnostics.iter().any(|d| d.code == "E0106"));
}

#[test]
fn references_citations_escapes_emails_urls_and_heading_attrs() {
    let text = concat!(
        "## 小节 {#sec-sub}\n\n",
        "参见 @thm-ftc 与 @ref(eq-1, format=\"number\") 与 [@rudin1976, pp. 8-10]。\n",
        "保持字面：\\@thm-lit、a@b.org、[链接](https://example.org/@id)、https://example.org/@id、\\$100。\n",
    );
    let src = SourceFile::new("notes/refs.md", text.into());
    let res = parse(&src);
    assert!(
        res.diagnostics.is_empty(),
        "diagnostics: {:?}",
        res.diagnostics
    );

    // Heading attribute parsed and stripped from text.
    let Block::Heading {
        level,
        children,
        attrs,
    } = &res.ast.blocks[0].value
    else {
        panic!("expected heading");
    };
    assert_eq!(*level, 2);
    assert_eq!(
        attrs_map(attrs).get("id"),
        Some(&&AttrValue::String("sec-sub".into()))
    );
    assert!(matches!(&children[0].value, InlineKind::Text { text } if text == "小节"));

    // Reference span covers only `@thm-ftc`.
    let Block::Paragraph { children } = &res.ast.blocks[1].value else {
        panic!("expected paragraph");
    };
    let refs: Vec<_> = children
        .iter()
        .filter(|i| matches!(i.value, InlineKind::Reference { .. }))
        .collect();
    assert_eq!(refs.len(), 2);
    assert_eq!(&src.text[refs[0].span.start..refs[0].span.end], "@thm-ftc");
    assert_eq!(
        &src.text[refs[1].span.start..refs[1].span.end],
        "@ref(eq-1, format=\"number\")"
    );

    let cites: Vec<_> = children
        .iter()
        .filter(|i| matches!(i.value, InlineKind::Citation { .. }))
        .collect();
    assert_eq!(cites.len(), 1);
    assert_eq!(
        &src.text[cites[0].span.start..cites[0].span.end],
        "[@rudin1976, pp. 8-10]"
    );
}

#[test]
fn rejects_forbidden_tex_commands_and_multiline_inline_math() {
    let src = SourceFile::new(
        "notes/math.md",
        "$$\nx = 1 \\label{eq1}\n$$\n\n$a\nb$\n\n若 $x + 1 未闭合\n".into(),
    );
    let res = parse(&src);
    let codes: Vec<&str> = res.diagnostics.iter().map(|d| d.code.as_str()).collect();
    assert!(codes.contains(&"E0103"), "codes: {codes:?}");
    assert!(codes.contains(&"E0101"), "codes: {codes:?}");
}

#[test]
fn parses_custom_environments_and_validates_typed_required_attributes() {
    use std::collections::BTreeMap;
    let mut attrs = BTreeMap::new();
    attrs.insert(
        "difficulty".into(),
        CustomAttrConfig {
            attr_type: CustomAttrType::Int,
            required: true,
        },
    );
    attrs.insert(
        "verified".into(),
        CustomAttrConfig {
            attr_type: CustomAttrType::Bool,
            required: false,
        },
    );
    let mut envs = BTreeMap::new();
    envs.insert(
        "claim".into(),
        EnvironmentConfig {
            title: "断言".into(),
            numbered: Some(true),
            counter: Some("theorem".into()),
            style: Some("claim".into()),
            attributes: attrs,
        },
    );

    let ok = SourceFile::new(
        "notes/custom.md",
        "::: claim {#claim-1 title=\"首断言\" difficulty=2 verified=true}\n内容。\n:::\n".into(),
    );
    let ok_res = parse_with_envs(&ok, &envs);
    assert!(ok_res.diagnostics.is_empty(), "{:?}", ok_res.diagnostics);
    assert!(matches!(
        &ok_res.ast.blocks[0].value,
        Block::Container { env, .. } if env == "claim"
    ));

    let missing_req = SourceFile::new("notes/custom.md", "::: claim\n缺必填。\n:::\n".into());
    let miss_res = parse_with_envs(&missing_req, &envs);
    assert!(miss_res.diagnostics.iter().any(|d| d.code == "E0103"));

    let bad_type = SourceFile::new(
        "notes/custom.md",
        "::: claim {#claim-2 difficulty=\"two\"}\n错类型。\n:::\n".into(),
    );
    let bad_res = parse_with_envs(&bad_type, &envs);
    assert!(bad_res.diagnostics.iter().any(|d| d.code == "E0103"));
}

#[test]
fn parses_blockquote_and_container_callouts_and_rejects_unknown_kinds() {
    let md = "\
> [!NOTE]
> 默认标题。

> [!hint]+ 含公式 $x^2$
> 展开正文。
>
> > [!caution]- 内层折叠
> > 警告正文。

> \\[!note] 转义字面量

::: callout {#cal-1 type=\"error\" title=\"危险操作\" fold=\"closed\"}
容器正文。
:::
";
    let src = SourceFile::new("notes/callout.md", md.into());
    let res = parse(&src);
    assert!(res.diagnostics.is_empty(), "{:?}", res.diagnostics);
    assert_eq!(res.ast.blocks.len(), 4);

    assert!(matches!(
        &res.ast.blocks[0].value,
        Block::Callout {
            callout_kind: CalloutKind::Note,
            title,
            fold: CalloutFold::None,
            children,
        } if title.is_empty() && children.len() == 1
    ));

    let Block::Callout {
        callout_kind: CalloutKind::Tip,
        title,
        fold: CalloutFold::Open,
        children,
    } = &res.ast.blocks[1].value
    else {
        panic!("expected outer tip callout, got {:?}", res.ast.blocks[1]);
    };
    assert!(
        title
            .iter()
            .any(|i| matches!(&i.value, InlineKind::Math { tex } if tex == "x^2"))
    );
    assert!(matches!(
        &children[1].value,
        Block::Callout {
            callout_kind: CalloutKind::Warning,
            fold: CalloutFold::Closed,
            ..
        }
    ));

    assert!(matches!(&res.ast.blocks[2].value, Block::Quote { .. }));
    assert!(matches!(
        &res.ast.blocks[3].value,
        Block::Container { env, .. } if env == "callout"
    ));

    let bad = SourceFile::new("notes/bad.md", "> [!todo] 不支持\n> 正文。\n".into());
    let bad_res = parse(&bad);
    assert!(bad_res.diagnostics.iter().any(|d| d.code == "E0103"));
}
