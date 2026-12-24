---
id: ch-themes-math
---

# Themes, output and offline math

@ref(guide::ch-themes-math, text="简体中文") · English · @ref(guide-ja::ch-themes-math, text="日本語")

## What to publish

Copy the entire output directory (`dist/` by default). `index.html` is the entry point, alongside `books/`, `articles/`, `tags/`, `graph.html`, `references.html` (when citations exist), Vite-bundled `assets/` (CSS, interactive islands, local KaTeX fonts, sanitized media), and deterministic JSON under `data/` (`graph.json`, `search.json`, `ir.json`, `manifest.json`). Books render one page per chapter at `books/<id>/chapters/<chapter>.html#section`. All internal links are relative and work under any subdirectory.

## Default theme, dark mode and font toggle

Use `theme: 'github'` for the default layout. For custom settings import `github` from `texel/themes/github` and export `github.configure({ cards: { count: 4 } })` from a local module. Select its export in `texel.config.ts`. Shared preferences belong in `reader`. Use `defineThemeSet` from `texel/theme` for a picker. See `examples/theme-paper` for a standalone v2 theme.

GitHub is the default layout for the documentation site, new projects and the playground. The home page lists books and chapters like files in a repository. Chapters retain the resizable sidebar and section outline. The theme picker remembers valid selections separately from color and font preferences.

## Copy code & Shiki highlighting

Syntax highlighting runs at build time with **Shiki** (zero client-side highlighter JS), emitting dual light/dark tokens controlled by the active theme (GitHub uses `github-light` / `github-dark` and exposes `lineNumbers`). Click **Copy** at the top right of a code block or focus it and press Enter to copy with preserved indentation and line breaks. Inline code and raw notebook outputs have no copy button.

## Build-time math rendering (offline by default)

Both `katex` and `mathjax` (MathJax 4) are installed via pnpm and executed directly by the Node.js SSG pipeline at build time—**zero runtime CDN requests are required**:

| Renderer | Output | Network required at reading time |
|---|---|---|
| `katex` | Static HTML + MathML with locally bundled CSS, fonts, and `copy-tex` | None (100% offline) |
| `mathjax` (default) | Static inline `<svg>` via MathJax 4 | None (100% offline) |

```sh
# Build with default static KaTeX
pnpm exec texel build --project examples/textbook

# Switch to static MathJax 4 inline SVG
pnpm exec texel build --project examples/textbook --renderer mathjax
```

Open `examples/textbook/dist/index.html`. All math, graph, and search assets stay local. Pages emit a strict Content Security Policy; only a small set of formatting tags is supported and other HTML is escaped; SVG and notebook HTML are sanitized by the Rust engine. Review code before executing notebooks with `--execute`, which runs with your user permissions.
