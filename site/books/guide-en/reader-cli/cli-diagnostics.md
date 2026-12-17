---
id: ch-cli-diagnostics
---

# Commands and diagnostics

@ref(guide::ch-cli-diagnostics, text="简体中文") · English · @ref(guide-ja::ch-cli-diagnostics, text="日本語")

## A complete session

Use `texel --version` or `texel <command> --help`. Exit status `0` indicates success, `1` a document or runtime error, and `2` a CLI or configuration error. Pass `--json` where supported for machine-readable output.

```sh
pnpm create texel library
cd library
pnpm install
pnpm exec texel new book algebra --title "Linear Algebra"
pnpm exec texel new chapter matrices --book algebra --title "Matrices"
pnpm exec texel new blog svd --title "SVD Notes"
pnpm exec texel check
pnpm exec texel build --book algebra
pnpm exec texel dev
```

### Scaffolding & `new`

```text
pnpm create texel <DIR>
texel new <book|part|chapter|blog> <SLUG> [--project PATH] [--book ID] [--part ID] [--title TITLE] [--notebook]
```

`pnpm create texel` creates a new v2 project with `texel.config.ts`, `books/`, and `blogs/`. `texel new` scaffolds a book, part, chapter (`.md` or `.ipynb` with `--notebook`), or blog post and updates the parent `index.md` frontmatter list automatically.

### `check` / `build`

```text
texel check [--project PATH] [--book ID | --blog ID ... | --all-blogs] [--execute] [--no-cache] [--json]
texel build [--project PATH] [--book ID | --blog ID ... | --all-blogs] [--output DIR] [--renderer katex|mathjax] [--execute] [--no-cache] [--json]
```

`check` runs the Rust engine for parsing, numbering, cross-reference validation, and security checks without writing HTML. `build` additionally runs the Node.js React 19 SSG pipeline (KaTeX/MathJax + Shiki + Vite assets) and atomically publishes `dist/`.

### `dev`

```text
texel dev [--project PATH] [--host HOST] [--port PORT] [--renderer katex|mathjax]
```

Starts a loopback-only local preview server (`127.0.0.1`, `localhost`, or `::1`) that watches source files and rebuilds automatically on save. `dev` never executes notebooks.

### `graph`

```text
texel graph [--project PATH] [--focus ID] [--depth 1|2|3] [--max-nodes N]
    [--kind KIND] [--relation REL] [--include-contains] [--backlinks ID] [--json]
```

Queries the full or local knowledge graph (or incoming `--backlinks`) directly from the terminal. Use qualified `work::id` names in multi-work projects.

### `format`

```text
texel format <FILE> [--project PATH] [--check | --write]
```

Formats Chinese/Latin/number/inline-math spacing in a project-relative `.md` file without modifying headings, block quotes, code blocks, math bodies, or links. `--check` returns `0` when clean or `1` when edits or syntax errors exist; `--write` updates the file in place.

### `trust`

```text
texel trust <NOTEBOOK_REL_PATH> [--project PATH] [--json]
```

After reviewing the code, authorizes a `.ipynb` file (bound to project root, relative path, and code fingerprint) in `.texel/trust.json` without executing cells.

### Environment variables

| Variable | Purpose |
|---|---|
| `TEXEL_ENGINE_BIN` | Override path to the `texel-engine` Rust binary |
| `TEXEL_WORKER_DIR` | Directory containing `texel_worker/` for `--execute` |

## Choose the diagnostic language

Texel checks `LC_ALL`, `LC_MESSAGES`, and `LANG` in order (falling back to the Windows user UI language when all three are empty), selecting Chinese (`zh`), Japanese (`ja`), or English. Scripts should inspect `code`, `reason`, and position fields in `--json` output.

## Code reference

| Code | What to check |
|---|---|
| `E0001` | Unsupported feature or unknown theme name. |
| `E0002` | Invalid arguments, `texel.config.ts` / frontmatter schema errors (such as mixing `parts` and `chapters`), invalid relative paths, output overlap, or malformed BibTeX/CSL/notebook. |
| `E0003` | Permissions, missing files, invalid UTF-8, symlinks, staging failures, or `dev` port bind errors. |
| `E0101` | Unclosed fence, math delimiter, attribute block, or reference expression. |
| `E0102` | Duplicate attribute, reference parameter, or `#\|` directive key. |
| `E0103` | Unknown attribute, type mismatch, TeX `\label`/`\tag`/`\ref` in math, invalid `::: table` body, or missing required custom attribute. |
| `E0104` | Custom block nested inside a list or blockquote. |
| `E0105` | Missing heading, skipped heading level, or `#` heading mismatch with frontmatter `title`. |
| `E0106` | Nesting depth beyond 128 levels, or deprecated `\include` directive used in v2. |
| `E0201` | Missing target ID, work qualifier, or graph focus ID. |
| `E0202` | Duplicate object ID within the same work (check `related` location). |
| `E0204` | `proof` `of` target is not a provable statement. |
| `E0205` | `format="number"` used on an unnumbered target. |
| `E0206` | Invalid lowercase ASCII ID or reserved `auto-` prefix. |
| `W0203` | Conventional ID prefix does not match object kind. |
| `W0601` | Directed cycle in explicit `depends_on` edges. |
| `E0301` | Counter membership conflict, missing scope placeholder, or label collision. |
| `E0401` / `E0402` | Missing BibTeX citation key or duplicate key across `.bib` files. |
| `E0501` / `E0502` / `E0505` | Untrusted/modified `.ipynb` under `--execute`, worker/kernel timeout or error, or output size limit exceeded. |
| `W0501` / `W0502` | Raw notebook cells or skipped interactive widget outputs. |
| `E0701` / `E0702` | Invalid figure/grid/video attributes, missing media, bad MP4/WebM header, or prohibited SVG `DOCTYPE`/`ENTITY`. |
