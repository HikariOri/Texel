# 09 Publishing books and articles

[简体中文](../09-publication.md) · **English** · [日本語](../ja/09-publication.md) · [Contents](README.md)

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
