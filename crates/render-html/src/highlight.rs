//! Deterministic, zero-dependency build-time syntax highlighter for code blocks.
//!
//! Emits `<span class="tx-hl-*">` wrappers while preserving exact original text
//! (HTML-escaped) so `textContent`, copy-paste, offline static builds, hover
//! previews, and all light/dark themes work without external JS libraries.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TokenKind {
    Plain,
    Keyword,
    Type,
    Function,
    String,
    Comment,
    Number,
    Constant,
    Key,
}

impl TokenKind {
    fn class(self) -> Option<&'static str> {
        match self {
            Self::Plain => None,
            Self::Keyword => Some("tx-hl-kw"),
            Self::Type => Some("tx-hl-type"),
            Self::Function => Some("tx-hl-fn"),
            Self::String => Some("tx-hl-str"),
            Self::Comment => Some("tx-hl-cmt"),
            Self::Number => Some("tx-hl-num"),
            Self::Constant => Some("tx-hl-const"),
            Self::Key => Some("tx-hl-key"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Lang {
    Python,
    Rust,
    JsTs,
    CCpp,
    Go,
    Java,
    Julia,
    Shell,
    Json,
    Toml,
    Yaml,
    Markdown,
    Tex,
    Html,
    Css,
    Sql,
}

fn detect_lang(raw: &str) -> Option<Lang> {
    let tag = raw.split_whitespace().next()?.trim().to_ascii_lowercase();
    match tag.as_str() {
        "py" | "python" | "python3" | "py3" => Some(Lang::Python),
        "rs" | "rust" => Some(Lang::Rust),
        "js" | "jsx" | "ts" | "tsx" | "mjs" | "cjs" | "javascript" | "typescript" => {
            Some(Lang::JsTs)
        }
        "c" | "h" | "cpp" | "cxx" | "cc" | "hpp" | "c++" => Some(Lang::CCpp),
        "go" | "golang" => Some(Lang::Go),
        "java" => Some(Lang::Java),
        "jl" | "julia" => Some(Lang::Julia),
        "sh" | "bash" | "zsh" | "shell" | "console" | "pwsh" | "powershell" => Some(Lang::Shell),
        "json" | "jsonc" => Some(Lang::Json),
        "toml" | "ini" => Some(Lang::Toml),
        "yaml" | "yml" => Some(Lang::Yaml),
        "md" | "markdown" | "texel" => Some(Lang::Markdown),
        "tex" | "latex" => Some(Lang::Tex),
        "html" | "xml" | "svg" => Some(Lang::Html),
        "css" => Some(Lang::Css),
        "sql" => Some(Lang::Sql),
        _ => None,
    }
}

/// Highlights `code` for `language` and appends safe HTML directly into `out`.
/// Returns `true` when syntax highlighting was applied, or `false` if plain escaped text was emitted.
pub fn highlight_to_html(language: &str, code: &str, out: &mut String) -> bool {
    let Some(lang) = detect_lang(language) else {
        push_escaped(out, code);
        return false;
    };
    let mut emitter = Emitter { out };
    match lang {
        Lang::Python => lex_code(code, &PYTHON_SPEC, &mut emitter),
        Lang::Rust => lex_code(code, &RUST_SPEC, &mut emitter),
        Lang::JsTs => lex_code(code, &JS_SPEC, &mut emitter),
        Lang::CCpp => lex_code(code, &C_SPEC, &mut emitter),
        Lang::Go => lex_code(code, &GO_SPEC, &mut emitter),
        Lang::Java => lex_code(code, &JAVA_SPEC, &mut emitter),
        Lang::Julia => lex_code(code, &JULIA_SPEC, &mut emitter),
        Lang::Shell => lex_shell(code, &mut emitter),
        Lang::Json => lex_json(code, &mut emitter),
        Lang::Toml => lex_toml(code, &mut emitter),
        Lang::Yaml => lex_yaml(code, &mut emitter),
        Lang::Markdown => lex_markdown(code, &mut emitter),
        Lang::Tex => lex_tex(code, &mut emitter),
        Lang::Html => lex_html(code, &mut emitter),
        Lang::Css => lex_css(code, &mut emitter),
        Lang::Sql => lex_sql(code, &mut emitter),
    }
    true
}

struct Emitter<'a> {
    out: &'a mut String,
}

impl Emitter<'_> {
    fn emit(&mut self, kind: TokenKind, text: &str) {
        if text.is_empty() {
            return;
        }
        if let Some(cls) = kind.class() {
            self.out.push_str("<span class=\"");
            self.out.push_str(cls);
            self.out.push_str("\">");
            push_escaped(self.out, text);
            self.out.push_str("</span>");
        } else {
            push_escaped(self.out, text);
        }
    }
}

fn push_escaped(out: &mut String, text: &str) {
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
}

struct CodeSpec {
    hash_comment: bool,
    slash_comment: bool,
    block_comment: bool,
    triple_quotes: bool,
    backtick_string: bool,
    rust_raw_and_lifetimes: bool,
    c_preprocessor: bool,
    decorators: bool,
    keywords: &'static [&'static str],
    types: &'static [&'static str],
    constants: &'static [&'static str],
    fn_introducers: &'static [&'static str],
}

const PYTHON_SPEC: CodeSpec = CodeSpec {
    hash_comment: true,
    slash_comment: false,
    block_comment: false,
    triple_quotes: true,
    backtick_string: false,
    rust_raw_and_lifetimes: false,
    c_preprocessor: false,
    decorators: true,
    keywords: &[
        "and", "as", "assert", "async", "await", "break", "class", "continue", "def", "del",
        "elif", "else", "except", "finally", "for", "from", "global", "if", "import", "in", "is",
        "lambda", "match", "case", "nonlocal", "not", "or", "pass", "raise", "return", "try",
        "while", "with", "yield",
    ],
    types: &[
        "int", "float", "str", "bool", "bytes", "list", "dict", "set", "tuple", "object", "type",
        "Callable", "Iterable", "Sequence", "Mapping", "Optional", "Union", "Any", "Self",
    ],
    constants: &["True", "False", "None", "NotImplemented", "Ellipsis"],
    fn_introducers: &["def", "class"],
};

