---
id: ch-cli-diagnostics
---

# Commands and diagnostics

@ref(guide::ch-cli-diagnostics, text="简体中文") · English · @ref(guide-ja::ch-cli-diagnostics, text="日本語")

## A complete session

Use `texel --version`, `texel --help` or `texel help COMMAND`. Each command accepts `-h` or `--help`. Brackets mark optional arguments. Choose one alternative separated by a vertical bar. Exit status 0 indicates success, 1 typically a document or runtime error, and 2 a CLI or configuration error. Use `--json` where listed to obtain machine-readable output.

```sh
texel create library --project
cd library
texel add book algebra
texel add chapter matrices --book algebra
texel add section spectral --book algebra --chapter matrices
texel add blog svd
texel check
texel build --book algebra
texel watch --blog svd --once
```

This builds `dist/books/algebra/chapters/matrices.html` and `dist/articles/svd/index.html` under `library`. Return to the parent directory for later examples.

### create

```text
texel create <PATH> (--project | --book | --blog) [--collection]
    [--id ID] [--title TITLE] [--language LANG] [--dry-run]
```

Select exactly one v2 root type. `--project` creates a site. Only `--blog` accepts `--collection`. Title defaults to the directory name and ID to its lowercase form or `notes`. The default language is `zh-CN`. With `--dry-run`, create and add list intended changes without writing.

```sh
texel create posts --blog --collection --dry-run
```

### add

```text
texel add <KIND> <ID> [--project PATH] [--title TITLE] [--book ID]
    [--part ID] [--chapter ID] [--notebook] [--dry-run]
```

Use `book` or `blog` to register works. For `part`, `chapter`, `section` or `appendix`, pass `--book` only on multi-work sites. Only chapters take `--part` and require it in a divided book. Only sections take `--chapter` and require it. Use `--notebook` for articles, sections or appendices. The title defaults to the ID. Edit Markdown lists of includes directly. Except for create and init, `--project` selects the root and defaults to the current directory.

```sh
texel add appendix glossary --project library --book algebra --dry-run
```

### format

```text
texel format <FILE> [--project PATH] [--check | --write]
```

Run `texel format notes.md` to print the formatted Markdown without changing the file. Use one project-relative `.md` path with forward slashes. The formatter adds spaces in Chinese prose around Latin words, numbers, selected units and inline elements. It preserves headings, block quotes, code contents, math bodies and links. Review names before using `--write` to replace the file. Never redirect the preview to the input file.

`--check` returns 0 for clean input or 1 for pending changes or syntax errors. It conflicts with `--write`. Invalid paths and I/O errors return 2. Custom environments come from the optional root `texel.toml`. Notebooks are excluded. Run `texel check` separately to resolve references.

### init

```text
texel init [PATH] [--json]
```

`texel init my-notes` creates a v1 sample with two manifests and `notes/intro.md`. Supply an empty or new directory, or omit the path to use the current one.

### check / build

```text
texel check [--project PATH] [--book ID | --blog ID ... | --all-blogs] [--output DIR]
    [--renderer ENGINE] [--math-mode MODE] [--theme NAME] [--execute] [--no-cache] [--json]
texel build [--project PATH] [--book ID | --blog ID ... | --all-blogs] [--output DIR]
    [--renderer ENGINE] [--math-mode MODE] [--theme NAME] [--execute] [--no-cache] [--json]
```

Check validates without publishing or precompiling static math. Build replaces the destination on success. On v2, check, build, watch and serve accept one book, repeated distinct articles or all articles. Omit the selector for the entire project. `--output` overrides the project-relative destination. All registered references are checked.

Use `mathjax` or `katex` and `dynamic` or `static`. Theme names are listed in the output chapter. Only check and build accept `--execute` for trusted notebooks in selected works. `--no-cache` bypasses incremental reuse and execution caches.

```sh
texel check --project library --json
texel build --project library --blog svd --output dist/selected
```

### graph

```text
texel graph [--project PATH] [--focus ID] [--depth 1|2|3] [--max-nodes N]
    [--kind KIND] [--relation REL] [--include-contains] [--backlinks ID] [--json]
```

The default returns the full graph. `--focus` enables local traversal with depth 2 by default. Give a positive node limit, repeat filters or separate values with commas. Include containment explicitly. `--backlinks` queries incoming edges independently. Use qualified IDs in a site graph.

```sh
texel graph --project my-notes --focus thm-sample --depth 2 --json
texel graph --project my-notes --backlinks thm-sample
```

### watch

```text
texel watch [--project PATH] [--book ID | --blog ID ... | --all-blogs] [--output DIR]
    [--debounce-ms MS] [--renderer ENGINE] [--math-mode MODE] [--theme NAME]
    [--no-cache] [--once] [--max-cycles N] [--json]
```

`texel watch --project my-notes --once` builds once and exits. Otherwise the initial build counts toward the positive cycle limit. The default debounce interval is 300 ms. JSON output uses one object per line. Watch and serve never execute notebooks.

### serve

```text
texel serve [--project PATH] [--book ID | --blog ID ... | --all-blogs] [--output DIR]
    [--host HOST] [--port PORT] [--watch] [--renderer ENGINE] [--math-mode MODE]
    [--theme NAME] [--json]
```

