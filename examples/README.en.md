# Examples

[简体中文](README.md) · **English** · [日本語](README.ja.md)

Run commands from the repository or release root with `texel` on PATH. After `cargo build --bin texel` you can also use `target/debug/texel`. All four examples use v2 manifests and Chinese source text. Open `dist/html/index.html` inside each project. Dynamic math and static KaTeX use a CDN. Offline equations require static MathJax with Node.js and the locked dependencies. See the [manual](../docs/manual/en/README.md).

## `minimal-book`

Start with [these three files](minimal-book). Only the CLI is needed. Check equation (1.1) in `dist/html/chapters/ch-limits.html`.

```sh
texel check --project examples/minimal-book
texel build --project examples/minimal-book
```

## `minimal-blog`

Build [one standalone article](minimal-blog) with the CLI alone. Its home page displays the article directly.

```sh
texel check --project examples/minimal-blog
texel build --project examples/minimal-blog
```

## `textbook`

Build the [three-part book](textbook/book.toml) using saved output. The static build needs Node.js and math packages. **Review the notebook before the trust and execute commands.** Those two commands are optional. Execution needs Python, the worker dependencies and a Jupyter kernel. Stop the preview with Ctrl+C.

```sh
texel check --project examples/textbook
texel build --project examples/textbook
texel build --project examples/textbook --renderer mathjax --output dist/mathjax
texel build --project examples/textbook --theme newsprint --output dist/newsprint
texel build --project examples/textbook --renderer mathjax --math-mode static --output dist/static
texel watch --project examples/textbook --once
texel graph --project examples/textbook --focus thm-ftc --depth 2
texel graph --project examples/textbook --backlinks def-limit --json
texel trust analysis/ftc.ipynb --project examples/textbook  # Review the code before trusting it
texel build --project examples/textbook --execute
```

```sh
texel serve --project examples/textbook --watch
```

| Feature | Source |
|---|---|
| Whole chapter, inline H2 sections | [Limits](textbook/analysis/limits.md) |
| Separate sections, equations and tables | [Derivative](textbook/analysis/derivative.md), [product rule](textbook/analysis/product-rule.md) |
| Stored outputs and hidden code | [Notebook](textbook/analysis/ftc.ipynb) |
| Nested includes | [Part](textbook/algebra/index.md), [chapter](textbook/algebra/linear/index.md) |
| 18 environments, relations, macros and custom attributes | [Settings](textbook/texel.toml), [groups](textbook/algebra/groups.md) |
| SVG and figure groups | [Matrices](textbook/algebra/linear/matrices.md) |
| Citations, syntax, appendices | [BibTeX](textbook/references.bib), [Markdown](textbook/showcase/markdown.md), [notation](textbook/appendices/notation.md) |

After editing the textbook in a checkout, run `python scripts/sync_site_demo.py` to refresh the copy on the official site. The example tests run the finite CLI commands with temporary copies and compare the site sources separately.

## `site`

Build a [personal site](site/texel.toml) with the CLI alone. Inspect the profile, external links, footer and [assets](site/assets). Compare [book dates and authors](site/books/algebra/book.toml) with [article tags and summaries](site/blog/blog.toml). The [spectral theorem](site/books/algebra/chapters/spectral.md) and [SVD article](site/blog/svd/index.md) link across works. When exporting only `svd`, excluded targets retain previews. Check `dist/books/algebra`, `dist/articles/svd` and `dist/blog`.

```sh
texel check --project examples/site
texel build --project examples/site
texel build --project examples/site --book algebra
texel build --project examples/site --blog svd
texel build --project examples/site --all-blogs
texel watch --project examples/site --blog svd --once
```
