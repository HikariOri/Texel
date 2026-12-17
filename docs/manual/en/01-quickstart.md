# 01 Quick Start

[简体中文](../01-quickstart.md) · **English** · [日本語](../ja/01-quickstart.md)

## Create a Project

Scaffold a new Texel v2 project with `pnpm` or `npm`:

```bash
pnpm create texel my-notes
cd my-notes
pnpm install
pnpm dev
```

Generated layout (zero `texel.toml`):

```text
my-notes/
  package.json
  texel.config.ts
  books/notes/
    index.md
    ch01-intro.md
  blogs/hello-texel/
    index.md
  about/index.md
```

## Author, Build, and Preview

```bash
pnpm texel new book analysis --parts
pnpm texel new chapter analysis/part-1/ch01-limits
pnpm texel new blog hello-math

pnpm check
pnpm build
pnpm preview
```

All math (`katex` / `mathjax` in static or dynamic mode) and Shiki dual-theme highlighting run completely offline from local `pnpm` dependencies with zero external CDN requests.