const RUST_SPEC: CodeSpec = CodeSpec {
    hash_comment: false,
    slash_comment: true,
    block_comment: true,
    triple_quotes: false,
    backtick_string: false,
    rust_raw_and_lifetimes: true,
    c_preprocessor: false,
    decorators: false,
    keywords: &[
        "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum",
        "extern", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut",
        "pub", "ref", "return", "self", "static", "struct", "super", "trait", "type", "unsafe",
        "use", "where", "while",
    ],
    types: &[
        "bool", "char", "str", "i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16", "u32",
        "u64", "u128", "usize", "f32", "f64", "Self", "String", "Vec", "Option", "Result", "Box",
        "BTreeMap", "HashMap", "Path", "PathBuf",
    ],
    constants: &["true", "false", "Ok", "Err", "Some", "None"],
    fn_introducers: &["fn"],
};

const JS_SPEC: CodeSpec = CodeSpec {
    hash_comment: false,
    slash_comment: true,
    block_comment: true,
    triple_quotes: false,
    backtick_string: true,
    rust_raw_and_lifetimes: false,
    c_preprocessor: false,
    decorators: true,
    keywords: &[
        "as",
        "async",
        "await",
        "break",
        "case",
        "catch",
        "class",
        "const",
        "continue",
        "debugger",
        "default",
        "delete",
        "do",
        "else",
        "enum",
        "export",
        "extends",
        "finally",
        "for",
        "from",
        "function",
        "if",
        "implements",
        "import",
        "in",
        "instanceof",
        "interface",
        "let",
        "new",
        "of",
        "private",
        "protected",
        "public",
        "readonly",
        "return",
        "static",
        "super",
        "switch",
        "this",
        "throw",
        "try",
        "type",
        "typeof",
        "var",
        "void",
        "while",
        "with",
        "yield",
    ],
    types: &[
        "any", "boolean", "bigint", "never", "number", "object", "string", "symbol", "unknown",
        "Array", "Map", "Set", "Promise", "Record", "Date", "Error", "RegExp",
    ],
    constants: &["true", "false", "null", "undefined", "NaN", "Infinity"],
    fn_introducers: &["function", "class"],
};

const C_SPEC: CodeSpec = CodeSpec {
    hash_comment: false,
    slash_comment: true,
    block_comment: true,
    triple_quotes: false,
    backtick_string: false,
    rust_raw_and_lifetimes: false,
    c_preprocessor: true,
    decorators: false,
    keywords: &[
        "auto",
        "break",
        "case",
        "catch",
        "class",
        "const",
        "constexpr",
        "continue",
        "default",
        "delete",
        "do",
        "else",
        "enum",
        "explicit",
        "extern",
        "for",
        "friend",
        "goto",
        "if",
        "inline",
        "namespace",
        "new",
        "noexcept",
        "operator",
        "override",
        "private",
        "protected",
        "public",
        "return",
        "sizeof",
        "static",
        "struct",
        "switch",
        "template",
        "this",
        "throw",
        "try",
        "typedef",
        "typename",
        "union",
        "using",
        "virtual",
        "volatile",
        "while",
    ],
    types: &[
        "bool", "char", "double", "float", "int", "long", "short", "signed", "unsigned", "void",
        "size_t", "int32_t", "int64_t", "uint32_t", "uint64_t", "std", "string", "vector",
    ],
    constants: &["true", "false", "nullptr", "NULL"],
    fn_introducers: &["class", "struct"],
};

const GO_SPEC: CodeSpec = CodeSpec {
    hash_comment: false,
    slash_comment: true,
    block_comment: true,
    triple_quotes: false,
    backtick_string: true,
    rust_raw_and_lifetimes: false,
    c_preprocessor: false,
    decorators: false,
    keywords: &[
        "break",
        "case",
        "chan",
        "const",
        "continue",
        "default",
        "defer",
        "else",
        "fallthrough",
        "for",
        "func",
        "go",
        "goto",
        "if",
        "import",
        "interface",
        "map",
        "package",
        "range",
        "return",
        "select",
        "struct",
        "switch",
        "type",
        "var",
    ],
    types: &[
        "any", "bool", "byte", "error", "float32", "float64", "int", "int8", "int16", "int32",
        "int64", "rune", "string", "uint", "uint8", "uint16", "uint32", "uint64", "uintptr",
    ],
    constants: &["true", "false", "nil", "iota"],
    fn_introducers: &["func"],
};

const JAVA_SPEC: CodeSpec = CodeSpec {
    hash_comment: false,
    slash_comment: true,
    block_comment: true,
    triple_quotes: true,
    backtick_string: false,
    rust_raw_and_lifetimes: false,
    c_preprocessor: false,
    decorators: true,
    keywords: &[
        "abstract",
        "assert",
        "break",
        "case",
        "catch",
        "class",
        "continue",
        "default",
        "do",
        "else",
        "enum",
        "extends",
        "final",
        "finally",
        "for",
        "if",
        "implements",
        "import",
        "instanceof",
        "interface",
        "new",
        "package",
        "private",
        "protected",
        "public",
        "record",
        "return",
        "static",
        "super",
        "switch",
        "synchronized",
        "this",
        "throw",
        "throws",
        "try",
        "var",
        "void",
        "while",
    ],
    types: &[
        "boolean", "byte", "char", "double", "float", "int", "long", "short", "String", "Object",
        "List", "Map", "Set",
    ],
    constants: &["true", "false", "null"],
    fn_introducers: &["class", "interface", "record"],
};

