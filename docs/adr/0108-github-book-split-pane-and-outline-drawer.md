# ADR 0108: GitHub Theme Book Split-Pane Scrolling, Wide Resizer, Sticky Header, and Collapsible Outline Drawer

- Status: Accepted
- Date: 2026-12-26

## Context

After ADR 0106 introduced the full-bleed Book file-tree shell in the GitHub theme, side-by-side comparison against GitHub's live repository code/blob viewer surfaced four interaction and layout gaps:

1. **Sidebar scroll coupling and unpinned chrome**: `.tx-book-sidebar` used a fixed `height: 100vh` even while the `100px` topbar was visible, and `.tx-sidebar-inner` scrolled as one container. Scrolling the file tree pushed the `Files` bar, book selector, and `Go to file` input out of view and chained into window scrolling.
2. **Narrow sidebar resize cap and faint drag handle**: Sidebar resizing was clamped at `420px` in both `dom.ts` and `theme-init.ts`, preventing wide expansion for long chapter titles, and the resizer highlighted with a faint `opacity: 0.45` overlay instead of GitHub's crisp solid blue divider bar.
3. **Unpinned breadcrumb and file box header**: Scrolling down a long chapter scrolled the breadcrumb path and file header bar out of view, with no `↑ Top` quick-return button.
4. **Static right-rail TOC instead of GitHub's collapsible `Outline` drawer**: On GitHub's blob viewer, the Outline starts closed so the document takes full reading width, toggles open/closed via the `ListUnorderedIcon` button in the file box header, and opens a bordered right-side panel with an `Outline` header (`×` close button), a pinned `Filter headings` live filter (`FilterIcon`), and independently scrolling pill-highlighted heading items.

## Decision

1. **Viewport-fitted independent split-pane scrolling**
   - Wrap the sidebar header controls (`.tx-gh-files-bar`, `.tx-sidebar-title`, `.tx-gh-file-filter`) in `.tx-gh-files-top` (`display: contents` on non-GitHub presets; `flex: none` on GitHub) so only `.tx-sidebar-tree` scrolls (`flex: 1 1 auto; overflow-y: auto; overscroll-behavior: contain`).
   - Dynamically track `.tx-topbar`'s visible bottom into `--tx-gh-pane-top` and `.tx-footer`'s visible overlap into `--tx-gh-pane-bottom` on scroll/resize/observer updates so both `#tx-book-sidebar` and `#tx-book-outline` use `height: calc(100dvh - var(--tx-gh-pane-top, var(--tx-topbar-h)) - var(--tx-gh-pane-bottom, 0px))`, fitting cleanly at `scrollY = 0`, expanding to `100dvh` once the topbar scrolls away, and never getting pushed above `y = 0` by the footer.
   - Persist per-book `.tx-sidebar-tree` scroll offset and collapsed Part state in `sessionStorage` across chapter navigations, auto-expanding and revealing the active chapter's Part when needed.
   - Render both `FileDirectoryOpenFillIcon` and `FileDirectoryFillIcon` on Part rows (switching via `aria-expanded`) and highlight the entire `.tx-gh-part-row` with a unified 4px left accent bar.
2. **Wide resizable sidebar divider**
   - In GitHub preset, allow dragging `.tx-sidebar-resizer` from `220px` up to `Math.max(420, Math.min(Math.round(window.innerWidth * 0.6), window.innerWidth - 360))`, restore the same range in `theme-init.ts`, clamp on viewport shrink, support double-click reset, and render a crisp full-opacity 4px `var(--gh-focus)` indicator on hover/focus/drag.
3. **Sticky book breadcrumb, Part path segment, `↑ Top` button, and sticky file box header**
   - Include the parent Part segment (`account / book / part-id / chapter.md`, linked back to the Part page) in `GitHubBookHeader` for chapters belonging to a Part.
   - Stick `.tx-gh-doc-header` at `top: 0` inside `.tx-book-shell:not(.tx-examples)` and reveal a `↑ Top` (`ArrowUpIcon`) action when `data-stuck="true"`.
   - Stick `.tx-gh-doc-box > .tx-gh-box-head` directly below `.tx-gh-doc-header` (`top: var(--tx-gh-sticky-header-h, 52px)`), add `scroll-margin-top: 112px` on prose headings/sections, and update scrollspy cutoff accordingly.
4. **Collapsible right-hand `Outline` drawer**
   - Add a `ListUnorderedIcon` toggle button (`.tx-gh-outline-toggle`) to `GitHubBoxHead` when a chapter has headings.
   - Style `#tx-book-outline` as a GitHub Outline panel (closed by default on desktop, persisted via `localStorage` key `texel-gh-outline` and restored pre-paint in `theme-init.ts`, and rendered as a right-side overlay drawer with backdrop/Escape close at `<= 1012px`) featuring `Outline` + `×` (`XIcon`) header, `Filter headings` live filter (`FilterIcon`) with empty state, and independently scrolling rounded heading items.

## Consequences

- GitHub Book reading views now match GitHub's split-pane scrolling, wide drag resizing, sticky file chrome, and collapsible searchable Outline drawer without modifying `texel-engine` or regressing non-GitHub themes.
