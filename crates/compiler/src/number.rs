//! Deterministic book-order numbering pass (NUMBERING_SPEC).

use std::collections::{BTreeMap, BTreeSet};
use texel_core::tr;
use texel_core::*;

pub fn assign_numbers(
    book: &BookIr,
    config: &Config,
) -> (BTreeMap<String, String>, Vec<Diagnostic>) {
    let counters = match config.resolved_counters() {
        Ok(c) => c,
        Err(d) => return (BTreeMap::new(), vec![*d]),
    };

    let mut member_to_counter: BTreeMap<String, String> = BTreeMap::new();
    for (name, cfg) in &counters {
        for member in &cfg.members {
            member_to_counter.insert(member.clone(), name.clone());
        }
    }

    let mut state = NumberState {
        counters,
        member_to_counter,
        counts: BTreeMap::new(),
        numbers: BTreeMap::new(),
        used_labels: BTreeSet::new(),
        diagnostics: Vec::new(),
    };

    let mut part_idx = 0u32;
    let mut chapter_idx = 0u32;

    for part in &book.parts {
        part_idx += 1;
        let part_num = if config.numbering.part == "arabic" {
            part_idx.to_string()
        } else {
            to_roman(part_idx)
        };
        if config.publication.is_none()
            || !matches!(part.id.as_str(), BACK_PART | POST_PART | BODY_PART)
        {
            state
                .numbers
                .insert(format!("part:{}", part.id), part_num.clone());
        }

        for (index, chapter) in part.chapters.iter().enumerate() {
            chapter_idx += 1;
            let appendix = config.publication.is_some() && part.id == BACK_PART;
            let article = config
                .publication
                .as_ref()
                .is_some_and(|p| p.is_single_page());
            let ch_num = if appendix {
                excel_letters(index).to_uppercase()
            } else {
                chapter_idx.to_string()
            };
            state
                .numbers
                .insert(format!("ch:{}", chapter.id), ch_num.clone());

            let mut section_idx = 0u32;
            for section in &chapter.sections {
                if !section.is_intro() {
                    section_idx += 1;
                }
                let sec_num = format!("{chapter_idx}.{section_idx}");
                if !article && !section.is_intro() {
                    state.numbers.insert(
                        format!("sec:{}", section.id),
                        if appendix { ch_num.clone() } else { sec_num },
                    );
                }

                let ctx = ScopeContext {
                    first_heading: if config.chapter_page(&part.id) { 3 } else { 2 },
                    part_idx,
                    part_num: &part_num,
                    short: if appendix {
                        Some(&ch_num)
                    } else if article {
                        Some("")
                    } else {
                        None
                    },
                    chapter_idx,
                    section_idx,
                };
                let mut sub_headings = [0u32; 5];
                state.visit_blocks(&section.blocks, &ctx, &mut sub_headings);
            }
        }
    }

    (state.numbers, state.diagnostics)
}

struct ScopeContext<'a> {
    first_heading: u8,
    part_idx: u32,
    part_num: &'a str,
    short: Option<&'a str>,
    chapter_idx: u32,
    section_idx: u32,
}

struct NumberState {
    counters: BTreeMap<String, CounterConfig>,
    member_to_counter: BTreeMap<String, String>,
    counts: BTreeMap<(String, String), u32>,
    numbers: BTreeMap<String, String>,
    used_labels: BTreeSet<(String, String)>,
    diagnostics: Vec<Diagnostic>,
}

