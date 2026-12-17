use std::collections::BTreeMap;
use texel_core::ir_v3::*;
use texel_core::*;

fn default_test_config() -> Config {
    Config {
        publication: None,
        schema_version: 2,
        project: ProjectConfig {
            title: "Demo".into(),
            language: "zh-CN".into(),
            output: "dist".into(),
        },
        math: MathConfig::default(),
        numbering: NumberingConfig::default(),
        bibliography: BibliographyConfig::default(),
        notebook: NotebookConfig::default(),
        theme: ThemeConfig::default(),
        table: TableConfig::default(),
        graph: GraphConfig::default(),
        environments: BTreeMap::new(),
    }
}

#[test]
fn engine_config_defaults_and_json_round_trip() {
    let cfg: EngineConfig = serde_json::from_str("{}").expect("empty JSON uses defaults");
    assert_eq!(cfg.graph.max_local_nodes, 300);
    assert!(cfg.math.strict);
    assert!(!cfg.include_drafts);

    let custom_json = r#"{
        "math": { "strict": false, "macros": { "RR": "\\mathbb{R}" } },
        "graph": { "max_local_nodes": 150 },
        "environments": {
            "claim": {
                "numbered": true,
                "counter": "theorem",
                "attributes": {
                    "level": { "type": "int", "required": true }
                }
            }
        },
        "bibliography": {
            "sources": ["refs.bib"],
            "style": "apa",
            "scope": "chapter"
        },
        "include_drafts": true
    }"#;
    let parsed: EngineConfig = serde_json::from_str(custom_json).expect("valid v2 EngineConfig");
    assert!(!parsed.math.strict);
    assert_eq!(
        parsed.math.macros.get("RR").map(String::as_str),
        Some("\\mathbb{R}")
    );
    assert_eq!(parsed.graph.max_local_nodes, 150);
    assert!(parsed.include_drafts);
    assert_eq!(parsed.bibliography.sources, vec!["refs.bib"]);
    assert_eq!(
        parsed.environments["claim"].counter.as_deref(),
        Some("theorem")
    );
}

#[test]
fn numbering_counters_validate_consistent_declarations() {
    let mut cfg = default_test_config();
    cfg.numbering.counters.insert(
        "remark".into(),
        CounterConfig {
            scope: CounterScope::Section,
            format: "{chapter}.{section}.{n}".into(),
            members: vec!["remark".into()],
        },
    );
    let resolved = cfg.resolved_counters().expect("valid counter spec");
    assert!(resolved.contains_key("remark"));

    let mut bad = default_test_config();
    bad.numbering.counters.insert(
        "bad".into(),
        CounterConfig {
            scope: CounterScope::Chapter,
            format: "{chapter}.{n}".into(),
            members: vec![],
        },
    );
    assert_eq!(bad.resolved_counters().unwrap_err().code, "E0301");
}

#[test]
fn id_validation_enforces_lowercase_and_forbids_auto_prefix() {
    assert!(valid_id("thm-cauchy"));
    assert!(valid_id("eq-1"));
    assert!(!valid_id("Thm-Upper"));
    assert!(!valid_id("auto-1"));
    assert!(!valid_id("bad:colon"));
    assert!(!valid_id(""));
}
