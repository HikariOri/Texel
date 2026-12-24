# 07 Output, Themes & Offline Rendering

GitHub is the default layout for all sites. Set `theme: { preset: 'github', switcher: true }` for the 18-layout picker. Omit `switcher` to ship only the selected layout. See the [complete example](../../../examples/custom-theme/README.md), [theme reference](../10-theme-reference.md) and [API v1](../../spec/THEME_SPEC.md) in Chinese.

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

Choose a built-in layout with `theme: 'github'` in `texel.config.ts`. For custom settings, import a [local theme module](../../../examples/playground/themes/github.config.ts) and pass it as the value of `theme`. Inline objects remain supported.
- `reader.colorScheme`: `'system'` | `'light'` | `'dark'` with topbar toggle persisted in `localStorage`.
- Legacy v1 `theme.fontFamily`: `'sans'` | `'serif'` toggleable from the topbar.
- `reader.table.style`: `'three-line'` (academic booktabs, default) or `'normal'` (full grid borders), overridable per table via `::: table {style="normal"}`.
- Legacy v1 `theme.tokens`: customize CSS variables (e.g. `{ accent: '#0f766e' }`).
- In the default GitHub layout, **Books**, **Posts**, **Archives**, **Categories**, **Series**, **Tags**, and **About** share the desktop profile sidebar and offline search/filter toolbars using Repositories lists, a Commits-style year timeline, a directory browser with subcategory links, ordered series previews, synced tag cards, and an `about.md` Primer document box, while the **Graph** view uses Primer toolbars, preview cards, and high-contrast controls. Post pages render a deduplicated README-style document frame with a right-hand **About** panel and sticky scrollspy **On this page** outline on desktop (restoring inline metadata and TOC on narrow screens), while book pages use a GitHub file-tree sidebar, breadcrumb bar, and Primer-aligned Markdown and academic blocks.
- Run `pnpm playground` from the repository root to compare [18 layouts](../../../examples/playground/README.md). Use the palette button or press Esc to dismiss the picker. Set `theme: { preset: 'github', switcher: true }` to offer readers the same choice. Omit `switcher` for a fixed preset. The browser remembers layout, light or dark mode and typeface independently.

## 100% Offline Math & Shiki Highlighting

Choose KaTeX or MathJax with math.renderer. Both run in the browser using local assets without a CDN. Right-click a MathJax formula and choose Copy to Clipboard → TeX Commands. For KaTeX, select the formula and press Ctrl+C or ⌘C. With JavaScript disabled, readers see the TeX source.
- `shiki`: emits build-time dual-theme `--shiki-light` / `--shiki-dark` code blocks with automatic copy buttons and zero client syntax highlighter JS.

## Security & Strict CSP

Over HTTP(S), the GitHub layout keeps the header in place and shows a blue loading bar when switching between site tabs. Back and Forward work as usual. Pages supporting this feature use `connect-src 'self'` to read same-origin HTML. Other production pages use `connect-src 'none'`. Static links still work offline and without JavaScript.

Texel escapes HTML outside the supported formatting subset, sanitizes SVGs and Notebook HTML outputs, rejects symlinks/path escapes, and never executes untrusted notebooks without explicit `texel trust` + `--execute`.
