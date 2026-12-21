<p align="center">
  <img src="docs/assets/texel-logo.svg" alt="Texel" height="72">
</p>

<p align="center">
  <b>Compile structured math notes, books, and blogs (Markdown + YAML Frontmatter + Jupyter) into an offline static HTML site — pure-data Rust engine + React 19 SSG.</b>
</p>

<p align="center">
  <b>English</b> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a>
</p>

---

## Architecture (Texel v2)

Texel v2 separates compilation from rendering cleanly ([ADR 0050](docs/adr/0050-v2-rust-engine-and-node-ssg.md)):

- **Rust pure-data engine (`crates/engine` → `texel-engine`)**: Discovers `blogs/<slug>/index.md`, `books/<slug>/index.md` (with `parts` or flat `chapters`), atomic single-file chapters (`*.md`/`*.ipynb`), and `about/index.md`, validates structure and heading consistency (`E0105`), assigns deterministic numbering, resolves cross-work references/backlinks, formats Hayagriva CSL bibliographies into structured spans, sanitizes Notebook HTML/SVG outputs, and emits pure deterministic JSON IR v3 (`site-ir.json`, `graph.json`, `search.json`, `diagnostics.json`). **Zero HTML, CSS, frontend JS, or UI i18n lives in Rust.**
- **Node.js + React 19 SSG (`packages/texel` & `packages/create-texel`)**: Loads `texel.config.ts`, renders all pages with React 19 SSG + Tailwind CSS v4 + Shiki dual-theme code highlighting + `pnpm`-bundled local `katex` & `mathjax` (browser rendering with native MathJax and KaTeX copying, **100% offline with zero mandatory CDN**), owns all visual styling (`reader.table.style` global + per-table overrides, theme-specific configuration) and all trilingual/custom i18n, and serves `texel dev` (fast style-only hot reload skipping Rust) and `texel preview` (HTTP Byte Range video support).

## Quick Start

Run `pnpm texel tui --locale en` to [open the terminal menu](docs/manual/en/06-cli.md) and create, build and preview a project in one session.

```bash
# Scaffold a new Texel v2 project
pnpm create texel my-notes
cd my-notes
pnpm install
pnpm dev

# Author new books, parts, chapters, or blog posts
pnpm texel new book analysis --parts
pnpm texel new chapter analysis/part-1/ch01-limits
pnpm texel new blog hello-math

# Validate, build, and preview locally
pnpm check
pnpm build
pnpm preview
```

## Examples & Official Site

[Open the online Playground](https://hikariori.github.io/Texel/playground/) to compare themes and browse [syntax examples](https://hikariori.github.io/Texel/playground/books/syntax/).

Run `pnpm playground` in a built workspace to open the [theme playground](examples/playground/README.md). The palette button switches between 18 layouts on the same page. Use `pnpm playground:build` to generate the static site only.

GitHub is the default layout. Select it with `theme: 'github'`, configure it with `texel/themes/github`, and keep shared reading preferences in `reader`. See the [configuration reference](docs/manual/12-configuration.md), [Theme API v2](docs/spec/THEME_API_V2.md), [layout picker](examples/playground/themes/demo.ts), [third-party package example](examples/theme-paper/README.md) and [v1 API](docs/spec/THEME_SPEC.md).

```bash
# Build all four v2 examples and the official website from the monorepo root
node packages/texel/dist/cli.js build --project examples/minimal-book
node packages/texel/dist/cli.js build --project examples/minimal-blog
node packages/texel/dist/cli.js build --project examples/site
node packages/texel/dist/cli.js build --project examples/textbook
node packages/texel/dist/cli.js build --project site
```

## Documentation

| | |
|---|---|
| 📖 [User Manual](docs/manual/en/README.md) | Installation, `texel.config.ts`, Markdown/Frontmatter layout, notebooks, graph, CLI reference |
| 🧪 [Examples](examples/README.en.md) | Minimal book & blog, full textbook, multi-work site |
| 📐 [Specifications](docs/spec) | Language / Config / IR v3 / Compiler / Graph / Notebook / Numbering / References |
| 🏗 [Design Docs](docs/design) | PRD, architecture, tech stack, roadmap, testing |
| 🧾 [ADRs](docs/adr) & [Milestone Reports](docs/milestones) | Architectural decisions and verification evidence |

## Repository Layout

```
crates/            Pure-data Rust workspace: core · parser · compiler · engine
packages/texel/    Node.js CLI (`texel`), React 19 SSG, Vite 8 + Tailwind CSS v4 client islands (`client/`), Shiki, local KaTeX/MathJax, dev/preview servers
packages/create-texel/  Zero-dependency project scaffolder (`pnpm create texel`)
workers/python/    Optional Jupyter Notebook execution worker
examples/          Theme playground and four authoring examples (`minimal-book`, `minimal-blog`, `site`, `textbook`)
site/              Texel official documentation & live demo site (Texel v2)
tests/             Node, Python, and Playwright offline browser E2E suites
docs/              Specs, manuals, design docs, ADRs, milestone reports
```

## Development

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build --release -p texel-engine --locked
pnpm --filter texel build && pnpm --filter create-texel build
pnpm --filter texel test
python -m unittest discover -s tests/m39 -v
node node_modules/@playwright/test/cli.js test --reporter=list
```

## License

First-party code and documentation are licensed under the [MIT License](LICENSE). Third-party dependencies retain their respective licenses.
