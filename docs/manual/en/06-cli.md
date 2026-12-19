# 06 CLI Reference (Texel v2)

[简体中文](../06-cli.md) · **English** · [日本語](../ja/06-cli.md)

Texel v2 exposes standard npm/pnpm commands (`pnpm create texel`, `pnpm texel <cmd>`, `npx texel <cmd>`) and automatically invokes the platform-native `texel-engine` binary (`TEXEL_ENGINE_BIN` overrides the binary path).

| Command | Description |
|---|---|
| `texel tui [--project <path>] [--locale <locale>]` | Use ↑/↓ or 1–9, Enter to run, q to exit. 3 shows build stages and elapsed time. 5 initializes a project in the menu language (blank folder uses --project), 6 adds a book, 7 adds a chapter. Type /q to cancel. Review the file plan and enter y to write or Enter to cancel. |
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

## Interactive workflow

```bash
pnpm texel tui --project . --locale en
```

Home shows the directory name, configuration file presence and counts of book and blog directories containing index.md. Select with ↑ ↓ or a number and press Enter. Home refreshes after completion, cancellation or failure. Press q or Esc at home to exit.

1. Choose 5 to initialize. A new subfolder becomes the active project. Leave the name blank to use the current project directory.
2. Choose 6 to create a book and 7 to add a chapter. Use the arrows to select a book or part (e.g. algebra/part-1), or Esc to go back. You can enter a path manually if it is absent from the manifest list. Confirm the file plan with y or cancel with /q.
3. Choose 3 to build and 4 to preview, or 2 for live development. Once the server starts, Enter or Esc stops it and returns home.

Counts do not validate frontmatter. Choose 1 to check the project. Scripts should use individual commands for their exit codes.

Wide terminals group project and writing actions. Use j/k to move down/up, ? for help and / to search by command, number or translated label. Use arrows in search, Enter to run and Esc to clear. Choose 8 to add a part to a book using parts or 9 to create a blog post. Enter a slug and title, then review the file plan.

### Browse a project and inspect errors

In `texel tui`, type `/tree` and press Enter, or press ↑ to select item 10. Parts, chapters and appendices follow manifest order. Press Enter on a `+` node to add a part or chapter. A `!` marks a missing entry. Esc returns.

Press 1 then Enter to check. Select 1, 2 or 3 and press Enter to show all diagnostics, errors or warnings. Enter on a diagnostic shows the full message and related locations. From home, press 3 then Enter to build. The summary gives stage durations and, on success, page and content asset counts. Ctrl+C stops before the next stage or waits for publication to finish.
