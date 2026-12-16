//! Enrich failed loads using the original TOML, before work overrides or sorting.
use crate::{publication::join, resolve::levenshtein};
use std::collections::BTreeMap;
use texel_core::tr;
use texel_core::{Diagnostic, DiagnosticReason, SourceFile, SourceSpan};
use toml::de::{DeTable, DeValue};

#[derive(Clone, Copy)]
pub(super) enum ManifestKind {
    ProjectV1,
    ProjectV2,
    BookV1,
    BookV2,
    Blog,
}

impl ManifestKind {
    // Only used for suggestions after decoding fails. None means a free-form
    // map (such as math.macros) or a scope with no field suggestions.
    fn fields(self, path: &[&str]) -> Option<&'static str> {
        use ManifestKind::*;
        Some(match (self, path) {
            (ProjectV1, []) => {
                "schema_version project math numbering bibliography notebook theme table graph environments"
            }
            (ProjectV2, []) => {
                "schema_version project math numbering bibliography notebook theme table graph environments appearance profile footer about nav books blog"
            }
            (ProjectV1, ["project"]) => "title language output",
            (ProjectV2, ["project"]) => "title language output kind id description",
            (ProjectV2, ["appearance"]) => "logo favicon banner",
            (ProjectV2, ["profile"]) => "name bio avatar links",
            (ProjectV2, ["profile", "links"]) => "label url",
            (ProjectV2, ["footer"]) => "text",
            (ProjectV2, ["about"]) => "path title",
            (ProjectV2, ["nav"]) => "label href",
            (ProjectV2, ["books"]) => "id path",
            (ProjectV2, ["blog"]) => "path",
            (ProjectV1 | ProjectV2, ["graph"]) => "max_local_nodes",
            (ProjectV1 | ProjectV2, ["notebook"]) => {
                "python kernel_name timeout_sec total_timeout_sec echo output eval warning cache inputs"
            }
            (ProjectV1 | ProjectV2, ["environments", _]) => {
                "title numbered counter style attributes"
            }
            (ProjectV1 | ProjectV2, ["environments", _, "attributes", _]) => "type required",
            (BookV1, []) => "schema_version parts",
            (BookV1, ["parts"]) => "id title chapters",
            (BookV1, ["parts", "chapters"]) => "id title sections",
            (BookV2, []) => {
                "schema_version book parts chapters appendices bibliography math theme table numbering"
            }
            (BookV2, ["book"]) => "id title subtitle description cover authors date updated tags",
            (BookV2, ["parts"]) => "id title source chapters",
            (BookV2, ["chapters"] | ["parts", "chapters"]) => "id title source sections tags",
            (BookV1 | BookV2, ["parts", "chapters", "sections"])
            | (BookV2, ["chapters", "sections"] | ["appendices"]) => "id title source",
            (Blog, []) => "schema_version blog articles",
            (Blog, ["blog"]) => "title collection",
            (Blog, ["articles"]) => {
                "id title source date updated summary cover tags authors author bibliography math theme table"
            }
            (ProjectV1 | ProjectV2 | BookV2, ["numbering"]) => "part chapter counters",
            (ProjectV1 | ProjectV2 | BookV2, ["numbering", "counters", _]) => {
                "scope format members"
            }
            (ProjectV1 | ProjectV2 | BookV2, ["math"]) | (Blog, ["articles", "math"]) => {
                "renderer mode strict macros font"
            }
            (ProjectV1 | ProjectV2 | BookV2, ["theme"]) | (Blog, ["articles", "theme"]) => "name",
            (ProjectV1 | ProjectV2 | BookV2, ["table"]) | (Blog, ["articles", "table"]) => "style",
            (ProjectV1 | ProjectV2 | BookV2, ["bibliography"])
            | (Blog, ["articles", "bibliography"]) => "sources style scope",
            _ => return None,
        })
    }

    pub(super) fn explain(
        self,
        name: &str,
        raw: &str,
        original: Box<Diagnostic>,
    ) -> Box<Diagnostic> {
        if original.code != "E0002" || original.reason.is_some() {
            return original;
        }
        let Ok(root) = DeTable::parse(raw) else {
            return original;
        };
        let mut first = None;
        self.find(root.get_ref(), &mut Vec::new(), &mut first);
        let Some(unknown) = first else {
            return original;
        };
        let file = SourceFile::new(name, raw.into());
        let span = SourceSpan::new(name, unknown.range.start, unknown.range.end);
        let mut diag = Diagnostic::error(
            "E0002",
            tr!(
                format,
                "{}不支持配置键「{}」",
                "{} does not support the key “{}”",
                "{}では設定キー「{}」を使用できません",
                unknown.scope,
                unknown.key.escape_debug()
            ),
            Some(span),
        );
        diag.reason = Some(DiagnosticReason::UnknownField);
        diag.position = file.position(unknown.range.start);
        diag.hint = Some(match suggest(unknown.table, unknown.fields, unknown.key) {
            Some(field) => tr!(
                format,
                "相近的配置键是 `{field}`，请核对键名。",
                "Check the spelling. Did you mean `{field}`?",
                "キー名を確認してください。候補は `{field}` です。"
            ),
            None => tr!(
                "请检查该键所属的表，或删除不支持的配置键。",
                "Check the enclosing table or remove the unsupported key.",
                "キーが属するテーブルを確認するか、未対応のキーを削除してください。"
            )
            .into(),
        });
        Box::new(diag)
    }

    fn find<'a>(
        self,
        table: &'a DeTable<'_>,
        path: &mut Vec<&'a str>,
        first: &mut Option<UnknownKey<'a>>,
    ) {
        let fields = self.fields(path);
        for (key, value) in table {
            let key_name = key.get_ref().as_ref();
            if let Some(names) = fields
                && !names
                    .split_ascii_whitespace()
                    .any(|field| field == key_name)
            {
                if first
                    .as_ref()
                    .is_none_or(|prev| key.span().start < prev.range.start)
                {
                    *first = Some(UnknownKey {
                        range: key.span(),
                        key: key_name,
                        table,
                        fields: names,
                        scope: if path.is_empty() {
                            tr!("清单根表", "The root table", "ルートテーブル").into()
                        } else {
                            tr!(
                                format,
                                "表 [{}] ",
                                "Table [{}]",
                                "テーブル [{}]",
                                path.join(".").escape_debug()
                            )
                        },
                    });
                }
                continue;
            }
            path.push(key_name);
            match value.get_ref() {
                DeValue::Table(child) => self.find(child, path, first),
                DeValue::Array(rows) => {
                    for row in rows {
                        if let Some(child) = row.get_ref().as_table() {
                            self.find(child, path, first);
                        }
                    }
                }
                _ => {}
            }
            path.pop();
        }
    }
}

