//! Compile-time TeX math macro validation and deterministic token-level expansion.
//!
//! Expands user-configured `math.macros` inside `texel-engine` so emitted JSON IR v3
//! contains renderer-independent, ready-to-render TeX for both KaTeX and MathJax.
//! Supports zero-argument macros (e.g. `RR: "\\mathbb{R}"`) and parameterized macros
//! using `#1`..`#9` placeholders (arity inferred from the highest parameter number).

use std::collections::{BTreeMap, BTreeSet};

/// Maximum number of macro expansions permitted for a single TeX expression.
pub const MAX_MACRO_EXPANSIONS: usize = 1000;

/// Maximum byte length permitted for an expanded TeX expression (DoS/OOM guard).
pub const MAX_EXPANDED_TEX_BYTES: usize = 128 * 1024;

/// Validation error in `math.macros` configuration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MacroConfigError {
    /// Macro key is empty or contains non-ASCII-letter characters (after stripping at most one `\`).
    InvalidName { raw: String },
    /// Two config entries normalize to the same macro name (e.g. `RR` and `\RR`).
    DuplicateName { name: String },
    /// Macro expansion body contains an invalid `#` parameter placeholder.
    InvalidBody { name: String, detail: String },
    /// Macro definitions form a static reference cycle (e.g. `\A -> \B -> \A`).
    Cycle { cycle: Vec<String> },
}

