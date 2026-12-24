# 07 Output, Themes & Offline Rendering

GitHub is the default layout for all sites. Use `defineThemeSet({ initial: github, alternatives: [...] })` from `texel/theme` to enable the layout picker; otherwise Texel ships only the selected layout. See the [complete example](../../../examples/custom-theme/README.md), [theme reference](../10-theme-reference.md) and [Theme API v2](../../spec/THEME_API_V2.md) in Chinese.

[简体中文](../07-output-themes.md) · **English** · [日本語](../ja/07-output-themes.md)

## Output Structure

```text
dist/
  index.html                         # plus graph.html when graph.enabled is true
  books/index.html  books/<slug>/index.html  books/<slug>/chapters/<ch>.html  books/<slug>/references.html
  blog/index.html  blog/archives/index.html  blog/<slug>/index.html
  tags/index.html  about/index.html
  search-data.js                     # plus graph.json / graph-data.js when graph.enabled is true
  assets/   # bundled theme CSS, React islands, local math assets, content-hashed media
```

## Themes & Visual Styling

Choose a built-in layout with `theme: 'github'` in `texel.config.ts`. For custom settings, import a [local theme module](../../../examples/playground/themes/github.config.ts) (`github.configure(...)` or a custom Theme API v2 `defineTheme` module) and pass it as `theme`.
- Color scheme, code line numbers, code highlight themes, and table styling are owned by each theme (e.g. `github.configure({ colorScheme: 'system', lineNumbers: false })` uses Primer bordered tables and `github-light` / `github-dark`, while academic presets render three-line booktabs tables).
- Knowledge Graph output is opt-in via `graph: { enabled: true }` (default `false`).
- In the default GitHub layout, **Books**, **Posts**, **Archives**, **Categories**, **Series**, **Tags**, and **About** share the desktop profile sidebar and offline search/filter toolbars using Repositories lists, a Commits-style year timeline, a directory browser with subcategory links, ordered series previews, synced tag cards, and an `about.md` Primer document box, while the **Graph** view (when enabled) uses Primer toolbars, preview cards, and high-contrast controls. Post pages render a deduplicated README-style document frame with a right-hand **About** panel and sticky scrollspy **On this page** outline on desktop (restoring inline metadata and TOC on narrow screens), while book pages use a GitHub file-tree sidebar, breadcrumb bar, and Primer-aligned Markdown and academic blocks.
- Run `pnpm playground` from the repository root to compare [18 layouts](../../../examples/playground/README.md). Use the palette button or press Esc to dismiss the picker. Use `defineThemeSet({ initial: github, alternatives: [...] })` to offer readers the same choice. The browser remembers layout, light or dark mode and typeface independently.

## 100% Offline Math & Shiki Highlighting

Choose KaTeX or MathJax with math.renderer. Both run in the browser using local assets without a CDN. Right-click a MathJax formula and choose Copy to Clipboard → TeX Commands. For KaTeX, select the formula and press Ctrl+C or ⌘C. With JavaScript disabled, readers see the TeX source.
- `shiki`: emits build-time dual-theme `--shiki-light` / `--shiki-dark` code blocks with automatic copy buttons and zero client syntax highlighter JS.

## Security & Strict CSP

Over HTTP(S), the GitHub layout keeps the header in place and shows a blue loading bar when switching between site tabs. Back and Forward work as usual. Pages supporting this feature use `connect-src 'self'` to read same-origin HTML. Other production pages use `connect-src 'none'`. Static links still work offline and without JavaScript.

Texel escapes HTML outside the supported formatting subset, sanitizes SVGs and Notebook HTML outputs, rejects symlinks/path escapes, and never executes untrusted notebooks without explicit `texel trust` + `--execute`.
