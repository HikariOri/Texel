# 09 Books, Blogs & Multi-Work Publishing

[简体中文](../09-publication.md) · **English** · [日本語](../ja/09-publication.md)

A single Texel v2 project can combine any number of books, blog posts, and an about page with zero TOML manifests.

## Layout & Authoring Commands

```bash
pnpm create texel my-site
pnpm texel new book analysis --parts
pnpm texel new part analysis/calculus
pnpm texel new chapter analysis/calculus/ch01
pnpm texel new chapter analysis/calculus/lab --notebook
pnpm texel new blog hello-texel
```

- Books live under `books/<slug>/index.md` (`parts: [...]` or `chapters: [...]`, mutually exclusive; optional `appendices: [...]`).
- Blogs live under `blogs/<slug>/index.md` (frontmatter `title` must match `#` H1).
- Cross-work references work via `@{book:<slug>:<id>}`, `@{blog:<slug>:<id>}`, or `@ref(<work-id>::<id>)` and automatically populate backlinks, hover previews, and the site-wide Knowledge Graph.

See [examples/README.en.md](../../examples/README.en.md) for all four migrated v2 examples (`minimal-book`, `minimal-blog`, `textbook`, `site`).
