# ADR 0106: GitHub Theme Full-Bleed Book File-Tree and Directory View

- Status: Accepted
- Date: 2026-12-26

## Context

In the GitHub theme, Book pages (`books/<slug>/index.html`, `books/<slug>/parts/<id>.html`, `books/<slug>/chapters/<id>.html`, `books/<slug>/references.html`) previously inherited a centered `max-width: 1400px` wrapper (`padding: 0 24px`) with a static sidebar and an inline contents list rendered at the bottom of the `README.md` card. On wide desktop monitors this left large empty side gutters and did not match GitHub's repository Code / File-Tree experience (`Files` docked flush to the left viewport edge, `Go to file` search input, collapsible directory tree, and the file directory table displayed above `README.md`).

## Decision

1. **Full-bleed Book viewport shell (GitHub theme only)**
   - For `:root[data-preset=github] .tx-book-shell:not(.tx-examples)`, remove the `1400px` centered cap and horizontal shell padding so the `Files` pane docks flush at `x = 0` (`--tx-sidebar-w: 300px`), while `.tx-topbar:has(~ .tx-book-shell:not(.tx-examples))` scrolls out of view (`position: relative`) so both `.tx-book-sidebar` and `.tx-book-aside` remain sticky at `top: 0; height: 100vh`.
   - Keep `main.tx-book-main` full-width (`max-width: none; padding: 16px 24px 48px`) so the directory table and document box align cleanly, while constraining `.tx-gh-doc-box .tx-prose` to `max-width: 1012px; margin: 0 auto` for comfortable reading measure.
2. **GitHub `Files` sidebar chrome & interactive file tree**
   - Add a `.tx-gh-files-bar` header (`SidebarCollapseIcon` toggle + `Files` heading) and a `.tx-gh-file-filter` (`Go to file` live filter input) inside `BookSidebar` (omitted on the Syntax Examples catalog).
   - Add a `.tx-gh-files-expand` (`SidebarExpandIcon`) button in `GitHubBookHeader`, shown when the desktop sidebar is collapsed (`:root[data-sidebar="collapsed"]`) or on mobile (`<= 960px`).
   - Wrap each Part heading in `.tx-gh-part-row` with a `.tx-gh-tree-toggle` chevron button (`aria-expanded="true"` by default) and `FileDirectoryFillIcon`, single-line truncated links with full-title tooltips, and vertical guide borders.
   - Wire collapse/expand and case-insensitive live tree filtering in `initBookSidebar()` (`packages/texel/client/src/lib/dom.ts`).
3. **Directory table above `README.md` on Book Home and Part pages**
   - Render `<section className="tx-gh-only tx-gh-dir-box">` directly above `<div className="tx-gh-doc-box">` on Book Home (Parts or Chapters, Appendices, and Bibliography) and Part pages (prefixed with a `..` parent row linking back to Book Home).
   - Display three columns (`Name`, muted `Summary`/preview, and right-aligned chapter count / reading metrics gated by `theme.github.books.showWordCount` and `showReadingTime`), collapsing the middle summary column at `<= 960px`.
   - In fixed GitHub mode, omit the duplicate inline `.tx-contents` / `.tx-toc` inside `.tx-prose`; in Switcher mode, keep it marked with `data-gh-hidden` so switching to `Source` or `Folio` restores their native inline contents list seamlessly.

## Consequences

- GitHub theme Books now match GitHub's repository Code / File-Tree layout on desktop and mobile without introducing any HTML/CSS into the Rust `texel-engine`.
- Non-GitHub themes (`Source`, `Folio`, `Paper`, `Editorial`, `Mono`) and Switcher mode retain their existing DOM and styles with zero regressions.
