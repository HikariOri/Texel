# ADR 0109: Compile-Time TeX Math Macro Expansion in Rust Engine

- Status: Accepted
- Date: 2026-12-28

## Context

`CONFIG_SPEC.md` classifies `math.macros` as a compiler-layer setting sent to `texel-engine`, and `extractEngineConfig` already forwarded it over stdin JSON. However, `texel-engine` never expanded macros: SSG serialized `config.math.macros` into `<body data-math-macros="...">` on every HTML page, and the browser runtime (`packages/texel/client/src/lib/math.ts`) passed the dictionary into KaTeX or MathJax at page load time.

This created several gaps:
1. Emitted IR v3 (`site-ir.json`), hover previews, and search indexes contained unexpanded project macros rather than self-contained TeX.
2. Invalid macro names, malformed `#` placeholders, cyclic definitions, or missing macro arguments were not caught at compile time.
3. Parameterized string macros such as `norm: "\\left\\lVert #1 \\right\\rVert"` worked differently between KaTeX (string syntax) and MathJax (which requires `[body, argc]` tuple syntax).

## Decision

1. **Compile-time TeX macro validation & token-level expansion in `crates/compiler`**
   - Add `crates/compiler/src/math_macros.rs` (`CompiledMathMacros`) without global regex replacement.
   - Validate `math.macros` at the start of `run_engine`: accept ASCII control word names (`[A-Za-z]+`, with optional single leading `\`), reject invalid/duplicate names (`E0002`: `invalid_math_macro_name`, `duplicate_math_macro_name`), validate `#1`..`#9` placeholders / `##` / `\#` (`E0002`: `invalid_math_macro_body`), and detect static reference cycles deterministically (`E0002`: `math_macro_cycle`).
   - Support both zero-argument macros and parameterized macros (`#1`..`#9`, arity inferred from the highest parameter number), nested macro calls, undelimited single-token and `{...}` braced arguments, TeX comment (`%`) and escape (`\\`, `\{`, `\}`) handling, `\verb` and local `\newcommand`/`\renewcommand`/`\def` target preservation, control-word boundary spacing to prevent token gluing (e.g. `\alpha` + `x` -> `\alpha x`), and expansion/size guards (`1000` expansions / `128 KiB`).
   - Expand all IR v3 math sites once during artifact assembly (`BlockIrV3::Equation`, `InlineIrV3::Math`, and structural `title_inlines` on books, parts, chapters, sections, TOCs, blogs, and about pages) after Frontmatter/H1 title matching, emitting `E0107` diagnostics (`math_macro_missing_argument`, `math_macro_unclosed_argument`, `math_macro_expansion_limit`) with source locations on failure.
2. **Remove runtime macro plumbing from SSG & browser client (`packages/texel`)**
   - Enforce matching macro name normalization/validation in `packages/texel/src/config.ts` and add `zh-CN`/`en`/`ja` diagnostic messages in `packages/texel/src/i18n.ts`.
   - Remove `data-math-macros` from `<body ...>` in `packages/texel/src/ssg/pages.tsx` and remove runtime `macros` injection from KaTeX/MathJax setup in `packages/texel/client/src/lib/math.ts` (author-written inline `\newcommand` inside individual formulas remains supported by KaTeX/MathJax).

## Consequences

- `site-ir.json`, HTML `data-tex`, hover previews, and search indexes contain deterministic, renderer-independent expanded TeX for both KaTeX and MathJax.
- Broken macro definitions and invocations fail fast during `texel build` / `texel check` with localized diagnostics and source positions instead of failing at browser render time.
- Copying TeX from rendered formulas (`copy-tex` / MathJax Copy TeX Commands) now produces self-contained standard LaTeX without requiring external macro definitions.
