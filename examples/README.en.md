# Examples (Texel v2)

[简体中文](README.md) · **English** · [日本語](README.ja.md)

All six examples use Texel v2 layout (`texel.config.ts` + Markdown/YAML Frontmatter, no `texel.toml` or `\include`) with local offline KaTeX browser rendering.

| Example | Description | Start here when |
|---|---|---|
| [playground](playground/README.md) | Compare 17 themes | Inspect syntax and motion |
| [custom-theme](custom-theme/README.md) | Theme API v1 | Build custom slots and block renderers |
| [`minimal-book`](minimal-book) | Minimal flat book (single-file atomic chapter) | First try |
| [`minimal-blog`](minimal-blog) | Minimal single blog post (`blogs/<slug>/index.md`) | Writing a standalone post |
| [`textbook`](textbook) | Full multi-part textbook with `.ipynb`, appendix, BibTeX CSL, figure groups, and syntax showcase | Writing a book |
| [`site`](site) | Multi-work personal site with book, blog posts, about page, branding, and cross-work references | Building a personal site |

```bash
node packages/texel/dist/cli.js build --project examples/minimal-book
node packages/texel/dist/cli.js build --project examples/minimal-blog
node packages/texel/dist/cli.js build --project examples/site
node packages/texel/dist/cli.js build --project examples/textbook
node packages/texel/dist/cli.js dev --project examples/site
```