const JULIA_SPEC: CodeSpec = CodeSpec {
    hash_comment: true,
    slash_comment: false,
    block_comment: false,
    triple_quotes: true,
    backtick_string: true,
    rust_raw_and_lifetimes: false,
    c_preprocessor: false,
    decorators: true,
    keywords: &[
        "abstract", "begin", "break", "catch", "const", "continue", "do", "else", "elseif", "end",
        "export", "finally", "for", "function", "global", "if", "import", "in", "let", "local",
        "macro", "module", "mutable", "quote", "return", "struct", "try", "using", "where",
        "while",
    ],
    types: &[
        "Int", "Int64", "Float64", "Bool", "String", "Vector", "Matrix", "Array", "Any", "Nothing",
    ],
    constants: &["true", "false", "nothing", "missing", "Inf", "NaN"],
    fn_introducers: &["function", "struct", "macro"],
};

fn is_ident_start(b: u8) -> bool {
    b.is_ascii_alphabetic() || b == b'_'
}

fn is_ident_continue(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn scan_line_end(bytes: &[u8], mut i: usize) -> usize {
    while i < bytes.len() && bytes[i] != b'\n' {
        i += 1;
    }
    i
}

fn scan_quoted(bytes: &[u8], start: usize, quote: u8, multiline: bool) -> usize {
    let mut i = start + 1;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'\\' && i + 1 < bytes.len() {
            i += 2;
            continue;
        }
        if b == quote {
            return i + 1;
        }
        if !multiline && b == b'\n' {
            return i;
        }
        i += 1;
    }
    bytes.len()
}

fn scan_triple_quoted(bytes: &[u8], start: usize, quote: u8) -> usize {
    let mut i = start + 3;
    while i + 2 < bytes.len() {
        if bytes[i] == b'\\' && i + 1 < bytes.len() {
            i += 2;
            continue;
        }
        if bytes[i] == quote && bytes[i + 1] == quote && bytes[i + 2] == quote {
            return i + 3;
        }
        i += 1;
    }
    bytes.len()
}

fn scan_number(bytes: &[u8], start: usize) -> usize {
    let mut i = start;
    if i + 1 < bytes.len()
        && bytes[i] == b'0'
        && matches!(bytes[i + 1], b'x' | b'X' | b'b' | b'B' | b'o' | b'O')
    {
        i += 2;
        while i < bytes.len() && (bytes[i].is_ascii_hexdigit() || bytes[i] == b'_') {
            i += 1;
        }
        return i;
    }
    while i < bytes.len() && (bytes[i].is_ascii_digit() || bytes[i] == b'_') {
        i += 1;
    }
    if i + 1 < bytes.len() && bytes[i] == b'.' && bytes[i + 1].is_ascii_digit() {
        i += 1;
        while i < bytes.len() && (bytes[i].is_ascii_digit() || bytes[i] == b'_') {
            i += 1;
        }
    }
    if i < bytes.len() && matches!(bytes[i], b'e' | b'E') {
        let save = i;
        i += 1;
        if i < bytes.len() && matches!(bytes[i], b'+' | b'-') {
            i += 1;
        }
        if i < bytes.len() && bytes[i].is_ascii_digit() {
            while i < bytes.len() && (bytes[i].is_ascii_digit() || bytes[i] == b'_') {
                i += 1;
            }
        } else {
            i = save;
        }
    }
    // Optional numeric type suffix (e.g. `42u64`, `1.0f32`, `3j`).
    if i < bytes.len() && bytes[i].is_ascii_alphabetic() {
        while i < bytes.len() && is_ident_continue(bytes[i]) {
            i += 1;
        }
    }
    i
}

fn next_char_end(code: &str, idx: usize) -> usize {
    code[idx..]
        .chars()
        .next()
        .map(|c| idx + c.len_utf8())
        .unwrap_or(code.len())
}

