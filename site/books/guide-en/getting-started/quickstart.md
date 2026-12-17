---
id: ch-quickstart
---

# Installation and first build

@ref(guide::ch-quickstart, text="简体中文") · English · @ref(guide-ja::ch-quickstart, text="日本語")

## Install Texel

Texel v2 is distributed on npm (requires Node.js 22+ and pnpm 10+). The platform-specific Rust compiler engine (`texel-engine`) is installed automatically through `optionalDependencies`:

```sh
# Scaffold a new Texel v2 project
pnpm create texel my-notes

# Or install into an existing project
pnpm add -D texel
```

To build from source, use the Rust version in `rust-toolchain.toml` alongside Node.js 22+ and pnpm 10+:

```sh
cargo build --release --locked -p texel-engine
pnpm install --frozen-lockfile
pnpm build
```

- Markdown compilation, KaTeX / MathJax 4 math pre-rendering, Shiki code highlighting, and reading saved notebook outputs work out of the box after `pnpm install` with zero runtime CDN dependency.
- Notebook execution (`--execute`) additionally requires Python, the packages locked in `workers/python/requirements.lock`, and a Jupyter kernel. Point `TEXEL_WORKER_DIR` at a trusted `workers/python` directory. Review the code and grant trust before using `--execute`.

Texel does not install Python dependencies automatically.

## Publish your first chapter

```sh
pnpm create texel calculus
cd calculus
pnpm install
pnpm exec texel new book analysis --title "Calculus"
pnpm exec texel new chapter limits --book analysis --title "Limits"
pnpm exec texel check
pnpm exec texel build
pnpm exec texel dev
```

Edit `books/analysis/limits.md` below `# Limits` (using `##` for sections). Open `dist/index.html` or the printed loopback preview URL from `texel dev`. Save a change to trigger an automatic rebuild, and stop the server with Ctrl+C.

## Try the repository examples

```sh
pnpm exec texel build --project examples/minimal-book
pnpm exec texel build --project examples/textbook
pnpm exec texel build --project site
```

Run example commands from the repository root. Output is written to `<project>/dist/` (for example `examples/textbook/dist/index.html`). All math and code assets are bundled locally at build time.

## Publish to a static host

Build the official documentation project with `pnpm exec texel build --project site` and publish the entire `site/dist/` directory. All generated links and assets are relative and work under a subdirectory (such as GitHub Pages). Before committing changes to `examples/textbook`, run `python scripts/sync_site_demo.py --check`.
