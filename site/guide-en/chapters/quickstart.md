# Installation and first build

@ref(guide::ch-quickstart, text="简体中文") · English · @ref(guide-ja::ch-quickstart, text="日本語")

## Install Texel

Unpack the release archive for your platform and add its `bin` directory to `PATH`. Keep `workers/` next to `bin/`. The package includes four examples and the manual under `docs/manual/`. Python is optional for reading saved outputs. Static math needs Node.js and the math packages.

To build from source, use the Rust version in `rust-toolchain.toml`. The first command needs network access and can be skipped if the locked dependencies are cached. The executable goes into `target/release/`. The optional packaging command writes an archive to `dist/`.

```sh
cargo fetch --locked --config net.offline=false
cargo build --release --locked --offline --bin texel
python scripts/package.py
```

To install just the CLI, run `cargo install --path crates/cli --locked --offline` from the complete checkout after fetching the locked sources. Add Cargo’s installation `bin/` to `PATH`. This project does not currently offer installation from crates.io. The workers and examples stay in the checkout.

- Markdown and saved notebook outputs need only the CLI. Dynamic math uses a CDN at reading time.
- Static math needs Node.js and the packages locked by `package.json` and `pnpm-lock.yaml` at the archive root. For a separate binary, point `TEXEL_MATH_WORKER` at the trusted `workers/math/render_math.mjs` script.
- Notebook execution needs Python, the dependencies in `workers/python/requirements.lock` and a Jupyter kernel. Point `TEXEL_WORKER_DIR` at a trusted `workers/python` directory. Review the code and grant trust before using `--execute`.

Texel does not install dependencies. See `THIRD-PARTY-LICENSES.md` and `licenses/` in the archive for declarations and license files.

## Publish your first chapter

```sh
texel create calculus --book
texel add chapter limits --project calculus
texel add section sequences --chapter limits --project calculus
texel check --project calculus
texel build --project calculus
texel serve --project calculus --watch
```

Edit `calculus/chapters/sequences.md` below its H2. Keep the heading in sync with the section title in `book.toml`. Open `calculus/dist/html/index.html` or the printed preview URL. Save a change to rebuild. Stop the server with Ctrl+C. Use `texel watch --project calculus` for rebuilds without a server.

## Try a complete book or a v1 notebook project

```sh
texel build --project examples/textbook
texel init my-notes
texel check --project my-notes
texel build --project my-notes
```

Run example commands from the repository or release root. `init` requires a new or empty directory. It creates the v1 files `texel.toml`, `book.toml` and `notes/intro.md`. The new project opens at `my-notes/dist/html/index.html`. For a v2 site or blog use `create`. Normal builds download nothing. Dynamic math uses a CDN when readers open the page.

## Publish to a static host

Build the official project with `texel build --project site`. Publish all of `site/dist/html/`, including assets. Relative links work under a subdirectory. The repository’s `.github/workflows/pages.yml` checks and builds this project before uploading the Pages artifact. Run `python scripts/sync_site_demo.py --check` and `python scripts/sync_site_guides.py --check` before publishing changes to the examples or translated guides.