fn lex_code(code: &str, spec: &CodeSpec, out: &mut Emitter<'_>) {
    let bytes = code.as_bytes();
    let len = bytes.len();
    let mut i = 0;
    let mut expect_fn_name = false;

    while i < len {
        let b = bytes[i];

        // Line comments
        if spec.hash_comment && b == b'#' {
            let end = scan_line_end(bytes, i);
            out.emit(TokenKind::Comment, &code[i..end]);
            i = end;
            continue;
        }
        if spec.slash_comment && b == b'/' && i + 1 < len && bytes[i + 1] == b'/' {
            let end = scan_line_end(bytes, i);
            out.emit(TokenKind::Comment, &code[i..end]);
            i = end;
            continue;
        }
        // Block comments /* ... */
        if spec.block_comment && b == b'/' && i + 1 < len && bytes[i + 1] == b'*' {
            let mut j = i + 2;
            while j + 1 < len {
                if bytes[j] == b'*' && bytes[j + 1] == b'/' {
                    j += 2;
                    break;
                }
                j += 1;
            }
            if j + 1 >= len && !(j >= 2 && bytes[j - 2] == b'*' && bytes[j - 1] == b'/') {
                j = len;
            }
            out.emit(TokenKind::Comment, &code[i..j]);
            i = j;
            continue;
        }
        // Rust attributes `#[...]` / `#![...]`
        if spec.rust_raw_and_lifetimes
            && b == b'#'
            && ((i + 1 < len && bytes[i + 1] == b'[')
                || (i + 2 < len && bytes[i + 1] == b'!' && bytes[i + 2] == b'['))
        {
            let mut j = i + 1;
            let mut depth = 0usize;
            while j < len {
                if bytes[j] == b'[' {
                    depth += 1;
                } else if bytes[j] == b']' {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        j += 1;
                        break;
                    }
                } else if bytes[j] == b'\n' {
                    break;
                }
                j += 1;
            }
            out.emit(TokenKind::Key, &code[i..j]);
            i = j;
            continue;
        }
        // C/C++ preprocessor `#include ...`
        if spec.c_preprocessor && b == b'#' && (i == 0 || bytes[i - 1] == b'\n') {
            let mut j = i + 1;
            while j < len && bytes[j].is_ascii_whitespace() && bytes[j] != b'\n' {
                j += 1;
            }
            while j < len && is_ident_continue(bytes[j]) {
                j += 1;
            }
            out.emit(TokenKind::Key, &code[i..j]);
            i = j;
            continue;
        }
        // Decorators / annotations `@name`
        if spec.decorators && b == b'@' && i + 1 < len && is_ident_start(bytes[i + 1]) {
            let mut j = i + 1;
            while j < len && (is_ident_continue(bytes[j]) || bytes[j] == b'.') {
                j += 1;
            }
            out.emit(TokenKind::Key, &code[i..j]);
            i = j;
            continue;
        }
        // Rust raw strings `r#"..."#`
        if spec.rust_raw_and_lifetimes && b == b'r' {
            let mut j = i + 1;
            let mut hashes = 0usize;
            while j < len && bytes[j] == b'#' {
                hashes += 1;
                j += 1;
            }
            if j < len
                && bytes[j] == b'"'
                && (hashes > 0 || i == 0 || !is_ident_continue(bytes[i - 1]))
            {
                j += 1;
                while j < len {
                    if bytes[j] == b'"' {
                        let mut k = j + 1;
                        let mut matched = 0usize;
                        while matched < hashes && k < len && bytes[k] == b'#' {
                            matched += 1;
                            k += 1;
                        }
                        if matched == hashes {
                            j = k;
                            break;
                        }
                    }
                    j += 1;
                }
                out.emit(TokenKind::String, &code[i..j]);
                i = j;
                continue;
            }
        }
        // Python string prefixes (r, f, b, u, rb, fr, ...)
        if spec.triple_quotes && matches!(b, b'r' | b'R' | b'f' | b'F' | b'b' | b'B' | b'u' | b'U')
        {
            let mut p = i + 1;
            if p < len && matches!(bytes[p], b'r' | b'R' | b'f' | b'F' | b'b' | b'B') {
                p += 1;
            }
            if p < len && matches!(bytes[p], b'"' | b'\'') {
                let q = bytes[p];
                let end = if p + 2 < len && bytes[p + 1] == q && bytes[p + 2] == q {
                    scan_triple_quoted(bytes, p, q)
                } else {
                    scan_quoted(bytes, p, q, false)
                };
                out.emit(TokenKind::String, &code[i..end]);
                i = end;
                continue;
            }
        }
        // Triple-quoted strings
        if spec.triple_quotes
            && matches!(b, b'"' | b'\'')
            && i + 2 < len
            && bytes[i + 1] == b
            && bytes[i + 2] == b
        {
            let end = scan_triple_quoted(bytes, i, b);
            out.emit(TokenKind::String, &code[i..end]);
            i = end;
            continue;
        }
        // Double-quoted strings
        if b == b'"' {
            let end = scan_quoted(bytes, i, b'"', false);
            out.emit(TokenKind::String, &code[i..end]);
            i = end;
            continue;
        }
        // Single-quoted strings or Rust lifetimes `'static` / char `'x'`
        if b == b'\'' {
            if spec.rust_raw_and_lifetimes {
                // Char literal `'a'` or `'\n'`
                if i + 2 < len && bytes[i + 1] != b'\\' && bytes[i + 2] == b'\'' {
                    out.emit(TokenKind::String, &code[i..i + 3]);
                    i += 3;
                    continue;
                }
                if i + 3 < len && bytes[i + 1] == b'\\' && bytes[i + 3] == b'\'' {
                    out.emit(TokenKind::String, &code[i..i + 4]);
                    i += 4;
                    continue;
                }
                // Lifetime `'static` / `'a`
                if i + 1 < len && is_ident_start(bytes[i + 1]) {
                    let mut j = i + 1;
                    while j < len && is_ident_continue(bytes[j]) {
                        j += 1;
                    }
                    out.emit(TokenKind::Type, &code[i..j]);
                    i = j;
                    continue;
                }
                out.emit(TokenKind::Plain, &code[i..i + 1]);
                i += 1;
                continue;
            }
            let end = scan_quoted(bytes, i, b'\'', false);
            out.emit(TokenKind::String, &code[i..end]);
            i = end;
            continue;
        }
        // Backtick template/raw strings
        if spec.backtick_string && b == b'`' {
            let end = scan_quoted(bytes, i, b'`', true);
            out.emit(TokenKind::String, &code[i..end]);
            i = end;
            continue;
        }
        // Numbers
        if b.is_ascii_digit() && (i == 0 || !is_ident_continue(bytes[i - 1])) {
            let end = scan_number(bytes, i);
            out.emit(TokenKind::Number, &code[i..end]);
            i = end;
            continue;
        }
        // Identifiers
        if is_ident_start(b) {
            let mut j = i + 1;
            while j < len && is_ident_continue(bytes[j]) {
                j += 1;
            }
            let word = &code[i..j];
            // Rust macro invocation `println!`
            if spec.rust_raw_and_lifetimes && j < len && bytes[j] == b'!' {
                out.emit(TokenKind::Key, &code[i..j + 1]);
                i = j + 1;
                expect_fn_name = false;
                continue;
            }
            let kind = if expect_fn_name {
                expect_fn_name = false;
                TokenKind::Function
            } else if spec.keywords.contains(&word) {
                if spec.fn_introducers.contains(&word) {
                    expect_fn_name = true;
                }
                TokenKind::Keyword
            } else if spec.constants.contains(&word) {
                TokenKind::Constant
            } else if spec.types.contains(&word) {
                TokenKind::Type
            } else if j < len && bytes[j] == b'(' {
                TokenKind::Function
            } else if word.bytes().next().is_some_and(|c| c.is_ascii_uppercase())
                && word.bytes().any(|c| c.is_ascii_lowercase())
            {
                TokenKind::Type
            } else {
                TokenKind::Plain
            };
            out.emit(kind, word);
            i = j;
            continue;
        }

        if !b.is_ascii_whitespace() {
            expect_fn_name = false;
        }
        let end = next_char_end(code, i);
        out.emit(TokenKind::Plain, &code[i..end]);
        i = end;
    }
}