impl NumberState {
    fn visit_blocks(&mut self, blocks: &[BlockIr], ctx: &ScopeContext<'_>, sub: &mut [u32; 5]) {
        for block in blocks {
            match &block.value {
                BlockKind::Heading { level, .. } => {
                    if (ctx.first_heading..=6).contains(level) {
                        let idx = (*level - ctx.first_heading) as usize;
                        sub[idx] += 1;
                        for slot in &mut sub[(idx + 1)..] {
                            *slot = 0;
                        }
                        let tail = sub[..=idx]
                            .iter()
                            .map(u32::to_string)
                            .collect::<Vec<_>>()
                            .join(".");
                        let num = match ctx.short {
                            Some("") => tail,
                            Some(prefix) => format!("{prefix}.{tail}"),
                            None => format!("{}.{}.{}", ctx.chapter_idx, ctx.section_idx, tail),
                        };
                        self.numbers.insert(block.meta.key.clone(), num);
                    }
                }
                BlockKind::Environment { env, body, .. } => {
                    if block.meta.numbered {
                        self.assign_counter_number(&block.meta, env, ctx);
                    }
                    self.visit_blocks(body, ctx, sub);
                }
                BlockKind::Equation { .. } => {
                    if block.meta.numbered {
                        self.assign_counter_number(&block.meta, "equation", ctx);
                    }
                }
                BlockKind::Table { .. } => {
                    if block.meta.numbered {
                        self.assign_counter_number(&block.meta, "table", ctx);
                    }
                }
                BlockKind::Figure { embed, .. } => {
                    if block.meta.numbered {
                        self.assign_counter_number(
                            &block.meta,
                            Embed::counter_kind(embed.as_ref()),
                            ctx,
                        );
                    }
                }
                BlockKind::FigureGroup { figures, .. } => {
                    if block.meta.numbered
                        && let Some(group_num) =
                            self.assign_counter_number(&block.meta, "figure-group", ctx)
                    {
                        for (idx, fig) in figures.iter().enumerate() {
                            let sub_num = format!("{group_num}({})", excel_letters(idx));
                            self.numbers.insert(fig.meta.key.clone(), sub_num);
                        }
                    }
                }
                BlockKind::List { items, .. } => {
                    for item in items {
                        self.visit_blocks(item, ctx, sub);
                    }
                }
                BlockKind::Quote { children }
                | BlockKind::Footnote { children, .. }
                | BlockKind::Callout { children, .. } => {
                    self.visit_blocks(children, ctx, sub);
                }
                BlockKind::Tabs { items, .. } => {
                    for tab in items {
                        self.visit_blocks(&tab.children, ctx, sub);
                    }
                }
                BlockKind::Paragraph { .. }
                | BlockKind::Code { .. }
                | BlockKind::Output { .. }
                | BlockKind::Bibliography
                | BlockKind::ThematicBreak => {}
            }
        }
    }

    fn assign_counter_number(
        &mut self,
        meta: &Meta,
        member: &str,
        ctx: &ScopeContext<'_>,
    ) -> Option<String> {
        let Some(counter_name) = self.member_to_counter.get(member).cloned() else {
            self.diagnostics.push(Diagnostic::error(
                "E0301",
                tr!(
                    format,
                    "对象类型 {member} 启用了 numbered=true，但未在 [numbering.counters] 注册 counter",
                    "Object type {member} has numbered=true but no counter in [numbering.counters]",
                    "オブジェクト型 {member} に numbered=true が設定されていますが、[numbering.counters] にカウンターがありません"
                ),
                Some(meta.span.clone()),
            ));
            return None;
        };
        let cfg = &self.counters[&counter_name];
        let scope_key = match cfg.scope {
            CounterScope::Book => String::new(),
            CounterScope::Part => format!("p{}", ctx.part_idx),
            CounterScope::Chapter => format!("c{}", ctx.chapter_idx),
            CounterScope::Section => format!("c{}s{}", ctx.chapter_idx, ctx.section_idx),
        };
        let count = self
            .counts
            .entry((counter_name.clone(), scope_key))
            .or_insert(0);
        *count += 1;
        let n = *count;

        let formatted = match ctx.short {
            Some("") => n.to_string(),
            Some(prefix) => format!("{prefix}.{n}"),
            None => cfg
                .format
                .replace("{part}", ctx.part_num)
                .replace("{chapter}", &ctx.chapter_idx.to_string())
                .replace("{section}", &ctx.section_idx.to_string())
                .replace("{n}", &n.to_string()),
        };

        let label_group = if member == "figure-group" {
            "figure"
        } else {
            member
        };
        if !self
            .used_labels
            .insert((label_group.to_owned(), formatted.clone()))
        {
            self.diagnostics.push(Diagnostic::error(
                "E0301",
                tr!(
                    format,
                    "编号标签碰撞：{member} {formatted}",
                    "Numbering label collision ({member} {formatted})",
                    "番号ラベルが重複しています（{member} {formatted}）"
                ),
                Some(meta.span.clone()),
            ));
        }
        self.numbers.insert(meta.key.clone(), formatted.clone());
        Some(formatted)
    }
}

pub fn excel_letters(mut idx: usize) -> String {
    let mut chars = Vec::new();
    loop {
        chars.push((b'a' + (idx % 26) as u8) as char);
        if idx < 26 {
            break;
        }
        idx = idx / 26 - 1;
    }
    chars.reverse();
    chars.into_iter().collect()
}

pub fn to_roman(mut n: u32) -> String {
    const TABLE: &[(u32, &str)] = &[
        (1000, "M"),
        (900, "CM"),
        (500, "D"),
        (400, "CD"),
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ];
    let mut out = String::new();
    for &(val, sym) in TABLE {
        while n >= val {
            out.push_str(sym);
            n -= val;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::to_roman;

    #[test]
    fn roman_numerals_match_standard_forms() {
        assert_eq!(to_roman(1), "I");
        assert_eq!(to_roman(2), "II");
        assert_eq!(to_roman(4), "IV");
        assert_eq!(to_roman(9), "IX");
        assert_eq!(to_roman(14), "XIV");
    }
}
