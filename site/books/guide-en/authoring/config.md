---
id: ch-config
---

# Configuration and publishing

@ref(guide::ch-config, text="简体中文") · English · @ref(guide-ja::ch-config, text="日本語")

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

## Choose what to publish

Run this sequence in a writable parent directory. The final command produces `library/dist/html/index.html`.

```sh
texel create library --project
texel add book algebra --project library
texel add chapter matrices --book algebra --project library
texel add section spectral --chapter matrices --book algebra --project library
texel add appendix glossary --book algebra --project library
texel add blog svd --project library
texel add blog geometry --project library
texel build --project library
```

For a standalone work, choose one of these patterns. A single article starts at `index.md`. Adding a second article makes the home page a list. A collection always shows a list.

```sh
texel create textbook --book
texel add chapter limits --project textbook
texel add section sequences --chapter limits --project textbook
texel create article --blog --id euler
texel create posts --blog --collection
texel add blog first --project posts
```

### Site metadata

Start with `examples/site`. The following root tables refer to its existing assets. The owner appears on the home page. The footer appears on every page. Use one registration per book. A book carries its own metadata in `book.toml`.

```toml
schema_version = 2
[project]
kind = "project"
title = "Algebra"
language = "en"
[appearance]
logo = "assets/logo.svg"
favicon = "assets/favicon.svg"
banner = "assets/banner.svg"
[profile]
name = "Lin"
bio = "Notes on linear algebra"
avatar = "assets/avatar.svg"
[[profile.links]]
label = "GitHub"
url = "https://github.com/HikariOri/Texel"
[footer]
text = "© 2026 Lin"
[[books]]
id = "algebra"
path = "books/algebra/book.toml"
[blog]
path = "blog/blog.toml"
```

## Book manifest fields

A v1 `book.toml` requires `schema_version = 1` and nonempty `[[parts]]`, `[[parts.chapters]]` and `[[parts.chapters.sections]]` arrays. The title comes from the project. In v2 set `schema_version = 2` and supply `[book]`. An empty book is valid. The following metadata belongs to v2.

| Field | Type | Default | Meaning |
|---|---|---|---|
| `book.id` | string | required | Unique work ID |
| `book.title` | string | required | Nonempty book title |
| `book.subtitle` | string | — | Subtitle |
| `book.authors` | string[] | `[]` | Ordered author names |
| `book.date` | string | — | First publication, quoted YYYY-MM-DD |
| `book.updated` | string | — | Last update, same format, no earlier than date |
| `book.description` | string | — | Description |
| `book.cover` | path | — | Book cover |
| `book.tags` | string[] | `[]` | Book-level topic labels (deduplicated, non-empty) |
| `parts` | table[] | `[]` | Optional divisions in reading order |
| `chapters` | table[] | `[]` | Root chapters or children of a part (each may declare chapter-level `tags`) |
| `sections` | table[] | — | Ordered children of a chapter |
| `appendices` | table[] | `[]` | Root appendices A, B and onwards |

Each part, chapter, section and appendix needs string fields `id` and `title`. IDs must start with a lowercase ASCII letter and contain only lowercase ASCII letters, digits, underscores and hyphens. The prefix `auto-` is reserved. Do not use `part-texel-body`, `part-texel-post` or `part-texel-appendices` for parts. Each section or appendix requires a `source` path to one `.md` or `.ipynb` file. Use a source only once. Drop obsolete `book.layout`. Use `authors` for books.

## One page per chapter

Choose either root chapters or parts. With parts, add a part before adding a chapter and pass `--part ID` to `add chapter`. For each parent independently choose a nonempty list of child tables or a Markdown `source`. Giving both is E0002. Here is the part table for a two-chapter book.

```toml
[[parts]]
id = "part-basic"
title = "Basics"
source = "basic/index.md"
```

In `basic/index.md` the matching H1 is optional. Each directive starts at column one. Only Markdown files can be included.

```markdown
# Basics

\include{limits/index.md}
\include{continuity.md}
```

The equivalent TOML replaces the part above. Leave the two chapter files unchanged.

```toml
[[parts]]
id = "part-basic"
title = "Basics"
[[parts.chapters]]
id = "ch-limits"
title = "Limits"
source = "basic/limits/index.md"
[[parts.chapters]]
id = "ch-continuity"
title = "Continuity"
source = "basic/continuity.md"
```

Use the following in `basic/limits/index.md`. Paths resolve from the file containing the directive. Each section starts with H2. A section cannot include another file. Never mix H2 sections with includes in one chapter or add prose after the include list starts. A chapter may instead contain only an H1 and prose.

```markdown
# Limits {#ch-limits}

\include{sequence.md}
\include{function.md}
```

Write `## Sequences {#sec-sequence}` in `sequence.md` and `## Functions` in `function.md`. In `basic/continuity.md` use `# Continuity {#ch-continuity}` followed by prose or inline sections. Unnamed chapters and sections receive `ch-<part-id>-<index>` and `sec-<chapter-id>-<index>`, starting at 1. Give cited objects explicit IDs so reordering keeps links stable. With `[[chapters.sections]]` the manifest supplies the chapter title and each file supplies one H2. Notebook section titles come from the manifest. Repeated titles and IDs must agree.

## Blog manifest fields

Use `schema_version = 2` in `blog.toml`. Articles sort by descending date, keeping registration order on ties and placing undated items last.

| Field | Type | Default | Meaning |
|---|---|---|---|
| `blog.title` | string | required | Heading for the articles |
| `blog.collection` | boolean | `false` | Always show a list when true |
| `articles` | table[] | `[]` | One table per article with fields below |
| `id` | string | required | Unique work ID |
| `title` | string | required | Nonempty headline |
| `source` | path | required | Markdown or notebook |
| `date` | string | — | Quoted YYYY-MM-DD |
| `updated` | string | — | Last update, same format, no earlier than `date` |
| `authors` | string[] | `[]` | Author list |
| `author` | string | — | Appended after authors |
| `summary` | string | — | Excerpt |
| `tags` | string[] | `[]` | Topic labels |
| `cover` | path | — | Cover image |

## Selective publishing and migration

```sh
texel build --project examples/site
texel build --project examples/site --book algebra
texel build --project examples/site --blog svd
texel build --project examples/site --blog svd --blog geometry
texel build --project examples/site --all-blogs
```

The outputs are `dist/html`, `dist/books/algebra`, `dist/articles/svd` and `dist/blog` for either collection. Change the destination with `--output dist/selected`. Keep work IDs unique across books and articles. Link locally with `@thm-spectral` or across works with `@ref(algebra::thm-spectral)`. Checking covers all registered works. Excluded targets lose their pages and search entries, but **their previews can still disclose text, images and equations**. Review the whole output before sharing it.

To migrate a v1 book, back it up and set both versions to 2. Add `kind = "book"` under `[project]` and add `[book]` with ID and title to the book manifest. Keep the parts. Change each section H1 to H2 and shift its subheadings down one level without going past H6. Remove duplicated notebook headings. Update manual links from `pages/SECTION.html` to `chapters/CHAPTER.html#SECTION`. No redirects are generated. Run `check` before `build`.