fn lex_shell(code: &str, out: &mut Emitter<'_>) {
    const SHELL_KW: &[&str] = &[
        "if", "then", "else", "elif", "fi", "for", "in", "do", "done", "while", "case", "esac",
        "function", "export", "local", "return", "set", "unset", "foreach",
    ];
    let bytes = code.as_bytes();
    let len = bytes.len();
    let mut i = 0;
    let mut at_cmd = true;

    while i < len {
        let b = bytes[i];
        if b == b'\n' {
            out.emit(TokenKind::Plain, "\n");
            i += 1;
            at_cmd = true;
            continue;
        }
        if b.is_ascii_whitespace() {
            let mut j = i + 1;
            while j < len && bytes[j].is_ascii_whitespace() && bytes[j] != b'\n' {
                j += 1;
            }
            out.emit(TokenKind::Plain, &code[i..j]);
            i = j;
            continue;
        }
        if b == b'#' {
            let end = scan_line_end(bytes, i);
            out.emit(TokenKind::Comment, &code[i..end]);
            i = end;
            continue;
        }
        if b == b'"' || b == b'\'' {
            let end = scan_quoted(bytes, i, b, false);
            out.emit(TokenKind::String, &code[i..end]);
            i = end;
            at_cmd = false;
            continue;
        }
        if b == b'$' {
            let mut j = i + 1;
            if j < len && bytes[j] == b'{' {
                while j < len && bytes[j] != b'}' && bytes[j] != b'\n' {
                    j += 1;
                }
                if j < len && bytes[j] == b'}' {
                    j += 1;
                }
            } else {
                while j < len && is_ident_continue(bytes[j]) {
                    j += 1;
                }
            }
            out.emit(TokenKind::Type, &code[i..j]);
            i = j;
            at_cmd = false;
            continue;
        }
        if matches!(b, b'|' | b';' | b'&') {
            let mut j = i + 1;
            if j < len && bytes[j] == b {
                j += 1;
            }
            out.emit(TokenKind::Keyword, &code[i..j]);
            i = j;
            at_cmd = true;
            continue;
        }
        if b == b'-'
            && !at_cmd
            && i + 1 < len
            && (bytes[i + 1].is_ascii_alphanumeric() || bytes[i + 1] == b'-')
        {
            let mut j = i + 1;
            while j < len && !bytes[j].is_ascii_whitespace() && bytes[j] != b'=' {
                j += 1;
            }
            out.emit(TokenKind::Key, &code[i..j]);
            i = j;
            continue;
        }
        if !b.is_ascii_whitespace() {
            let mut j = i;
            while j < len
                && !bytes[j].is_ascii_whitespace()
                && !matches!(bytes[j], b'"' | b'\'' | b'|' | b';' | b'&' | b'#')
            {
                j = next_char_end(code, j);
            }
            let word = &code[i..j];
            let kind = if SHELL_KW.contains(&word) {
                TokenKind::Keyword
            } else if at_cmd {
                TokenKind::Function
            } else if word.bytes().all(|c| c.is_ascii_digit()) {
                TokenKind::Number
            } else {
                TokenKind::Plain
            };
            out.emit(kind, word);
            i = j;
            at_cmd = false;
        }
    }
}

fn lex_json(code: &str, out: &mut Emitter<'_>) {
    let bytes = code.as_bytes();
    let len = bytes.len();
    let mut i = 0;

    while i < len {
        let b = bytes[i];
        if b == b'/' && i + 1 < len && bytes[i + 1] == b'/' {
            let end = scan_line_end(bytes, i);
            out.emit(TokenKind::Comment, &code[i..end]);
            i = end;
            continue;
        }
        if b == b'"' {
            let end = scan_quoted(bytes, i, b'"', false);
            let mut k = end;
            while k < len && bytes[k].is_ascii_whitespace() {
                k += 1;
            }
            let kind = if k < len && bytes[k] == b':' {
                TokenKind::Key
            } else {
                TokenKind::String
            };
            out.emit(kind, &code[i..end]);
            i = end;
            continue;
        }
        if b.is_ascii_digit() || (b == b'-' && i + 1 < len && bytes[i + 1].is_ascii_digit()) {
            let start = i;
            let end = scan_number(bytes, if b == b'-' { i + 1 } else { i });
            out.emit(TokenKind::Number, &code[start..end]);
            i = end;
            continue;
        }
        if is_ident_start(b) {
            let mut j = i + 1;
            while j < len && is_ident_continue(bytes[j]) {
                j += 1;
            }
            let word = &code[i..j];
            let kind = if matches!(word, "true" | "false" | "null") {
                TokenKind::Constant
            } else {
                TokenKind::Plain
            };
            out.emit(kind, word);
            i = j;
            continue;
        }
        let end = next_char_end(code, i);
        out.emit(TokenKind::Plain, &code[i..end]);
        i = end;
    }
}