/// Compile-time error while expanding macros in a concrete TeX expression.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MacroExpandError {
    /// Parameterized macro was invoked with fewer arguments than required.
    MissingArgument {
        name: String,
        expected: usize,
        found: usize,
    },
    /// Braced argument `{...}` for a parameterized macro was not closed before end of formula.
    UnclosedArgument { name: String },
    /// Expansion exceeded [`MAX_MACRO_EXPANSIONS`] or [`MAX_EXPANDED_TEX_BYTES`].
    ExpansionLimitExceeded { limit: usize },
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum BodyPart {
    Literal(String),
    Param(usize), // 1-based index (1..=9)
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct CompiledMacro {
    arity: usize,
    parts: Vec<BodyPart>,
}

/// Validated, immutable table of compile-time math macros.
#[derive(Debug, Clone, Default)]
pub struct CompiledMathMacros {
    macros: BTreeMap<String, CompiledMacro>,
}

impl CompiledMathMacros {
    /// Validate and compile a raw `math.macros` map.
    ///
    /// Keys may omit or include a single leading backslash (`RR` or `\RR`).
    /// Macro names must be non-empty ASCII control words (`[A-Za-z]+`).
    pub fn compile(raw: &BTreeMap<String, String>) -> Result<Self, Vec<MacroConfigError>> {
        let mut errors = Vec::new();
        let mut normalized: BTreeMap<String, String> = BTreeMap::new();

        for (raw_key, body) in raw {
            let name = raw_key.strip_prefix('\\').unwrap_or(raw_key);
            if name.is_empty() || !name.bytes().all(|b| b.is_ascii_alphabetic()) {
                errors.push(MacroConfigError::InvalidName {
                    raw: raw_key.clone(),
                });
                continue;
            }
            if normalized.contains_key(name) {
                errors.push(MacroConfigError::DuplicateName {
                    name: name.to_owned(),
                });
                continue;
            }
            normalized.insert(name.to_owned(), body.clone());
        }

        let mut macros = BTreeMap::new();
        for (name, body) in &normalized {
            match parse_macro_body(name, body) {
                Ok(compiled) => {
                    macros.insert(name.clone(), compiled);
                }
                Err(err) => errors.push(err),
            }
        }

        if !macros.is_empty() {
            detect_static_cycles(&normalized, &macros, &mut errors);
        }

        if errors.is_empty() {
            Ok(Self { macros })
        } else {
            Err(errors)
        }
    }

    /// Returns `true` when no macros are configured.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.macros.is_empty()
    }

    /// Expand all configured macros inside a TeX math expression.
    pub fn expand(&self, tex: &str) -> Result<String, MacroExpandError> {
        if self.macros.is_empty() || !tex.contains('\\') {
            return Ok(tex.to_owned());
        }

        let mut frames = vec![InputFrame {
            text: tex.to_owned(),
            pos: 0,
            is_macro: false,
        }];
        let mut out = String::with_capacity(tex.len());
        let mut expansions = 0usize;
        let mut just_finished_macro = false;

        loop {
            while let Some(top) = frames.last() {
                if top.pos >= top.text.len() {
                    let popped = frames.pop().expect("non-empty frames");
                    if popped.is_macro {
                        just_finished_macro = true;
                    }
                } else {
                    break;
                }
            }
            if frames.is_empty() {
                break;
            }

            let next_byte = peek_byte(&frames).expect("non-empty frame");

            // TeX comment: `%` through newline is preserved verbatim.
            if next_byte == b'%' {
                just_finished_macro = false;
                let comment = take_comment(&mut frames);
                push_checked(&mut out, &comment)?;
                continue;
            }

            if next_byte != b'\\' {
                if just_finished_macro
                    && next_byte.is_ascii_alphabetic()
                    && ends_with_control_word(&out)
                {
                    push_checked(&mut out, " ")?;
                }
                just_finished_macro = false;
                let ch = take_char(&mut frames).expect("non-empty frame");
                let mut buf = [0u8; 4];
                push_checked(&mut out, ch.encode_utf8(&mut buf))?;
                continue;
            }

            // Starts with `\`.
            just_finished_macro = false;
            take_byte(&mut frames); // consume `\`

            let Some(after) = peek_byte_in_top_frame(&frames) else {
                // Dangling trailing backslash.
                push_checked(&mut out, "\\")?;
                continue;
            };

            if !after.is_ascii_alphabetic() {
                // Single-character control symbol (`\\`, `\%`, `\{`, `\}`, `\#`, `\,`, ...).
                let ch = take_char(&mut frames).expect("after byte exists");
                push_checked(&mut out, "\\")?;
                let mut buf = [0u8; 4];
                push_checked(&mut out, ch.encode_utf8(&mut buf))?;
                continue;
            }

            let name = take_control_word(&mut frames);

            // Preserve `\verb*?|...|` verbatim without expanding macros inside it.
            if name == "verb" {
                push_checked(&mut out, "\\verb")?;
                let verbatim = take_verb_payload(&mut frames);
                push_checked(&mut out, &verbatim)?;
                continue;
            }

            // Preserve definition targets for inline TeX definition commands so local
            // `\renewcommand{\RR}{...}` does not expand the command name being defined.
            if is_def_command(&name) {
                push_checked(&mut out, "\\")?;
                push_checked(&mut out, &name)?;
                let target = take_def_target(&mut frames);
                push_checked(&mut out, &target)?;
                continue;
            }

            if let Some(mac) = self.macros.get(&name) {
                expansions += 1;
                if expansions > MAX_MACRO_EXPANSIONS {
                    return Err(MacroExpandError::ExpansionLimitExceeded {
                        limit: MAX_MACRO_EXPANSIONS,
                    });
                }

                let mut args = Vec::with_capacity(mac.arity);
                for idx in 0..mac.arity {
                    let arg = read_argument(&mut frames, &name, mac.arity, idx)?;
                    args.push(arg);
                }

                let substituted = substitute_body(mac, &args)?;
                if !substituted.is_empty() {
                    frames.push(InputFrame {
                        text: substituted,
                        pos: 0,
                        is_macro: true,
                    });
                } else {
                    just_finished_macro = true;
                }
            } else {
                push_checked(&mut out, "\\")?;
                push_checked(&mut out, &name)?;
            }
        }

        Ok(out)
    }
}

#[derive(Debug, Clone)]
struct InputFrame {
    text: String,
    pos: usize,
    is_macro: bool,
}

fn push_checked(out: &mut String, s: &str) -> Result<(), MacroExpandError> {
    if out.len().saturating_add(s.len()) > MAX_EXPANDED_TEX_BYTES {
        return Err(MacroExpandError::ExpansionLimitExceeded {
            limit: MAX_MACRO_EXPANSIONS,
        });
    }
    out.push_str(s);
    Ok(())
}

