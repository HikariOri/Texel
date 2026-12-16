# 02 Project configuration

[简体中文](../02-project.md) · **English** · [日本語](../ja/02-project.md) · [Contents](README.md)

## A minimal book

Save these three UTF-8 files as `texel.toml`, `book.toml` and `limits.md` in one empty directory. Run `texel check` followed by `texel build` there. Open `dist/html/chapters/ch-limits.html` and look for equation (1.1). The Chinese project in `examples/minimal-book` uses the same structure.

```toml
# texel.toml
schema_version = 2

[project]
kind = "book"
title = "Math notes"

[math]
renderer = "katex"
```

```toml
# book.toml
schema_version = 2

[book]
id = "analysis"
title = "Math notes"

[[chapters]]
id = "ch-limits"
title = "Limits"
source = "limits.md"
```

```markdown
# Limits

## Sequences {#sec-sequence}

$$
\lim_{n\to\infty}\frac{1}{n}=0
$$ {#eq-limit}
```

## Root manifest

A dash means omitted. Required fields apply when their parent table exists. Use the same schema version in all manifests. Values for file paths are strings with forward slashes, relative to the declaring manifest. Images in prose and included Markdown resolve from the source file. Keep files inside the project, avoid symlinks and never overlap output with inputs, manifests or `.texel`. Configuration paths cannot contain `.` or `..` segments. An absolute Python interpreter path is allowed.

| Field | Type | Default | Meaning |
|---|---|---|---|
| `schema_version` | integer | required | 1 for init, 2 for create |
| `project.title` | string | required | Nonempty title |
| `project.language` | string | `zh-CN` | Nonempty. Reader controls use Chinese for zh and English otherwise |
| `project.output` | path | `dist/html` | Full build destination |
| `project.kind` | string | required | v2 only. Choose book, blog or project |
| `project.id` | string | — | Optional v2 root ID |
| `project.description` | string | — | v2 introduction |
| `appearance.favicon` | path | — | Tab icon |
| `appearance.logo` | path | — | Site logo |
| `appearance.banner` | path | — | Header image |
| `profile.name` | string | required | Nonempty owner name |
| `profile.bio` | string | — | Plain text bio |
| `profile.avatar` | path | — | Profile picture |
| `profile.links` | table[] | `[]` | Ordered external links |
| `profile.links.label` | string | required | Nonempty link text |
| `profile.links.url` | string | required | https://, http:// or mailto: |
| `footer.text` | string | required | Nonempty plain text on every v2 page |
| `about.path` | path | required | Project-relative `.md` file rendered at `about/index.html` (sites and blogs only) |
| `about.title` | string | localized | Optional nonempty nav and fallback title for `[about]` |
| `nav` | table[] | `[]` | Optional custom top-bar items (`label` + site-relative, `#anchor`, or `https/http/mailto` `href`) |
| `books` | table[] | `[]` | Ordered registrations on a v2 project |
| `books.id` | string | required | Must match book.id |
| `books.path` | path | required | Book manifest |
| `blog.path` | path | required | Blog manifest when registered |

Appearance, profile and footer are optional v2 tables. Use `[profile]` on a site or blog only. `kind = "book"` reads the adjacent `book.toml`. A standalone blog defaults to `blog.toml`. A project registers books via `[[books]]` and at most one blog via `[blog]`. See `examples/site/texel.toml`.

## Inheritance and overrides

Defaults apply first, followed by root settings, work settings and CLI overrides. A v2 book may set `[math]`, `[theme]`, `[table]`, `[bibliography]` and `[numbering]` at the top level of `book.toml`. An article may override the first four under its own `[[articles]]`, for example `[articles.math]` or `[articles.table]`. An override replaces a direct field including the entire `macros` or `counters` map or `sources` list. Built-in counters then supply missing definitions. Notebook policy, graph options and environments belong at the root.

