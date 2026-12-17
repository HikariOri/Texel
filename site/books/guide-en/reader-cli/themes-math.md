---
id: ch-themes-math
---

# Themes, output and offline math

@ref(guide::ch-themes-math, text="简体中文") · English · @ref(guide-ja::ch-themes-math, text="日本語")

## What to publish

Copy the entire output directory. `index.html` is the entry point. The reader uses `graph.html`, `references.html` when present, `assets/` and the JSON files `graph.json`, `search.json`, `symbols.json`, `resolved.json`, `ir.json` and `manifest.json`. A v1 book has part and chapter directories and one page per section in `pages/`. V2 books use `chapters/ID.html#SECTION`. A multi-work site groups content in `books/` and `articles/`. Use relative links when hosting under a subdirectory.

## Default theme, dark mode and font toggle

Texel ships a single built-in theme named `default` (set via `theme.name` or `--theme`), authored in the `web/` Vite + React + Tailwind project and statically embedded into the Rust CLI binary. Light mode pairs a crisp pure-white canvas (`#ffffff`) with zinc neutrals and a refined blue accent (`#2563eb`); dark mode uses a deep zinc canvas (`#0c0c0e`) with soft blue accents (`#60a5fa`). Every page in a site shares one minimalist sticky topbar (`76rem`) with persistent navigation, a top reading-progress bar, and a single-row mobile drawer. Home, bookshelf, blog feed, blog posts, archives, tags, and about pages all share a unified single-column (`45rem`) minimalist reading layout (with a collapsible inline outline on blog posts), while only book pages add a collapsible, resizable chapter tree sidebar and a wide-screen "On this page" outline. Light/dark mode follows the system until changed (`texel-theme`), and readers can switch between sans-serif and serif body fonts (`texel-font`). Code highlighting runs at build time, and tables, callouts, diagrams and math follow the palette.

## Copy code

Click **Copy** at the top right of a code block or focus it and press Enter. Indentation and line breaks are preserved. The button briefly shows **Copied** or **Copy failed**. If the browser blocks clipboard access, select and copy the code manually. Inline code and notebook outputs have no copy button.

## Math rendering and network access

| Renderer | Mode | Build | Reader |
|---|---|---|---|
| mathjax | dynamic | No Node.js | CDN engine, fonts and context menu |
| katex | dynamic | No Node.js | CDN engine, CSS, fonts and copy-tex |
| mathjax | static | Node.js and packages | Inline SVG, no math CDN or math script |
| katex | static | Node.js and packages | HTML and MathML still need CDN CSS, fonts and copy-tex |

For offline equations, use static MathJax. The release includes `workers/math/render_math.mjs`. Supply Node.js and the locked packages separately. Run `pnpm install --frozen-lockfile --ignore-scripts` at the root of the extracted archive or source checkout. Set `TEXEL_MATH_WORKER` to that script if using a separate binary. A missing dependency causes a build error when precompilation is needed. Cached formulas live in `.texel/cache/math/`.

```sh
texel build --project examples/textbook --renderer mathjax --math-mode static
```

Open `examples/textbook/dist/html/index.html`. Dynamic math is the default. Online math assets use pinned jsDelivr URLs. Graph assets and search data remain local. The content security policy limits scripts and resource origins. Raw HTML in prose is escaped. SVG and notebook HTML are sanitized. Review code before executing notebooks, which can access the network and files as your user.
