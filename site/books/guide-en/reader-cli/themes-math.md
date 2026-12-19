---
id: ch-themes-math
---

# Themes, output and offline math

@ref(guide::ch-themes-math, text="简体中文") · English · @ref(guide-ja::ch-themes-math, text="日本語")

## What to publish

Copy the entire output directory (`dist/` by default). `index.html` is the entry point, alongside `books/`, `articles/`, `tags/`, `graph.html`, `references.html` (when citations exist), Vite-bundled `assets/` (CSS, interactive islands, local KaTeX fonts, sanitized media), and deterministic JSON under `data/` (`graph.json`, `search.json`, `ir.json`, `manifest.json`). Books render one page per chapter at `books/<id>/chapters/<chapter>.html#section`. All internal links are relative and work under any subdirectory.

## Default theme, dark mode and font toggle

Use `theme: { preset: 'github', switcher: true }` to compare 17 layouts. Omit `switcher` to ship a single layout. The `examples/custom-theme` project demonstrates `defineTheme`, light and dark tokens, page slots and React block components. Theme API v1 is documented in `docs/spec/THEME_SPEC.md`.

Texel v2 renders pages via React 19 SSG and Tailwind CSS 4 with a unified `default` theme. Light mode pairs a crisp pure-white canvas (`#ffffff`) with zinc neutrals and a refined blue accent (`#2563eb`); dark mode uses a deep zinc canvas (`#0c0c0e`) with soft blue accents (`#60a5fa`). Every page shares one minimalist sticky topbar (`76rem`) with persistent navigation, a top reading-progress bar, and a single-row mobile drawer. Home, bookshelf, blog feed, blog posts, archives, tags, and about pages share a unified single-column (`45rem`) minimalist reading layout (with a collapsible inline outline on blog posts), while book chapters add a collapsible, resizable chapter tree sidebar and a wide-screen "On this page" outline. Light/dark mode follows the system until toggled (`texel-theme`), and readers can switch between sans-serif and serif body fonts (`texel-font`).

## Copy code & Shiki highlighting

Syntax highlighting runs at build time with **Shiki** (zero client-side highlighter JS), supporting dual light/dark themes configured via `theme.code` in `texel.config.ts`. Click **Copy** at the top right of a code block or focus it and press Enter to copy with preserved indentation and line breaks. Inline code and raw notebook outputs have no copy button.

## Build-time math rendering (offline by default)

Both `katex` and `mathjax` (MathJax 4) are installed via pnpm and executed directly by the Node.js SSG pipeline at build time—**zero runtime CDN requests are required**:

| Renderer | Output | Network required at reading time |
|---|---|---|
| `katex` (default) | Static HTML + MathML with locally bundled CSS, fonts, and `copy-tex` | None (100% offline) |
| `mathjax` | Static inline `<svg>` via MathJax 4 | None (100% offline) |

```sh
# Build with default static KaTeX
pnpm exec texel build --project examples/textbook

# Switch to static MathJax 4 inline SVG
pnpm exec texel build --project examples/textbook --renderer mathjax
```

Open `examples/textbook/dist/index.html`. All math, graph, and search assets stay local. Pages emit a strict Content Security Policy; only a small set of formatting tags is supported and other HTML is escaped; SVG and notebook HTML are sanitized by the Rust engine. Review code before executing notebooks with `--execute`, which runs with your user permissions.