fn parse_macro_body(name: &str, body: &str) -> Result<CompiledMacro, MacroConfigError> {
    let bytes = body.as_bytes();
    let mut parts = Vec::new();
    let mut cur = String::new();
    let mut arity = 0usize;
    let mut i = 0usize;

    while i < bytes.len() {
        match bytes[i] {
            b'\\' => {
                // Keep escape sequences intact (`\\` before `#1`, or `\#` literal hash).
                if i + 1 < bytes.len() {
                    let ch = body[i + 1..].chars().next().expect("valid utf-8");
                    cur.push('\\');
                    cur.push(ch);
                    i += 1 + ch.len_utf8();
                } else {
                    cur.push('\\');
                    i += 1;
                }
            }
            b'#' => {
                if i + 1 >= bytes.len() {
                    return Err(MacroConfigError::InvalidBody {
                        name: name.to_owned(),
                        detail: "trailing `#` without parameter number (use `##` or `\\#` for a literal `#`)".into(),
                    });
                }
                let next = bytes[i + 1];
                if next == b'#' {
                    cur.push('#');
                    i += 2;
                } else if (b'1'..=b'9').contains(&next) {
                    if !cur.is_empty() {
                        parts.push(BodyPart::Literal(std::mem::take(&mut cur)));
                    }
                    let idx = (next - b'0') as usize;
                    arity = arity.max(idx);
                    parts.push(BodyPart::Param(idx));
                    i += 2;
                } else {
                    let bad = body[i + 1..].chars().next().expect("valid utf-8");
                    return Err(MacroConfigError::InvalidBody {
                        name: name.to_owned(),
                        detail: format!(
                            "invalid parameter placeholder `#{bad}` (expected `#1`..`#9` or `##`)"
                        ),
                    });
                }
            }
            _ => {
                let ch = body[i..].chars().next().expect("valid utf-8");
                cur.push(ch);
                i += ch.len_utf8();
            }
        }
    }

    if !cur.is_empty() {
        parts.push(BodyPart::Literal(cur));
    }

    Ok(CompiledMacro { arity, parts })
}

fn detect_static_cycles(
    normalized: &BTreeMap<String, String>,
    macros: &BTreeMap<String, CompiledMacro>,
    errors: &mut Vec<MacroConfigError>,
) {
    let mut graph: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for name in macros.keys() {
        let body = &normalized[name];
        let deps = collect_referenced_macros(body, macros);
        graph.insert(name.clone(), deps);
    }

    // 0 = unvisited, 1 = visiting (on stack), 2 = finished
    let mut state: BTreeMap<String, u8> = BTreeMap::new();
    let mut stack: Vec<String> = Vec::new();
    let mut reported_cycles: BTreeSet<Vec<String>> = BTreeSet::new();

    for node in graph.keys() {
        if state.get(node).copied().unwrap_or(0) == 0 {
            dfs_cycle(node, &graph, &mut state, &mut stack, &mut reported_cycles);
        }
    }

    for cycle in reported_cycles {
        errors.push(MacroConfigError::Cycle { cycle });
    }
}

fn dfs_cycle(
    node: &str,
    graph: &BTreeMap<String, BTreeSet<String>>,
    state: &mut BTreeMap<String, u8>,
    stack: &mut Vec<String>,
    reported: &mut BTreeSet<Vec<String>>,
) {
    state.insert(node.to_owned(), 1);
    stack.push(node.to_owned());

    if let Some(neighbors) = graph.get(node) {
        for next in neighbors {
            match state.get(next).copied().unwrap_or(0) {
                0 => dfs_cycle(next, graph, state, stack, reported),
                1 => {
                    if let Some(start) = stack.iter().position(|n| n == next) {
                        let mut cycle = stack[start..].to_vec();
                        // Canonicalize rotation by lexicographically smallest member for determinism.
                        if let Some((min_idx, _)) =
                            cycle.iter().enumerate().min_by(|(_, a), (_, b)| a.cmp(b))
                        {
                            cycle.rotate_left(min_idx);
                        }
                        if let Some(first) = cycle.first().cloned() {
                            cycle.push(first);
                        }
                        reported.insert(cycle);
                    }
                }
                _ => {}
            }
        }
    }

    stack.pop();
    state.insert(node.to_owned(), 2);
}

