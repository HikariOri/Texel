# 07 Output, Themes & Offline Rendering

[简体中文](../07-output-themes.md) · **English** · [日本語](../ja/07-output-themes.md)

## Output Structure

```text
dist/
  index.html  graph.html
  books/index.html  books/<slug>/index.html  books/<slug>/chapters/<ch>.html  books/<slug>/references.html
  blog/index.html  blog/archives/index.html  blog/<slug>/index.html
  tags/index.html  about/index.html
  graph.json  graph-data.js  search-data.js
  assets/   # bundled theme CSS, React islands, local math assets, content-hashed media
```

## Themes, Table Styles & Tokens

All visual styling lives in `texel.config.ts` (`theme.*`):
- `theme.colorScheme`: `'system'` | `'light'` | `'dark'` with topbar toggle persisted in `localStorage`.
- `theme.fontFamily`: `'sans'` | `'serif'` toggleable from the topbar.
- `theme.table.style`: `'three-line'` (academic booktabs, default) or `'normal'` (full grid borders), overridable per table via `::: table {style="normal"}`.
- `theme.tokens`: customize CSS variables (e.g. `{ accent: '#0f766e' }`).
- Unified `45rem` minimalist single-column layout across home, bookshelf, blog feed, blog articles (inline collapsible TOC), archives, tags, and about; collapsible/resizable left sidebar + right outline on book chapters only.

## 100% Offline Math & Shiki Highlighting

Texel v2 bundles `mathjax`, `@mathjax/mathjax-tex-font`, `katex`, and `shiki` locally via `pnpm` — **zero external CDN requests in all modes**:
- `math.mode = 'static'`: precompiles unique TeX expressions in-process with content-hashed caching in `.texel/cache/math-v2/` (inline SVG for MathJax; static HTML + local CSS/woff2 fonts for KaTeX).
- `math.mode = 'dynamic'`: emits self-contained local `assets/mathjax/tex-svg.js` or local `assets/katex/*` assets.
- `shiki`: emits build-time dual-theme `--shiki-light` / `--shiki-dark` code blocks with automatic copy buttons and zero client syntax highlighter JS.

## Security & Strict CSP

Every emitted HTML page carries a strict `'self'` CSP (`default-src 'self'; script-src 'self'; connect-src 'none'; object-src 'none'`), escapes raw HTML, sanitizes SVGs and Notebook HTML outputs, rejects symlinks/path escapes, and never executes untrusted notebooks without explicit `texel trust` + `--execute`.