fn lex_toml(code: &str, out: &mut Emitter<'_>) {
    let mut offset = 0;
    for chunk in code.split_inclusive('\n') {
        let line = chunk.strip_suffix('\n').unwrap_or(chunk);
        let has_nl = chunk.ends_with('\n');
        let trimmed_start = line.len() - line.trim_start().len();
        out.emit(TokenKind::Plain, &line[..trimmed_start]);
        let rest = &line[trimmed_start..];
        if rest.starts_with('#') {
            out.emit(TokenKind::Comment, rest);
        } else if rest.starts_with('[') {
            if let Some(cmt) = rest.find('#') {
                out.emit(TokenKind::Keyword, &rest[..cmt]);
                out.emit(TokenKind::Comment, &rest[cmt..]);
            } else {
                out.emit(TokenKind::Keyword, rest);
            }
        } else if let Some(eq) = rest.find('=') {
            let key_part = &rest[..eq];
            let key_trimmed = key_part.trim_end();
            out.emit(TokenKind::Key, key_trimmed);
            out.emit(TokenKind::Plain, &key_part[key_trimmed.len()..]);
            out.emit(TokenKind::Plain, "=");
            lex_toml_value(&rest[eq + 1..], out);
        } else {
            lex_toml_value(rest, out);
        }
        if has_nl {
            out.emit(TokenKind::Plain, "\n");
        }
        offset += chunk.len();
    }
    if offset < code.len() {
        out.emit(TokenKind::Plain, &code[offset..]);
    }
}

fn lex_toml_value(val: &str, out: &mut Emitter<'_>) {
    let bytes = val.as_bytes();
    let len = bytes.len();
    let mut i = 0;
    while i < len {
        let b = bytes[i];
        if b == b'#' {
            out.emit(TokenKind::Comment, &val[i..]);
            return;
        }
        if b == b'"' || b == b'\'' {
            let end = scan_quoted(bytes, i, b, false);
            out.emit(TokenKind::String, &val[i..end]);
            i = end;
            continue;
        }
        if b.is_ascii_digit() || (b == b'-' && i + 1 < len && bytes[i + 1].is_ascii_digit()) {
            let end = scan_number(bytes, if b == b'-' { i + 1 } else { i });
            out.emit(TokenKind::Number, &val[i..end]);
            i = end;
            continue;
        }
        if is_ident_start(b) {
            let mut j = i + 1;
            while j < len && is_ident_continue(bytes[j]) {
                j += 1;
            }
            let word = &val[i..j];
            let kind = if matches!(word, "true" | "false") {
                TokenKind::Constant
            } else {
                TokenKind::Plain
            };
            out.emit(kind, word);
            i = j;
            continue;
        }
        let end = next_char_end(val, i);
        out.emit(TokenKind::Plain, &val[i..end]);
        i = end;
    }
}

fn lex_yaml(code: &str, out: &mut Emitter<'_>) {
    for chunk in code.split_inclusive('\n') {
        let line = chunk.strip_suffix('\n').unwrap_or(chunk);
        let has_nl = chunk.ends_with('\n');
        let lead = line.len() - line.trim_start().len();
        out.emit(TokenKind::Plain, &line[..lead]);
        let mut rest = &line[lead..];
        if let Some(after) = rest.strip_prefix("- ") {
            out.emit(TokenKind::Keyword, "- ");
            rest = after;
        }
        if rest.starts_with('#') {
            out.emit(TokenKind::Comment, rest);
        } else if let Some(colon) = rest.find(':') {
            let after_colon = &rest[colon + 1..];
            if after_colon.is_empty() || after_colon.starts_with(' ') {
                out.emit(TokenKind::Key, &rest[..colon]);
                out.emit(TokenKind::Plain, ":");
                lex_toml_value(after_colon, out);
            } else {
                lex_toml_value(rest, out);
            }
        } else {
            lex_toml_value(rest, out);
        }
        if has_nl {
            out.emit(TokenKind::Plain, "\n");
        }
    }
}

fn lex_markdown(code: &str, out: &mut Emitter<'_>) {
    for chunk in code.split_inclusive('\n') {
        let line = chunk.strip_suffix('\n').unwrap_or(chunk);
        let has_nl = chunk.ends_with('\n');
        let trimmed = line.trim_start();
        if trimmed.starts_with('#') {
            out.emit(TokenKind::Keyword, line);
        } else if trimmed.starts_with(":::") {
            if let Some(brace) = line.find('{') {
                out.emit(TokenKind::Keyword, &line[..brace]);
                lex_toml_value(&line[brace..], out);
            } else {
                out.emit(TokenKind::Keyword, line);
            }
        } else if trimmed.starts_with("$$") {
            out.emit(TokenKind::String, line);
        } else {
            lex_markdown_inline(line, out);
        }
        if has_nl {
            out.emit(TokenKind::Plain, "\n");
        }
    }
}

fn lex_markdown_inline(line: &str, out: &mut Emitter<'_>) {
    let bytes = line.as_bytes();
    let len = bytes.len();
    let mut i = 0;
    while i < len {
        let b = bytes[i];
        if b == b'$' {
            let dbl = i + 1 < len && bytes[i + 1] == b'$';
            let mut j = i + if dbl { 2 } else { 1 };
            while j < len {
                if dbl && j + 1 < len && bytes[j] == b'$' && bytes[j + 1] == b'$' {
                    j += 2;
                    break;
                } else if !dbl && bytes[j] == b'$' {
                    j += 1;
                    break;
                }
                j = next_char_end(line, j);
            }
            out.emit(TokenKind::String, &line[i..j]);
            i = j;
            continue;
        }
        if b == b'`' {
            let end = scan_quoted(bytes, i, b'`', false);
            out.emit(TokenKind::Type, &line[i..end]);
            i = end;
            continue;
        }
        if b == b'['
            && i + 1 < len
            && bytes[i + 1] == b'@'
            && let Some(close) = line[i..].find(']')
        {
            out.emit(TokenKind::Function, &line[i..i + close + 1]);
            i += close + 1;
            continue;
        }
        if b == b'@'
            && (i == 0 || !bytes[i - 1].is_ascii_alphanumeric())
            && i + 1 < len
            && is_ident_start(bytes[i + 1])
        {
            let mut j = i + 1;
            while j < len && (is_ident_continue(bytes[j]) || bytes[j] == b'-') {
                j += 1;
            }
            out.emit(TokenKind::Function, &line[i..j]);
            i = j;
            continue;
        }
        let end = next_char_end(line, i);
        out.emit(TokenKind::Plain, &line[i..end]);
        i = end;
    }
}