fn collect_referenced_macros(
    body: &str,
    macros: &BTreeMap<String, CompiledMacro>,
) -> BTreeSet<String> {
    let mut refs = BTreeSet::new();
    let mut frames = vec![InputFrame {
        text: body.to_owned(),
        pos: 0,
        is_macro: false,
    }];

    while let Some(b) = peek_byte(&frames) {
        if b == b'%' {
            let _ = take_comment(&mut frames);
            continue;
        }
        if b != b'\\' {
            let _ = take_char(&mut frames);
            continue;
        }
        take_byte(&mut frames);
        let Some(after) = peek_byte(&frames) else {
            break;
        };
        if !after.is_ascii_alphabetic() {
            let _ = take_char(&mut frames);
            continue;
        }
        let cmd = take_control_word(&mut frames);
        if cmd == "verb" {
            let _ = take_verb_payload(&mut frames);
            continue;
        }
        if is_def_command(&cmd) {
            let _ = take_def_target(&mut frames);
            continue;
        }
        if macros.contains_key(&cmd) {
            refs.insert(cmd);
        }
    }

    refs
}

fn substitute_body(mac: &CompiledMacro, args: &[String]) -> Result<String, MacroExpandError> {
    let mut out = String::new();
    for part in &mac.parts {
        let piece = match part {
            BodyPart::Literal(lit) => lit.as_str(),
            BodyPart::Param(idx) => args[*idx - 1].as_str(),
        };
        if piece.is_empty() {
            continue;
        }
        if piece.as_bytes()[0].is_ascii_alphabetic() && ends_with_control_word(&out) {
            push_checked(&mut out, " ")?;
        }
        push_checked(&mut out, piece)?;
    }
    Ok(out)
}

/// Returns `true` if `s` ends with an unescaped TeX control word (`\` + `[A-Za-z]+`).
fn ends_with_control_word(s: &str) -> bool {
    let bytes = s.as_bytes();
    let mut i = bytes.len();
    while i > 0 && bytes[i - 1].is_ascii_alphabetic() {
        i -= 1;
    }
    if i == bytes.len() || i == 0 || bytes[i - 1] != b'\\' {
        return false;
    }
    let mut slashes = 0usize;
    while i > 0 && bytes[i - 1] == b'\\' {
        slashes += 1;
        i -= 1;
    }
    slashes % 2 == 1
}

fn is_def_command(name: &str) -> bool {
    matches!(
        name,
        "newcommand"
            | "renewcommand"
            | "providecommand"
            | "DeclareMathOperator"
            | "def"
            | "gdef"
            | "edef"
            | "xdef"
            | "let"
    )
}

fn pop_empty_frames(frames: &mut Vec<InputFrame>) {
    while let Some(top) = frames.last() {
        if top.pos >= top.text.len() {
            frames.pop();
        } else {
            break;
        }
    }
}

fn peek_byte(frames: &[InputFrame]) -> Option<u8> {
    for frame in frames.iter().rev() {
        if frame.pos < frame.text.len() {
            return Some(frame.text.as_bytes()[frame.pos]);
        }
    }
    None
}

fn peek_byte_in_top_frame(frames: &[InputFrame]) -> Option<u8> {
    let top = frames.last()?;
    if top.pos < top.text.len() {
        Some(top.text.as_bytes()[top.pos])
    } else {
        None
    }
}

fn take_byte(frames: &mut Vec<InputFrame>) -> Option<u8> {
    pop_empty_frames(frames);
    let top = frames.last_mut()?;
    let b = top.text.as_bytes()[top.pos];
    top.pos += 1;
    Some(b)
}

fn take_char(frames: &mut Vec<InputFrame>) -> Option<char> {
    pop_empty_frames(frames);
    let top = frames.last_mut()?;
    let ch = top.text[top.pos..].chars().next()?;
    top.pos += ch.len_utf8();
    Some(ch)
}

fn take_control_word(frames: &mut Vec<InputFrame>) -> String {
    pop_empty_frames(frames);
    let Some(top) = frames.last_mut() else {
        return String::new();
    };
    let start = top.pos;
    let bytes = top.text.as_bytes();
    while top.pos < bytes.len() && bytes[top.pos].is_ascii_alphabetic() {
        top.pos += 1;
    }
    top.text[start..top.pos].to_owned()
}

