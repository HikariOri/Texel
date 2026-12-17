# 06 CLI Reference (Texel v2)

[简体中文](../06-cli.md) · **English** · [日本語](../ja/06-cli.md)

Texel v2 exposes standard npm/pnpm commands (`pnpm create texel`, `pnpm texel <cmd>`, `npx texel <cmd>`) and automatically invokes the platform-native `texel-engine` binary (`TEXEL_ENGINE_BIN` overrides the binary path).

| Command | Description |
|---|---|
| `pnpm create texel [dir]` | Scaffold a new Texel v2 project (`package.json`, `texel.config.ts`, sample book/blog/about) |
| `texel init [dir]` | Initialize a Texel v2 project in `[dir]` (`--title`, `--locale`, `--parts`, `--force`, `--dry-run`) |
| `texel new book <slug>` | Create `books/<slug>/index.md` (`--parts` for part-organized books) |
| `texel new part <book>/<part>` | Create a part and append it to the book frontmatter `parts` list |
| `texel new chapter <book>[/<part>]/<name>` | Create an atomic single-file chapter (`--notebook` for `.ipynb`) and register it in `chapters` |
| `texel new blog <slug>` | Create `blogs/<slug>/index.md` with matching frontmatter `title` and `#` heading |
| `texel dev` | Start live-reload dev server; style-only config edits skip Rust; preserves `dist/` on error with live overlay |
| `texel build` | Run two-stage Rust IR v3 compile + React 19 SSG build and atomically publish `site.output` (`-j, --jobs <N>`, `--execute`, `--no-cache`, `--json`) |
| `texel preview` | Serve static output over loopback HTTP with RFC 9110 Byte Range video support |
| `texel check` | Validate config, frontmatter, syntax, references, and bibliography (`-j, --jobs <N>`, `--json`, `--locale`, `--execute`) |
| `texel graph` | Export full or `--focus <id> --depth <1-3>` local subgraph JSON |
| `texel format <file>` | Check or apply CJK/Latin/math spacing (`--check` / `--write`) |
| `texel trust <notebook>` | Record explicit trust for a `.ipynb` path before `--execute` |