fn lex_tex(code: &str, out: &mut Emitter<'_>) {
    let bytes = code.as_bytes();
    let len = bytes.len();
    let mut i = 0;
    while i < len {
        let b = bytes[i];
        if b == b'%' {
            let end = scan_line_end(bytes, i);
            out.emit(TokenKind::Comment, &code[i..end]);
            i = end;
            continue;
        }
        if b == b'\\' {
            let mut j = i + 1;
            if j < len && bytes[j].is_ascii_alphabetic() {
                while j < len && bytes[j].is_ascii_alphabetic() {
                    j += 1;
                }
            } else if j < len {
                j = next_char_end(code, j);
            }
            out.emit(TokenKind::Keyword, &code[i..j]);
            i = j;
            continue;
        }
        if matches!(b, b'{' | b'}' | b'[' | b']') {
            out.emit(TokenKind::Type, &code[i..i + 1]);
            i += 1;
            continue;
        }
        if b == b'$' {
            out.emit(TokenKind::String, &code[i..i + 1]);
            i += 1;
            continue;
        }
        let end = next_char_end(code, i);
        out.emit(TokenKind::Plain, &code[i..end]);
        i = end;
    }
}

fn lex_html(code: &str, out: &mut Emitter<'_>) {
    let bytes = code.as_bytes();
    let len = bytes.len();
    let mut i = 0;
    while i < len {
        if code[i..].starts_with("<!--") {
            let end = code[i + 4..]
                .find("-->")
                .map(|p| i + 4 + p + 3)
                .unwrap_or(len);
            out.emit(TokenKind::Comment, &code[i..end]);
            i = end;
            continue;
        }
        if bytes[i] == b'<' {
            let mut j = i + 1;
            if j < len && matches!(bytes[j], b'/' | b'!') {
                j += 1;
            }
            let name_start = j;
            while j < len && (bytes[j].is_ascii_alphanumeric() || matches!(bytes[j], b'-' | b':')) {
                j += 1;
            }
            if j > name_start {
                out.emit(TokenKind::Keyword, &code[i..j]);
                i = j;
                // Scan attributes until `>`
                while i < len && bytes[i] != b'>' {
                    let b = bytes[i];
                    if b == b'"' || b == b'\'' {
                        let end = scan_quoted(bytes, i, b, false);
                        out.emit(TokenKind::String, &code[i..end]);
                        i = end;
                    } else if is_ident_start(b) {
                        let mut k = i + 1;
                        while k < len
                            && (is_ident_continue(bytes[k]) || matches!(bytes[k], b'-' | b':'))
                        {
                            k += 1;
                        }
                        out.emit(TokenKind::Key, &code[i..k]);
                        i = k;
                    } else {
                        let end = next_char_end(code, i);
                        out.emit(TokenKind::Plain, &code[i..end]);
                        i = end;
                    }
                }
                if i < len && bytes[i] == b'>' {
                    out.emit(TokenKind::Keyword, ">");
                    i += 1;
                }
                continue;
            }
        }
        let end = next_char_end(code, i);
        out.emit(TokenKind::Plain, &code[i..end]);
        i = end;
    }
}

fn lex_css(code: &str, out: &mut Emitter<'_>) {
    let bytes = code.as_bytes();
    let len = bytes.len();
    let mut i = 0;
    let mut in_block = false;
    while i < len {
        let b = bytes[i];
        if b == b'/' && i + 1 < len && bytes[i + 1] == b'*' {
            let end = code[i + 2..]
                .find("*/")
                .map(|p| i + 2 + p + 2)
                .unwrap_or(len);
            out.emit(TokenKind::Comment, &code[i..end]);
            i = end;
            continue;
        }
        if b == b'{' {
            in_block = true;
            out.emit(TokenKind::Plain, "{");
            i += 1;
            continue;
        }
        if b == b'}' {
            in_block = false;
            out.emit(TokenKind::Plain, "}");
            i += 1;
            continue;
        }
        if b == b'@' && i + 1 < len && bytes[i + 1].is_ascii_alphabetic() {
            let mut j = i + 1;
            while j < len && (bytes[j].is_ascii_alphanumeric() || bytes[j] == b'-') {
                j += 1;
            }
            out.emit(TokenKind::Keyword, &code[i..j]);
            i = j;
            continue;
        }
        if b == b'"' || b == b'\'' {
            let end = scan_quoted(bytes, i, b, false);
            out.emit(TokenKind::String, &code[i..end]);
            i = end;
            continue;
        }
        if in_block && b == b'#' && i + 1 < len && bytes[i + 1].is_ascii_hexdigit() {
            let mut j = i + 1;
            while j < len && bytes[j].is_ascii_hexdigit() {
                j += 1;
            }
            out.emit(TokenKind::Number, &code[i..j]);
            i = j;
            continue;
        }
        if in_block && b.is_ascii_digit() {
            let mut end = scan_number(bytes, i);
            if end < len && bytes[end] == b'%' {
                end += 1;
            }
            out.emit(TokenKind::Number, &code[i..end]);
            i = end;
            continue;
        }
        if in_block && (b.is_ascii_alphabetic() || b == b'-') {
            let mut j = i + 1;
            while j < len && (bytes[j].is_ascii_alphanumeric() || bytes[j] == b'-') {
                j += 1;
            }
            let mut k = j;
            while k < len && bytes[k] == b' ' {
                k += 1;
            }
            let kind = if k < len && bytes[k] == b':' {
                TokenKind::Key
            } else {
                TokenKind::Plain
            };
            out.emit(kind, &code[i..j]);
            i = j;
            continue;
        }
        let end = next_char_end(code, i);
        out.emit(TokenKind::Plain, &code[i..end]);
        i = end;
    }
}

