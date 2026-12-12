use texel_core::*;

#[test]
fn config_accepts_m2_subset_and_rejects_future_or_unknown() {
    let ok = r#"
schema_version = 1
[project]
title = "Texel"
language = "zh-CN"
output = "dist/html"
[math]
renderer = "katex"
strict = true
[math.macros]
RR = "\\mathbb{R}"
[numbering]
part = "arabic"
chapter = "global"
[numbering.counters.remark]
scope = "section"
format = "{chapter}.{section}.{n}"
members = ["remark"]
[theme]
name = "default"
"#;
    let cfg = parse_config(ok).expect("valid M2 config");
    assert_eq!(cfg.project.output, "dist/html");
    assert_eq!(cfg.numbering.part, "arabic");
    assert_eq!(
        cfg.math.macros.get("RR").map(String::as_str),
        Some("\\mathbb{R}")
    );

    // M5 unlocks [graph] and [environments].
    let m5_ok = r#"
schema_version = 1
[project]
title = "A"
[graph]
max_local_nodes = 150
[environments.claim]
title = "断言"
numbered = true
counter = "theorem"
style = "claim-box"
[environments.claim.attributes.level]
type = "int"
required = true
[environments.claim.attributes.verified]
type = "bool"
"#;
    let m5_cfg = parse_config(m5_ok).expect("M5 supports [graph] and [environments]");
    assert_eq!(m5_cfg.graph.max_local_nodes, 150);
    assert_eq!(m5_cfg.environments["claim"].title, "断言");
    assert_eq!(
        m5_cfg.environments["claim"].attributes["level"].attr_type,
        CustomAttrType::Int
    );
    assert!(m5_cfg.environments["claim"].attributes["level"].required);

    // Invalid graph.max_local_nodes = 0 -> E0002.
    let bad_graph = "schema_version = 1\n[project]\ntitle = \"A\"\n[graph]\nmax_local_nodes = 0\n";
    assert_eq!(parse_config(bad_graph).unwrap_err().code, "E0002");

    // Duplicate registration of built-in env -> E0002.
    let dup_env = "schema_version = 1\n[project]\ntitle = \"A\"\n[environments.theorem]\ntitle = \"重定义\"\n";
    assert_eq!(parse_config(dup_env).unwrap_err().code, "E0002");

    // Unsafe CSS class token -> E0002.
    let bad_style = "schema_version = 1\n[project]\ntitle = \"A\"\n[environments.claim]\ntitle = \"断言\"\nnumbered = false\nstyle = \"bad style!\"\n";
    assert_eq!(parse_config(bad_style).unwrap_err().code, "E0002");

    // Non-existent counter -> E0301.
    let bad_cnt = "schema_version = 1\n[project]\ntitle = \"A\"\n[environments.claim]\ntitle = \"断言\"\nnumbered = true\ncounter = \"missing\"\n";
    assert_eq!(parse_config(bad_cnt).unwrap_err().code, "E0301");

    // Conflicting counter vs counter.members -> E0301.
    let conflict_cnt = r#"
schema_version = 1
[project]
title = "A"
[numbering.counters.custom]
scope = "chapter"
format = "{chapter}.{n}"
members = ["claim"]
[environments.claim]
title = "断言"
numbered = true
counter = "theorem"
"#;
    assert_eq!(parse_config(conflict_cnt).unwrap_err().code, "E0301");

    // Custom attr colliding with built-in attr -> E0002.
    let bad_attr = r#"
schema_version = 1
[project]
title = "A"
[environments.claim]
title = "断言"
numbered = false
[environments.claim.attributes.title]
type = "string"
"#;
    assert_eq!(parse_config(bad_attr).unwrap_err().code, "E0002");

    let nb_ok = r#"
schema_version = 1
[project]
title = "A"
[notebook]
echo = false
output = true
eval = true
warning = true
cache = true
timeout_sec = 10
total_timeout_sec = 30
inputs = ["data/a.csv"]
"#;
    let nb_cfg = parse_config(nb_ok).expect("M4 supports [notebook]");
    assert!(!nb_cfg.notebook.echo);
    assert_eq!(nb_cfg.notebook.timeout_sec, 10);
    assert_eq!(nb_cfg.notebook.total_timeout_sec, 30);
    assert_eq!(nb_cfg.notebook.inputs, vec!["data/a.csv"]);

    let nb_bad = "schema_version = 1\n[project]\ntitle = \"A\"\n[notebook]\ntimeout_sec = 0\n";
    assert_eq!(parse_config(nb_bad).unwrap_err().code, "E0002");

    let unknown = "schema_version = 1\n[project]\ntitle = \"A\"\nunknown = 1\n";
    assert_eq!(parse_config(unknown).unwrap_err().code, "E0002");

    let bad_macro =
        "schema_version = 1\n[project]\ntitle = \"A\"\n[math.macros]\n\"\\\\RR\" = \"R\"\n";
    assert_eq!(parse_config(bad_macro).unwrap_err().code, "E0002");

    let default_cfg =
        parse_config("schema_version = 1\n[project]\ntitle = \"Default\"\n").expect("default cfg");
    assert_eq!(default_cfg.math.renderer, "mathjax");
    assert_eq!(default_cfg.math.mode, MathMode::Dynamic);

    let static_cfg = parse_config(
        "schema_version = 1\n[project]\ntitle = \"Static\"\n[math]\nmode = \"static\"\n",
    )
    .expect("static math mode");
    assert_eq!(static_cfg.math.mode, MathMode::Static);

    let bad_mode = "schema_version = 1\n[project]\ntitle = \"Bad\"\n[math]\nmode = \"hybrid\"\n";
    assert_eq!(parse_config(bad_mode).unwrap_err().code, "E0002");

    for name in BUILTIN_THEMES {
        let raw =
            format!("schema_version = 1\n[project]\ntitle = \"T\"\n[theme]\nname = \"{name}\"\n");
        let parsed = parse_config(&raw).expect(name);
        assert_eq!(parsed.theme.name, *name);
    }
    let bad_theme =
        "schema_version = 1\n[project]\ntitle = \"T\"\n[theme]\nname = \"unknown-theme\"\n";
    assert_eq!(parse_config(bad_theme).unwrap_err().code, "E0001");

    let mathjax = "schema_version = 1\n[project]\ntitle = \"A\"\n[math]\nrenderer = \"mathjax\"\n[bibliography]\nsources = [\"references.bib\"]\nstyle = \"apa\"\nscope = \"chapter\"\n";
    let mj_cfg = parse_config(mathjax).expect("M3 supports mathjax and bibliography");
    assert_eq!(mj_cfg.math.renderer, "mathjax");
    assert_eq!(mj_cfg.bibliography.scope, BibliographyScope::Chapter);

    // E0301: scope requires deeper context than format provides.
    let bad_scope = r#"
schema_version = 1
[project]
title = "A"
[numbering.counters.theorem]
scope = "section"
format = "{chapter}.{n}"
members = ["theorem"]
"#;
    assert_eq!(parse_config(bad_scope).unwrap_err().code, "E0301");

    // E0301: duplicate member across counters.
    let dup_member = r#"
schema_version = 1
[project]
title = "A"
[numbering.counters.custom]
scope = "chapter"
format = "{chapter}.{n}"
members = ["theorem"]
"#;
    assert_eq!(parse_config(dup_member).unwrap_err().code, "E0301");
}