fn take_comment(frames: &mut Vec<InputFrame>) -> String {
    pop_empty_frames(frames);
    let Some(top) = frames.last_mut() else {
        return String::new();
    };
    let start = top.pos;
    if let Some(rel_nl) = top.text[start..].find('\n') {
        top.pos = start + rel_nl + 1;
    } else {
        top.pos = top.text.len();
    }
    top.text[start..top.pos].to_owned()
}

fn take_verb_payload(frames: &mut Vec<InputFrame>) -> String {
    let mut out = String::new();
    if peek_byte(frames) == Some(b'*') {
        out.push('*');
        take_byte(frames);
    }
    let Some(delim) = take_char(frames) else {
        return out;
    };
    out.push(delim);
    while let Some(ch) = take_char(frames) {
        out.push(ch);
        if ch == delim {
            break;
        }
    }
    out
}

fn take_def_target(frames: &mut Vec<InputFrame>) -> String {
    let mut out = String::new();
    if peek_byte(frames) == Some(b'*') {
        out.push('*');
        take_byte(frames);
    }
    while let Some(b) = peek_byte(frames) {
        if b.is_ascii_whitespace() {
            out.push(b as char);
            take_byte(frames);
        } else {
            break;
        }
    }
    match peek_byte(frames) {
        Some(b'{') => {
            // Preserve `{ \cmd }` without expanding `\cmd`.
            let mut depth = 0usize;
            while let Some(b) = peek_byte(frames) {
                if b == b'\\' {
                    out.push('\\');
                    take_byte(frames);
                    if let Some(after) = peek_byte(frames) {
                        if after.is_ascii_alphabetic() {
                            out.push_str(&take_control_word(frames));
                        } else if let Some(ch) = take_char(frames) {
                            out.push(ch);
                        }
                    }
                    continue;
                }
                let ch = take_char(frames).expect("non-empty");
                out.push(ch);
                if ch == '{' {
                    depth += 1;
                } else if ch == '}' {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                }
            }
        }
        Some(b'\\') => {
            out.push('\\');
            take_byte(frames);
            if let Some(after) = peek_byte(frames) {
                if after.is_ascii_alphabetic() {
                    out.push_str(&take_control_word(frames));
                } else if let Some(ch) = take_char(frames) {
                    out.push(ch);
                }
            }
        }
        _ => {}
    }
    out
}

