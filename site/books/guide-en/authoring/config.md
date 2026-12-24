---
id: ch-config
---

# Configuration and publishing

@ref(guide::ch-config, text="简体中文") · English · @ref(guide-ja::ch-config, text="日本語")

Texel v2 replaces all legacy TOML manifests and `\include` directives with a single TypeScript configuration file (`texel.config.ts`) and standard Markdown YAML frontmatter. Paths must stay inside the project root without `..` segments or symlinks (only `notebook.python` may be an absolute path).

## A minimal book

Create three UTF-8 files in a project directory, then run `pnpm exec texel check` followed by `pnpm exec texel build`. Open `dist/books/analysis/chapters/ch-limits.html` and look for equation (1.1). See `examples/minimal-book` for a complete working project.

```ts
// texel.config.ts
import { defineConfig } from 'texel';

export default defineConfig({
  site: {
    title: 'Math notes',
    output: 'dist',
  },
  math: {
    renderer: 'katex',
  },
});
```

```markdown
<!-- books/analysis/index.md -->
---
id: analysis
title: Math notes
chapters:
  - limits.md
---
```

```markdown
<!-- books/analysis/limits.md -->
---
id: ch-limits
---

# Limits

## Sequences {#sec-sequence}

$$
\lim_{n\to\infty}\frac{1}{n}=0
$$ {#eq-limit}
```

## Root configuration (`texel.config.ts`)

Books are discovered automatically from `books/<slug>/index.md`, and blog posts from `blogs/<slug>/index.md`. All visual, styling, math renderer, code highlighting, and i18n options live in `texel.config.ts`.

| Option | Type | Default | Meaning |
|---|---|---|---|
| `site.title` | string | required | Site title |
| `site.description` | string | — | Site description |
| `site.output` | path | `dist` | Static site output directory |
| `site.logo` / `site.banner` | path | — | Site logo and banner |
| `site.footer` | string | — | Plain text footer shown on every page |
| `site.about` | `{ path, title? }` | — | Project-relative `.md` rendered at `about/index.html` |
| `site.profile` | object | — | Owner `name`, `bio`, `avatar`, and external `links` |
| `site.nav` | array | `[]` | Optional custom top-bar links (`label`, `href`) |
| `i18n.defaultLocale` | string | `'zh-CN'` | Global UI locale |
| `theme` | string or v2 selection | `'github'` | Choose a built-in ID, a configured theme (e.g. `github.configure({ colorScheme, lineNumbers, ... })`), or `defineThemeSet(...)`; table & code styles are theme-owned |
| `previewSource` / `previewIds` / `showRelations` | top-level options | `'auto'` / `false` / `false` | Cross-reference preview source display, ID badge, and relation links |
| `math.renderer` | string | `'mathjax'` | `'katex'` or `'mathjax'` with local assets |
| `math.strict` | boolean | `true` | Strict KaTeX checks |
| `math.macros` | Record | `{}` | Macro keys (ASCII letters) to TeX definitions |
| `bibliography.sources` | string[] | `[]` | Paths to `.bib` files |
| `bibliography.style` | string | `'gb-t-7714-2015-numeric'` | Also `'apa'`, `'ieee'`, or a local `.csl` path |
| `bibliography.scope` | string | `'book'` | `'book'` or `'chapter'` |
| `graph.enabled` | boolean | `false` | Opt in to generating `graph.html`, graph data, and navigation links |
| `graph.maxLocalNodes` | integer | `300` | Positive local graph node limit |

CLI flags (`--renderer`, `--output`) override `texel.config.ts` for a single run.

## Numbering

`numbering.part` defaults to `'roman'` (or `'arabic'`), and `numbering.chapter` is `'global'`. Override any counter under `numbering.counters` with `scope` (`'book' | 'part' | 'chapter' | 'section'`), `format` (must include `{n}` plus scope placeholders), and `members`:

```ts
numbering: {
  counters: {
    equation: {
      scope: 'section',
      format: '{chapter}.{section}.{n}',
      members: ['equation'],
    },
  },
},
```

| Counter | Default Scope | Members |
|---|---|---|
| `theorem` | `section` | `definition`, `theorem`, `lemma`, `corollary`, `proposition`, `axiom`, `conjecture`, `property`, `identity` |
| `example` | `section` | `example`, `counterexample` |
| `exercise` | `section` | `exercise` |
| `equation` | `chapter` | `equation` |
| `figure` | `chapter` | `figure`, `figure-group` |
| `table` | `chapter` | `table` |
| `algorithm` | `chapter` | `algorithm` |

Close a display equation with `$$ {#eq-skip numbered=false}` to skip numbering without advancing the counter.

## Books: with or without Parts

A book lives at `books/<slug>/index.md` and compiles one HTML page per chapter. Declare **either** `parts` **or** `chapters` (they are mutually exclusive):

- **With Parts**: `books/<slug>/index.md` lists `parts: [part-a/index.md, part-b/index.md]`, and each part `index.md` declares its `id`, `title`, and `chapters: [...]`.
- **Without Parts**: `books/<slug>/index.md` declares `chapters: [...]` directly.
- **Appendices**: optional `appendices: [...]` at the book root (numbered `A`, `B`, ...).

Each chapter is a single `.md` or `.ipynb` file (place chapter images in an adjacent `assets/` directory). Inside every chapter, `#` (H1) is always the chapter title and `##` (H2) starts a section. Frontmatter `title` on a chapter is optional; when provided it must match `#` exactly (`E0105`).

## Blog posts

Each blog post lives at `blogs/<slug>/index.md` with Hexo-style YAML frontmatter (`id`, `title`, `date`, `updated`, `authors`, `tags`, `summary`, `cover`). Frontmatter `title` is required and must match the first `#` heading (`E0105`). Posts are sorted by descending `date`.

## Notebook defaults & custom environments

Configure `notebook` (`python`, `kernelName`, `timeoutSec`, `totalTimeoutSec`, `echo`, `output`, `eval`, `warning`, `cache`, `inputs`) and declarative `environments` directly in `texel.config.ts`:

```ts
environments: {
  technique: {
    title: 'Method',
    counter: 'theorem',
    numbered: true,
    attributes: {
      difficulty: { type: 'string', required: false },
    },
  },
},
```

## Selective publishing

```sh
pnpm exec texel build --project examples/site
pnpm exec texel build --project examples/site --book algebra
pnpm exec texel build --project examples/site --blog svd
pnpm exec texel build --project examples/site --all-blogs --output dist/selected
```

Keep work IDs unique across books and blogs. Reference objects locally with `@thm-spectral` or across works with `@ref(algebra::thm-spectral)`.
