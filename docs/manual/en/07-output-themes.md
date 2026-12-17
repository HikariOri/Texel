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

Choose KaTeX or MathJax with math.renderer. Both run in the browser using local assets without a CDN. Right-click a MathJax formula and choose Copy to Clipboard → TeX Commands. For KaTeX, select the formula and press Ctrl+C or ⌘C. With JavaScript disabled, readers see the TeX source.
- `shiki`: emits build-time dual-theme `--shiki-light` / `--shiki-dark` code blocks with automatic copy buttons and zero client syntax highlighter JS.

## Security & Strict CSP

Every emitted HTML page carries a strict `'self'` CSP (`default-src 'self'; script-src 'self'; connect-src 'none'; object-src 'none'`), escapes raw HTML, sanitizes SVGs and Notebook HTML outputs, rejects symlinks/path escapes, and never executes untrusted notebooks without explicit `texel trust` + `--execute`.