fn read_argument(
    frames: &mut Vec<InputFrame>,
    macro_name: &str,
    expected: usize,
    found: usize,
) -> Result<String, MacroExpandError> {
    // Skip spaces and comments between macro name / previous argument and next argument.
    loop {
        match peek_byte(frames) {
            Some(b) if b.is_ascii_whitespace() => {
                take_byte(frames);
            }
            Some(b'%') => {
                let _ = take_comment(frames);
            }
            _ => break,
        }
    }

    let Some(first) = peek_byte(frames) else {
        return Err(MacroExpandError::MissingArgument {
            name: macro_name.to_owned(),
            expected,
            found,
        });
    };

    if first == b'}' {
        return Err(MacroExpandError::MissingArgument {
            name: macro_name.to_owned(),
            expected,
            found,
        });
    }

    if first == b'{' {
        take_byte(frames); // consume opening `{`
        let mut arg = String::new();
        let mut depth = 1usize;

        while let Some(b) = peek_byte(frames) {
            if b == b'%' {
                let comment = take_comment(frames);
                push_checked(&mut arg, &comment)?;
                continue;
            }
            if b == b'\\' {
                take_byte(frames);
                push_checked(&mut arg, "\\")?;
                if let Some(after) = peek_byte(frames) {
                    if after.is_ascii_alphabetic() {
                        let word = take_control_word(frames);
                        push_checked(&mut arg, &word)?;
                    } else if let Some(ch) = take_char(frames) {
                        let mut buf = [0u8; 4];
                        push_checked(&mut arg, ch.encode_utf8(&mut buf))?;
                    }
                }
                continue;
            }
            let ch = take_char(frames).expect("non-empty");
            if ch == '{' {
                depth += 1;
                push_checked(&mut arg, "{")?;
            } else if ch == '}' {
                depth -= 1;
                if depth == 0 {
                    return Ok(arg);
                }
                push_checked(&mut arg, "}")?;
            } else {
                let mut buf = [0u8; 4];
                push_checked(&mut arg, ch.encode_utf8(&mut buf))?;
            }
        }

        return Err(MacroExpandError::UnclosedArgument {
            name: macro_name.to_owned(),
        });
    }

    // Undelimited single-token argument.
    if first == b'\\' {
        take_byte(frames);
        let mut arg = String::from("\\");
        if let Some(after) = peek_byte(frames) {
            if after.is_ascii_alphabetic() {
                arg.push_str(&take_control_word(frames));
            } else if let Some(ch) = take_char(frames) {
                arg.push(ch);
            }
        }
        return Ok(arg);
    }

    let ch = take_char(frames).expect("non-empty");
    Ok(ch.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn compile_pairs(pairs: &[(&str, &str)]) -> CompiledMathMacros {
        let map = pairs
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect();
        CompiledMathMacros::compile(&map).expect("valid macro definitions")
    }

    #[test]
    fn expands_zero_arg_macros_respecting_token_boundaries() {
        let m = compile_pairs(&[
            ("RR", r"\mathbb{R}"),
            ("NN", r"\mathbb{N}"),
            ("eps", r"\varepsilon"),
        ]);
        assert_eq!(
            m.expand(r"\NN\subset\RR, \eps>0").unwrap(),
            r"\mathbb{N}\subset\mathbb{R}, \varepsilon>0"
        );
        // Must NOT match prefix of a longer control word.
        assert_eq!(m.expand(r"\RRx + \epsilon").unwrap(), r"\RRx + \epsilon");
        // Must NOT treat `\\RR` (line break followed by `RR`) as `\RR`.
        assert_eq!(m.expand(r"a \\RR + \RR").unwrap(), r"a \\RR + \mathbb{R}");
        // Comments stay untouched.
        assert_eq!(
            m.expand("% \\RR comment\n\\RR").unwrap(),
            "% \\RR comment\n\\mathbb{R}"
        );
    }

    #[test]
    fn expands_parameterized_macros_and_nesting() {
        let m = compile_pairs(&[
            ("eps", r"\varepsilon"),
            ("norm", r"\left\lVert #1 \right\rVert"),
            ("ip", r"\langle #1, #2 \rangle"),
            ("normsq", r"\norm{#1}^2"),
            ("myNorm", r"\norm"),
        ]);
        assert_eq!(
            m.expand(r"\norm{x} = \sqrt{\ip{x}{x}}").unwrap(),
            r"\left\lVert x \right\rVert = \sqrt{\langle x, x \rangle}"
        );
        assert_eq!(
            m.expand(r"\normsq{x + \eps}").unwrap(),
            r"\left\lVert x + \varepsilon \right\rVert^2"
        );
        // Single-token undelimited arguments and macro aliases forwarding arguments.
        assert_eq!(m.expand(r"\norm x").unwrap(), r"\left\lVert x \right\rVert");
        assert_eq!(
            m.expand(r"\norm\eps").unwrap(),
            r"\left\lVert \varepsilon \right\rVert"
        );
        assert_eq!(
            m.expand(r"\myNorm{a_{i,j}}").unwrap(),
            r"\left\lVert a_{i,j} \right\rVert"
        );
        // Escaped braces inside braced arguments must not close early.
        assert_eq!(
            m.expand(r"\norm{\{x_n\}}").unwrap(),
            r"\left\lVert \{x_n\} \right\rVert"
        );
    }

    #[test]
    fn prevents_control_word_gluing_after_expansion() {
        let m = compile_pairs(&[
            ("a", r"\alpha"),
            ("f", r"\alpha#1"),
            ("g", r"#1x"),
            ("id", r"#1"),
            ("pair", r"#1#2"),
        ]);
        assert_eq!(m.expand(r"\f{x}").unwrap(), r"\alpha x");
        assert_eq!(m.expand(r"\g{\alpha}").unwrap(), r"\alpha x");
        assert_eq!(m.expand(r"\g{y}").unwrap(), r"yx");
        assert_eq!(m.expand(r"\pair{\id{\a}}{x}").unwrap(), r"\alpha x");
        assert_eq!(m.expand(r"\pair{1}{x}").unwrap(), r"1x");
    }

    #[test]
    fn handles_hash_escapes_and_local_redefinitions() {
        let m = compile_pairs(&[
            ("RR", r"\mathbb{R}"),
            ("hash", r"\#"),
            ("dbl", r"##1"),
            ("br", r"\\#1"),
        ]);
        assert_eq!(
            m.expand(r"\hash + \dbl + \br{x}").unwrap(),
            r"\# + #1 + \\x"
        );
        assert_eq!(
            m.expand(r"\renewcommand{\RR}{\mathbf{R}} \RR").unwrap(),
            r"\renewcommand{\RR}{\mathbf{R}} \mathbb{R}"
        );
        assert_eq!(
            m.expand(r"\verb|\RR| + \RR").unwrap(),
            r"\verb|\RR| + \mathbb{R}"
        );
    }

    #[test]
    fn accepts_optional_single_leading_backslash_and_rejects_invalid_names() {
        let ok = compile_pairs(&[(r"\RR", r"\mathbb{R}")]);
        assert_eq!(ok.expand(r"\RR").unwrap(), r"\mathbb{R}");

        for bad in ["", "\\", r"\\RR", "R1", "R R", "α"] {
            let map = BTreeMap::from([(bad.to_owned(), "x".to_owned())]);
            let errs = CompiledMathMacros::compile(&map).unwrap_err();
            assert!(
                errs.iter()
                    .any(|e| matches!(e, MacroConfigError::InvalidName { .. })),
                "expected InvalidName for `{bad}`, got {errs:?}"
            );
        }

        let dup = BTreeMap::from([
            ("RR".to_owned(), r"\mathbb{R}".to_owned()),
            (r"\RR".to_owned(), r"\mathbf{R}".to_owned()),
        ]);
        let errs = CompiledMathMacros::compile(&dup).unwrap_err();
        assert!(
            errs.iter()
                .any(|e| matches!(e, MacroConfigError::DuplicateName { name } if name == "RR"))
        );
    }

    #[test]
    fn rejects_invalid_parameter_placeholders() {
        for body in ["#0", "#a", "#"] {
            let map = BTreeMap::from([("bad".to_owned(), body.to_owned())]);
            let errs = CompiledMathMacros::compile(&map).unwrap_err();
            assert!(
                errs.iter().any(
                    |e| matches!(e, MacroConfigError::InvalidBody { name, .. } if name == "bad")
                ),
                "expected InvalidBody for `{body}`, got {errs:?}"
            );
        }
    }

    #[test]
    fn detects_static_cycles_and_dynamic_expansion_limits() {
        let self_cycle = BTreeMap::from([("RR".to_owned(), r"\RR".to_owned())]);
        let errs = CompiledMathMacros::compile(&self_cycle).unwrap_err();
        assert_eq!(
            errs,
            vec![MacroConfigError::Cycle {
                cycle: vec!["RR".into(), "RR".into()]
            }]
        );

        let mutual = BTreeMap::from([
            ("A".to_owned(), r"\B".to_owned()),
            ("B".to_owned(), r"\A".to_owned()),
        ]);
        let errs = CompiledMathMacros::compile(&mutual).unwrap_err();
        assert_eq!(
            errs,
            vec![MacroConfigError::Cycle {
                cycle: vec!["A".into(), "B".into(), "A".into()]
            }]
        );

        // Dynamic infinite recursion via higher-order argument application.
        let dyn_loop = compile_pairs(&[("apply", "#1{#1}")]);
        assert!(matches!(
            dyn_loop.expand(r"\apply{\apply}"),
            Err(MacroExpandError::ExpansionLimitExceeded { .. })
        ));
    }

    #[test]
    fn reports_missing_and_unclosed_arguments() {
        let m = compile_pairs(&[("ip", r"\langle #1, #2 \rangle")]);
        assert_eq!(
            m.expand(r"\ip{x}"),
            Err(MacroExpandError::MissingArgument {
                name: "ip".into(),
                expected: 2,
                found: 1,
            })
        );
        assert_eq!(
            m.expand(r"\ip{x}{y"),
            Err(MacroExpandError::UnclosedArgument { name: "ip".into() })
        );
    }
}