| Field | Type | Default | Meaning |
|---|---|---|---|
| `math.renderer` | string | `mathjax` | mathjax or katex |
| `math.mode` | string | `dynamic` | Browser via CDN or static build with Node.js |
| `math.font` | string | `tex` | MathJax defaults to tex in v1, newcm in v2 |
| `math.strict` | boolean | `true` | Strict KaTeX checks |
| `math.macros` | table | `{}` | ASCII letters as keys, TeX strings as values |
| `theme.name` | string | `default` | `default` (sole built-in theme, with light/dark and sans/serif toggles) |
| `table.style` | string | `three-line` | `three-line` (academic booktabs rules) or `normal` (full grid borders with shaded header); overridable per table via `::: table {style="..."}` |
| `bibliography.sources` | string[] | `[]` | Paths to .bib files |
| `bibliography.style` | string | `gb-t-7714-2015-numeric` | Also apa, ieee or a local standalone .csl path |
| `bibliography.scope` | string | `book` | book or chapter |
| `graph.max_local_nodes` | integer | `300` | Positive local node limit |

## Numbering

`numbering.part` is a string, `roman` by default or `arabic`. `numbering.chapter` accepts only `global`. Each `[numbering.counters.NAME]` replaces a whole counter. Supply a string `scope`, string `format` and a nonempty string array `members`. A member can belong to only one counter. All formats require `{n}`. Scope `book` needs nothing else. Add `{part}` for `part`, `{chapter}` for `chapter`, and both `{chapter}` and `{section}` for `section`. Conflicting assignments or missing placeholders produce E0301.

| Counter | Scope | Members |
|---|---|---|
| theorem | section | definition, theorem, lemma, corollary, proposition, axiom, conjecture, property, identity |
| example | section | example, counterexample |
| exercise | section | exercise |
| equation | chapter | equation |
| figure | chapter | figure, figure-group |
| table | chapter | table |
| algorithm | chapter | algorithm |

### Restart at each section

Chapter counters normally display `{chapter}.{n}`. The following uses the default section format instead. Try one override at a time in `tests/m13/fixtures/equations/texel.toml` in the source checkout and run `texel build --project tests/m13/fixtures/equations`.

```toml
[numbering.counters.equation]
scope = "section"
format = "{chapter}.{section}.{n}"
members = ["equation"]
```

### Custom labels

```toml
[numbering.counters.equation]
scope = "chapter"
format = "E{chapter}-{n}"
members = ["equation"]
```

The last equation of chapter one changes from 1.3 to 1.2.1 or E1-3. The reference `@eq-last` keeps its anchor. Close a display with `$$ {#eq-skip numbered=false}` to skip a number without consuming it. The renderer adds parentheses. Individual rows of `aligned`, arbitrary starting values and manual tags are unsupported. Articles show simple numbers and appendices use A.1, B.1 and so on.

## Notebook defaults

| Field | Type | Default | Meaning |
|---|---|---|---|
| `notebook.python` | string | `python` | Interpreter command or path |
| `notebook.kernel_name` | string | `python3` | Installed kernel, ASCII letters, digits, dot, hyphen, underscore |
| `notebook.timeout_sec` | integer | `120` | Positive seconds per cell |
| `notebook.total_timeout_sec` | integer | `600` | Positive seconds per notebook |
| `notebook.echo` | boolean | `true` | Show code |
| `notebook.output` | boolean | `true` | Show output |
| `notebook.eval` | boolean | `true` | Run cells during authorized execution |
| `notebook.warning` | boolean | `true` | Show warnings |
| `notebook.cache` | boolean | `true` | Reuse successful output |
| `notebook.inputs` | string[] | `[]` | Project-relative data paths included in the cache key |

## Custom environments

```toml
[math.macros]
RR = "\\mathbb{R}"

[environments.technique]
title = "Method"
counter = "theorem"

[environments.technique.attributes.difficulty]
type = "string"
required = false
```

Choose a unique name starting with a lowercase ASCII letter, followed by lowercase letters, digits or hyphens. Attribute names may also contain underscores. Avoid reserved names. `title` is a required nonempty string. Optional `style` defaults to the environment name and follows the same naming rules. The optional `counter` names an existing counter. Boolean `numbered` defaults to true when assigned a counter directly or through its members. To enable numbering supply one of these assignments. The optional `attributes` table defaults to empty. Each attribute needs a string `type` of `string`, `int` or `bool`. Boolean `required` defaults to false.

Book and blog fields are listed in the publishing chapter of the manual and in the following sections of the online guide.