struct UnknownKey<'a> {
    range: std::ops::Range<usize>,
    key: &'a str,
    table: &'a DeTable<'a>,
    fields: &'static str,
    scope: String,
}

fn suggest(table: &DeTable<'_>, fields: &'static str, key: &str) -> Option<&'static str> {
    if !key.is_ascii() || key.is_empty() || key.len() > 32 {
        return None;
    }
    let limit = if key.len() <= 3 { 1 } else { 2 };
    let key = key.to_ascii_lowercase();
    let mut choices: Vec<_> = fields
        .split_ascii_whitespace()
        .filter(|name| !table.contains_key(*name))
        .map(|name| (levenshtein(&key, name), name))
        .filter(|(distance, _)| *distance <= limit)
        .collect();
    choices.sort_unstable();
    let &(distance, name) = choices.first()?;
    choices
        .get(1)
        .is_none_or(|next| next.0 != distance)
        .then_some(name)
}

pub(super) fn title_mismatch(
    span: &SourceSpan,
    level: u8,
    actual: &str,
    expected: &str,
) -> Diagnostic {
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
        "请将 Markdown 的 H{level} 标题文字改为「{expected}」，或将清单中的 `title` 改为「{actual}」。",
        "Change the Markdown H{level} heading to “{expected}” or set `title` in the manifest to “{actual}”.",
        "Markdown の H{level} 見出しを「{expected}」に変更するか、マニフェストの `title` を「{actual}」に変更してください。"
    ));
    d
}

// The v2 chapter reader already carries title spans. For flat H1 sources
// (v1 sections, appendices and posts), match declarations by source path,
// never by repeated title text or by the order in which articles are sorted.
pub(super) fn locate_titles(source: &SourceFile, diagnostics: &mut [Diagnostic]) {
    let mut titles = None;
    for d in diagnostics {
        if d.reason != Some(DiagnosticReason::TitleMismatch) {
            continue;
        }
        if d.related.is_empty()
            && let Some(primary) = &d.primary
        {
            let index = titles.get_or_insert_with(|| {
                let mut index = BTreeMap::new();
                if let Ok(root) = DeTable::parse(&source.text) {
                    collect_titles(root.get_ref(), &source.id, &mut index);
                }
                index
            });
            if let Some(span) = index.get(&primary.source) {
                d.related.push(span.clone());
            }
        }
        if let [span] = d.related.as_slice()
            && span.source == source.id
            && let Some(position) = source.position(span.start)
        {
            d.related_positions = vec![position];
        }
    }
}

fn collect_titles(table: &DeTable<'_>, manifest: &str, index: &mut BTreeMap<String, SourceSpan>) {
    if let Some(path) = table.get("source").and_then(|v| v.get_ref().as_str())
        && let Some(title) = table.get("title")
    {
        let range = title.span();
        index.insert(
            join(manifest, path),
            SourceSpan::new(manifest, range.start, range.end),
        );
    }
    for name in ["parts", "chapters", "sections", "appendices", "articles"] {
        if let Some(rows) = table.get(name).and_then(|v| v.get_ref().as_array()) {
            for row in rows {
                if let Some(child) = row.get_ref().as_table() {
                    collect_titles(child, manifest, index);
                }
            }
        }
    }
}
