# 02 Project Layout & `texel.config.ts`

[简体中文](../02-project.md) · **English** · [日本語](../ja/02-project.md)

Texel v2 uses a single strongly-typed `texel.config.ts` at the project root together with Markdown + YAML Frontmatter conventions (no TOML manifests and no `\include`). See [CONFIG_SPEC](../../spec/CONFIG_SPEC.md) for the complete specification.

## Directory Conventions

- **Blogs**: `blogs/<slug>/index.md` — YAML frontmatter must declare `title`, matching the single `#` H1 heading verbatim (otherwise `E0105`).
- **Flat books (no parts)**: `books/<slug>/index.md` declares `chapters: [ch01.md, ...]`.
- **Books with parts**: `books/<slug>/index.md` declares `parts: [part1, ...]` (mutually exclusive with `chapters`); each `books/<slug>/<part>/index.md` declares `chapters: [...]`.
- **Atomic single-file chapters**: Each chapter is a single `*.md` or `*.ipynb` file (figures in sibling `assets/`). `#` is always the chapter title and `##` is always the section title; optional chapter frontmatter `title` must match `#` if provided.
- **About page**: `about/index.md` or `about.md` at the project root.

## Example `texel.config.ts`

```ts
import { defineConfig } from 'texel';

export default defineConfig({
  site: {
    title: 'Math Notes',
    subtitle: 'Structured books and blog',
    output: 'dist',
    footer: '© 2026',
  },
  i18n: {
    defaultLocale: 'en', // built-in zh-CN | en | ja + custom locales
  },
  theme: {
    colorScheme: 'system',
    fontFamily: 'sans',
    table: { style: 'three-line' }, // 'three-line' | 'normal' (overridable per table)
    code: { theme: { light: 'github-light', dark: 'github-dark' } },
    tokens: { accent: '#2563eb' },
  },
  math: {
    renderer: 'mathjax', // 'mathjax' | 'katex'
    mode: 'static',      // 'static' | 'dynamic' (100% offline, zero CDN)
    macros: { RR: '\\mathbb{R}' },
  },
  bibliography: {
    sources: ['references.bib'],
  },
});
```

During `texel dev`, editing frontend-only fields (`theme.*`, `site.*`, `i18n.*`, `math.renderer/mode/font`) bypasses `texel-engine` for instant re-rendering.