#[test]
fn path_validator_rejects_traversal_windows_devices_and_backslashes() {
    assert!(validate_rel_posix_path("notes/intro.md").is_ok());
    assert!(validate_rel_posix_path("notes/微积分/连续.md").is_ok());
    assert!(validate_rel_posix_path("dist/html").is_ok());
    for bad in [
        "",
        "/abs/path",
        "notes/a/",
        "../secret.md",
        "notes/../secret.md",
        "notes\\intro.md",
        "C:notes/intro.md",
        "notes/CON.md",
        "notes/nul",
        "notes/COM1.txt",
        "notes/trailing ",
        "notes/trailing.",
    ] {
        assert!(validate_rel_posix_path(bad).is_err(), "must reject {bad:?}");
    }
}

#[test]
fn book_config_supports_multipage_and_rejects_ipynb_or_case_collisions() {
    let multi = r#"
schema_version = 1
[[parts]]
id = "part-a"
title = "A"
[[parts.chapters]]
id = "ch-a"
title = "C"
[[parts.chapters.sections]]
id = "sec-1"
title = "S1"
source = "notes/a.md"
[[parts.chapters.sections]]
id = "sec-2"
title = "S2"
source = "notes/b.md"
"#;
    let parsed = parse_book(multi).expect("M2 supports multi-section book");
    assert_eq!(parsed.parts[0].chapters[0].sections.len(), 2);

    let case_collide = r#"
schema_version = 1
[[parts]]
id = "part-a"
title = "A"
[[parts.chapters]]
id = "ch-a"
title = "C"
[[parts.chapters.sections]]
id = "sec-1"
title = "S1"
source = "notes/Limit.md"
[[parts.chapters.sections]]
id = "sec-2"
title = "S2"
source = "notes/limit.md"
"#;
    assert_eq!(parse_book(case_collide).unwrap_err().code, "E0002");

    let ipynb = r#"
schema_version = 1
[[parts]]
id = "part-a"
title = "A"
[[parts.chapters]]
id = "ch-a"
title = "C"
[[parts.chapters.sections]]
id = "sec-1"
title = "S1"
source = "notes/a.ipynb"
"#;
    let parsed_nb = parse_book(ipynb).expect("M4 supports .ipynb sections");
    assert_eq!(
        parsed_nb.parts[0].chapters[0].sections[0].source,
        "notes/a.ipynb"
    );

    let dup_id = r#"
schema_version = 1
[[parts]]
id = "same-id"
title = "A"
[[parts.chapters]]
id = "same-id"
title = "C"
[[parts.chapters.sections]]
id = "sec-1"
title = "S1"
source = "notes/a.md"
"#;
    assert_eq!(parse_book(dup_id).unwrap_err().code, "E0002");
}
