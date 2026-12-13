<p align="center">
  <img src="docs/assets/texel-logo.svg" alt="Texel" height="72">
</p>

<p align="center">
  <b>Compile structured math notes (Markdown + Jupyter) into a static HTML site — with numbering, cross-references, citations, and an interactive knowledge graph.</b>
</p>

<p align="center">
  <b>English</b> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a>
</p>

---

## Features

- **CLI-only**: `texel create / add / init / check / build / graph / watch / serve / trust`
- **Markdown & `.ipynb`**: CommonMark + GFM, plus 18 built-in math environments (theorem, definition, proof, etc., with declarative custom environments), equations, three-line tables, figures, and figure groups.
- **Automatic numbering & references**: All numbering, `@thm-xxx` cross-references, and BibTeX/CSL citations are resolved by the compiler, supporting forward and cross-page references.
- **Interactive knowledge graph**: Obsidian-style force-directed graph with drag, zoom, hover neighborhood highlighting, click preview, and double-click navigation, alongside backlinks, hover previews, and offline search.
- **Light / dark themes**: Follows system preference with manual toggle and persistence; equations, code blocks, and the graph canvas update in sync.
- Dynamic math and static KaTeX use CDN assets. For offline math, prepare Node.js and the locked packages, then run `texel build --renderer mathjax --math-mode static`. Cytoscape stays local.
- **Security-first**: Never modifies source files, rejects symlinks and path escapes outside the project root, sanitizes HTML/SVG, and never executes notebooks by default (`--execute` requires explicit trust).

## Publishing books and articles

Create a site, a standalone book or a blog. Use @ref(algebra::thm-spectral) across works. Excluded targets retain previews without links. [Manual](docs/manual/en/09-publication.md)

```sh
texel create library --project
texel add book algebra --project library
texel add blog svd --project library
texel create textbook --book
texel create posts --blog --collection
texel build --project examples/site
texel build --project examples/site --blog svd
```

## Quick Start

[Installation guide](docs/manual/en/01-quickstart.md) · From the full checkout with cached dependencies, `cargo install --path crates/cli --locked --offline` installs just the CLI.

```bash
# Build from source (or download a release archive from Releases)
cargo build --release --locked --bin texel

# Create and build a new project
texel init my-notes
texel build --project my-notes          # outputs to my-notes/dist/html
texel serve --project my-notes --watch  # local preview server

# Build the full example book (Markdown, Notebook, includes, figures)
texel build --project examples/textbook
```

## Documentation

| | |
|---|---|
| 🌐 [Online Docs & Live Demo](https://hikariori.github.io/Texel/books/guide-en/index.html) | Project introduction, user guide, and full interactive demo built by Texel itself (`site/`) |
| 📖 [User Manual](docs/manual/en/README.md) | Installation, configuration, syntax, notebooks, graph, CLI reference, diagnostics |
| 🧪 [Examples](examples/README.en.md) | Minimal book and blog, full textbook, multi-work site, with commands to reproduce each |
| 📐 [Specifications](docs/spec) | Language / config / IR / graph / notebook / numbering / references / extensions |
| 🏗 [Design Docs](docs/design) | PRD, architecture, tech stack, roadmap, testing |
| 🧾 [ADRs](docs/adr) & [Milestone Reports](docs/milestones) | Architectural decisions and verification evidence |
| 🎨 [Logos](docs/assets) | `texel-logo.svg`, `texel-mark.svg` |

## Repository Layout

```
crates/        Rust workspace: core · parser · compiler · render-html · cli
workers/python Notebook execution worker (external process)
examples/      Four v2 examples, listed in examples/README.en.md
site/          Documentation & live demo site (deployed to GitHub Pages by Texel)
tests/         pytest, Playwright, and fixtures
docs/          Manual, specifications, design docs, ADRs, milestone reports
scripts/       package.py (release packaging), audit.py (dependency audit)
vendor/        Patched third-party dependencies
```

## Development

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
cargo test --workspace --locked --offline
python -m pytest tests -q          # build texel first and install workers/python/requirements.lock
pnpm install --frozen-lockfile && pnpm test          # offline browser tests (Playwright)
python scripts/package.py          # build dist/texel-<version>-<target> release archive
```

Dependencies are locked and Cargo defaults to offline mode (`.cargo/config.toml`); on first setup, run `cargo fetch --locked --config net.offline=false`. Before contributing, please read [AGENTS.md](AGENTS.md) and the [testing guide](docs/design/TESTING.md). See [`.github/workflows`](.github/workflows) for CI; pushing a `v*` tag automatically builds Windows / Linux / macOS release packages.

## License

First-party code and documentation are licensed under the [MIT License](LICENSE). Third-party dependencies and vendored packages retain their respective licenses; see the [dependency license inventory](docs/milestones/m0/LICENSES.md).