`texel serve --project my-notes --port 0 --watch` builds, prints the address and rebuilds on changes. Default `127.0.0.1:8765`. Only loopback hosts `127.0.0.1`, `localhost` and `::1` are allowed. Ports range from 0 to 65535. Zero asks the OS to choose. Stop with Ctrl+C.

### trust

```text
texel trust <NOTEBOOK_REL_PATH> [--project PATH] [--json]
```

After reviewing the code, `texel trust analysis/ftc.ipynb --project examples/textbook` records authorization without running cells. The path is relative to the project root.

### Environment variables

| Variable | Purpose |
|---|---|
| `TEXEL_WORKER_DIR` | Directory containing `texel_worker/` |
| `TEXEL_MATH_WORKER` | Static math script, normally `workers/math/render_math.mjs` |
| `TEXEL_NODE_BIN` | Node.js executable, default `node` |

## Choose the diagnostic language

Texel uses the first nonblank value of `LC_ALL`, `LC_MESSAGES` and `LANG`, in that order. If all three are empty, Windows uses the current user's UI language. Chinese (`zh`) and Japanese (`ja`) select their respective translations. Other languages, `C`, `POSIX` and unknown settings use English.

In Bash, run `LC_ALL=ja_JP.UTF-8 texel check` to see Japanese diagnostics for one command. In a new PowerShell session, run `$env:LC_ALL = "ja-JP"` followed by `texel check`. Restart any running `watch` or `serve` process after changing the language.

Diagnostic language is independent of `project.language`. Scripts should read `code`, `reason` and location fields in JSON. The wording of `message` and `hint` varies by language. Command help and third-party error details may remain in English.

## Read the first error

Run `texel check --project examples/textbook --json`. An E code blocks publication. W codes report warnings. Look for `primary` and `position` first. Follow `related` to a second definition and use `hint` when available. A notebook location can include a cell ID. After a failed build the previous successful output remains available.

## Fix a typo or a title conflict

Line and column numbers start at one. Columns count Unicode scalar values. Byte ranges start at zero and exclude the end offset.

- **Unknown field**. Writing `rendrer = "katex"` in `[math]` produces `E0002` with `reason = "unknown_field"`. Change the key to `renderer`. If that field already exists, reconcile the two entries. When there is no unique close match, check the table containing the key.
- **Title mismatch**. A chapter heading of `# Derivatives` paired with `title = "Limits"` produces `E0105` with `reason = "title_mismatch"`. The primary location points to Markdown. Use `related` and `related_positions` to locate the corresponding manifest value. Edit one title to match the other, keeping the heading level and ID.

Run `texel check` again after editing. Texel leaves the sources unchanged. Other diagnostics can omit `reason` and `related_positions`.

## Code reference

| Code | What to check |
|---|---|
| `E0001` | Choose a supported feature or built-in theme. |
| `E0002` | Check arguments, manifest version, required fields, relative paths and output overlap. Verify BibTeX, CSL and notebook formats. |
| `E0003` | Check permissions, missing files, UTF-8, symlinks, staging paths and preview ports. |
| `E0101` | Close the block, math delimiter, attribute list or reference expression. |
| `E0102` | Remove repeated attributes or reference parameters. |
| `E0103` | Check block contents, attribute names, types and required values. |
| `E0104` | Move custom blocks out of lists and quotes. |
| `E0105` | Match headings and IDs to the manifest. In v2 use H1 for chapters and H2 for sections. Avoid skipped levels. |
| `E0106` | Check include paths, duplicate or circular includes and nesting. Reduce nesting beyond 128 levels. |
| `E0201` | Check missing targets, work qualifiers and graph IDs. |
| `E0202` | Rename duplicate IDs and update references using the related location. |
| `E0204` | Point a proof at a provable statement. |
| `E0205` | A number-only reference needs a numbered target. Use custom text otherwise. |
| `E0206` | Use a valid lowercase ID without the reserved auto- prefix. |
| `W0203` | Align the ID prefix with its object type. |
| `W0601` | Inspect the cycle in explicit dependency edges. |
| `E0301` | Check counter membership, scope placeholders and duplicate labels. |
| `E0401` | Locate the missing citation key in a registered bibliography. |
| `E0402` | Remove duplicate BibTeX keys across files. |
| `E0501` | Review the notebook and authorize its current code and path before executing. |
| `E0502` | Inspect the Python worker, kernel, exception, timeouts and process permissions. |
| `E0505` | Limit a single output to 32 MiB and total notebook output to 128 MiB. |
| `W0501` | Raw cells are displayed as text and never executed. |
| `W0502` | Replace unsupported interactive widgets with saved static output. |
| `E0701` | Check image width (1–100%), alignment, gap (0–64px) and grid areas. Specify either columns or layout. |
| `E0702` | Check asset location, attachment name and extension. Verify the video path, MP4 or WebM header and optional poster. Remove prohibited SVG declarations such as DOCTYPE and ENTITY. |

If E0002 reports unreadable bundled CSL locales, check your Texel installation and retry the same document.