fn lex_sql(code: &str, out: &mut Emitter<'_>) {
    const SQL_KW: &[&str] = &[
        "SELECT", "FROM", "WHERE", "JOIN", "INNER", "LEFT", "RIGHT", "OUTER", "ON", "GROUP", "BY",
        "ORDER", "ASC", "DESC", "LIMIT", "OFFSET", "INSERT", "INTO", "VALUES", "UPDATE", "SET",
        "DELETE", "CREATE", "TABLE", "INDEX", "VIEW", "DROP", "ALTER", "AS", "AND", "OR", "NOT",
        "NULL", "IS", "IN", "LIKE", "BETWEEN", "CASE", "WHEN", "THEN", "ELSE", "END", "DISTINCT",
        "HAVING", "UNION", "ALL", "PRIMARY", "KEY", "FOREIGN",
    ];
    let bytes = code.as_bytes();
    let len = bytes.len();
    let mut i = 0;
    while i < len {
        let b = bytes[i];
        if b == b'-' && i + 1 < len && bytes[i + 1] == b'-' {
            let end = scan_line_end(bytes, i);
            out.emit(TokenKind::Comment, &code[i..end]);
            i = end;
            continue;
        }
        if b == b'/' && i + 1 < len && bytes[i + 1] == b'*' {
            let end = code[i + 2..]
                .find("*/")
                .map(|p| i + 2 + p + 2)
                .unwrap_or(len);
            out.emit(TokenKind::Comment, &code[i..end]);
            i = end;
            continue;
        }
        if b == b'\'' {
            let end = scan_quoted(bytes, i, b'\'', false);
            out.emit(TokenKind::String, &code[i..end]);
            i = end;
            continue;
        }
        if b.is_ascii_digit() && (i == 0 || !is_ident_continue(bytes[i - 1])) {
            let end = scan_number(bytes, i);
            out.emit(TokenKind::Number, &code[i..end]);
            i = end;
            continue;
        }
        if is_ident_start(b) {
            let mut j = i + 1;
            while j < len && is_ident_continue(bytes[j]) {
                j += 1;
            }
            let word = &code[i..j];
            let upper = word.to_ascii_uppercase();
            let kind = if SQL_KW.contains(&upper.as_str()) {
                TokenKind::Keyword
            } else {
                TokenKind::Plain
            };
            out.emit(kind, word);
            i = j;
            continue;
        }
        let end = next_char_end(code, i);
        out.emit(TokenKind::Plain, &code[i..end]);
        i = end;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strip_spans(html: &str) -> String {
        let mut out = String::new();
        let mut rest = html;
        while let Some(lt) = rest.find('<') {
            out.push_str(&rest[..lt]);
            if let Some(gt) = rest[lt..].find('>') {
                rest = &rest[lt + gt + 1..];
            } else {
                break;
            }
        }
        out.push_str(rest);
        out.replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&quot;", "\"")
            .replace("&#39;", "'")
            .replace("&amp;", "&")
    }

    #[test]
    fn highlights_python_rust_bash_json_toml_markdown_and_preserves_exact_text() {
        let samples = [
            (
                "python",
                "def derivative(f, x, h=1e-6):\n    \"\"\"中文注释\"\"\"\n    return (f(x + h) - f(x - h)) / (2 * h)\n",
                &["tx-hl-kw", "tx-hl-fn", "tx-hl-num", "tx-hl-str"][..],
            ),
            (
                "rust",
                "#[inline]\npub fn safe_div(a: f64) -> Result<f64, &'static str> {\n    println!(\"{a}\");\n    Ok(a)\n}\n",
                &[
                    "tx-hl-key",
                    "tx-hl-kw",
                    "tx-hl-fn",
                    "tx-hl-type",
                    "tx-hl-const",
                ],
            ),
            (
                "bash",
                "texel build --project examples/textbook --theme github # build\n",
                &["tx-hl-fn", "tx-hl-key", "tx-hl-cmt"],
            ),
            (
                "json",
                "{\"renderer\": \"katex\", \"strict\": true, \"n\": 42}\n",
                &["tx-hl-key", "tx-hl-str", "tx-hl-const", "tx-hl-num"],
            ),
            (
                "toml",
                "[math]\nrenderer = \"mathjax\"\nstrict = true\n",
                &["tx-hl-kw", "tx-hl-key", "tx-hl-str", "tx-hl-const"],
            ),
            (
                "markdown",
                "::: theorem {#not-parsed title=\"t\"}\n$$E = mc^2$$\n@thm-ftc [@rudin1976]\n:::\n",
                &["tx-hl-kw", "tx-hl-str", "tx-hl-fn"],
            ),
        ];

        for (lang, src, expected_classes) in samples {
            let mut html = String::new();
            assert!(highlight_to_html(lang, src, &mut html), "lang={lang}");
            for cls in expected_classes {
                assert!(html.contains(cls), "lang={lang} missing {cls} in:\n{html}");
            }
            assert_eq!(strip_spans(&html), src, "text mismatch for lang={lang}");
        }
    }

    #[test]
    fn escapes_xss_and_leaves_plain_blocks_unhighlighted() {
        let mut html = String::new();
        assert!(highlight_to_html(
            "html",
            "<script>alert('x')</script>",
            &mut html
        ));
        assert!(!html.contains("<script>"));
        assert!(html.contains("&lt;script"));

        let mut plain = String::new();
        assert!(!highlight_to_html("", "plain <text>", &mut plain));
        assert_eq!(plain, "plain &lt;text&gt;");
    }
}
