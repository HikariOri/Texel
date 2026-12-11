//! Embedded offline KaTeX 0.19.1, MathJax 4.1.3 SVG, Cytoscape 3.35.1, Hayagriva notice, CSS, and reader JS.

use texel_core::Artifact;

macro_rules! katex_font {
    ($name:literal) => {
        (
            concat!("assets/katex/fonts/", $name),
            include_bytes!(concat!("../assets/katex/fonts/", $name)).as_slice(),
        )
    };
}

const KATEX_ASSETS: &[(&str, &[u8])] = &[
    (
        "assets/katex/LICENSE",
        include_bytes!("../assets/katex/LICENSE"),
    ),
    (
        "assets/katex/katex.min.css",
        include_bytes!("../assets/katex/katex.min.css"),
    ),
    (
        "assets/katex/katex.min.js",
        include_bytes!("../assets/katex/katex.min.js"),
    ),
    katex_font!("KaTeX_AMS-Regular.ttf"),
    katex_font!("KaTeX_AMS-Regular.woff"),
    katex_font!("KaTeX_AMS-Regular.woff2"),
    katex_font!("KaTeX_Caligraphic-Bold.ttf"),
    katex_font!("KaTeX_Caligraphic-Bold.woff"),
    katex_font!("KaTeX_Caligraphic-Bold.woff2"),
    katex_font!("KaTeX_Caligraphic-Regular.ttf"),
    katex_font!("KaTeX_Caligraphic-Regular.woff"),
    katex_font!("KaTeX_Caligraphic-Regular.woff2"),
    katex_font!("KaTeX_Fraktur-Bold.ttf"),
    katex_font!("KaTeX_Fraktur-Bold.woff"),
    katex_font!("KaTeX_Fraktur-Bold.woff2"),
    katex_font!("KaTeX_Fraktur-Regular.ttf"),
    katex_font!("KaTeX_Fraktur-Regular.woff"),
    katex_font!("KaTeX_Fraktur-Regular.woff2"),
    katex_font!("KaTeX_Main-Bold.ttf"),
    katex_font!("KaTeX_Main-Bold.woff"),
    katex_font!("KaTeX_Main-Bold.woff2"),
    katex_font!("KaTeX_Main-BoldItalic.ttf"),
    katex_font!("KaTeX_Main-BoldItalic.woff"),
    katex_font!("KaTeX_Main-BoldItalic.woff2"),
    katex_font!("KaTeX_Main-Italic.ttf"),
    katex_font!("KaTeX_Main-Italic.woff"),
    katex_font!("KaTeX_Main-Italic.woff2"),
    katex_font!("KaTeX_Main-Regular.ttf"),
    katex_font!("KaTeX_Main-Regular.woff"),
    katex_font!("KaTeX_Main-Regular.woff2"),
    katex_font!("KaTeX_Math-BoldItalic.ttf"),
    katex_font!("KaTeX_Math-BoldItalic.woff"),
    katex_font!("KaTeX_Math-BoldItalic.woff2"),
    katex_font!("KaTeX_Math-Italic.ttf"),
    katex_font!("KaTeX_Math-Italic.woff"),
    katex_font!("KaTeX_Math-Italic.woff2"),
    katex_font!("KaTeX_SansSerif-Bold.ttf"),
    katex_font!("KaTeX_SansSerif-Bold.woff"),
    katex_font!("KaTeX_SansSerif-Bold.woff2"),
    katex_font!("KaTeX_SansSerif-Italic.ttf"),
    katex_font!("KaTeX_SansSerif-Italic.woff"),
    katex_font!("KaTeX_SansSerif-Italic.woff2"),
    katex_font!("KaTeX_SansSerif-Regular.ttf"),
    katex_font!("KaTeX_SansSerif-Regular.woff"),
    katex_font!("KaTeX_SansSerif-Regular.woff2"),
    katex_font!("KaTeX_Script-Regular.ttf"),
    katex_font!("KaTeX_Script-Regular.woff"),
    katex_font!("KaTeX_Script-Regular.woff2"),
    katex_font!("KaTeX_Size1-Regular.ttf"),
    katex_font!("KaTeX_Size1-Regular.woff"),
    katex_font!("KaTeX_Size1-Regular.woff2"),
    katex_font!("KaTeX_Size2-Regular.ttf"),
    katex_font!("KaTeX_Size2-Regular.woff"),
    katex_font!("KaTeX_Size2-Regular.woff2"),
    katex_font!("KaTeX_Size3-Regular.ttf"),
    katex_font!("KaTeX_Size3-Regular.woff"),
    katex_font!("KaTeX_Size3-Regular.woff2"),
    katex_font!("KaTeX_Size4-Regular.ttf"),
    katex_font!("KaTeX_Size4-Regular.woff"),
    katex_font!("KaTeX_Size4-Regular.woff2"),
    katex_font!("KaTeX_Typewriter-Regular.ttf"),
    katex_font!("KaTeX_Typewriter-Regular.woff"),
    katex_font!("KaTeX_Typewriter-Regular.woff2"),
];

const MATHJAX_ASSETS: &[(&str, &[u8])] = &[
    (
        "assets/mathjax/LICENSE",
        include_bytes!("../assets/mathjax/LICENSE"),
    ),
    (
        "assets/mathjax/startup.js",
        include_bytes!("../assets/mathjax/startup.js"),
    ),
    (
        "assets/mathjax/core.js",
        include_bytes!("../assets/mathjax/core.js"),
    ),
    (
        "assets/mathjax/loader.js",
        include_bytes!("../assets/mathjax/loader.js"),
    ),
    (
        "assets/mathjax/input/tex-base.js",
        include_bytes!("../assets/mathjax/input/tex-base.js"),
    ),
    (
        "assets/mathjax/input/tex/extensions/ams.js",
        include_bytes!("../assets/mathjax/input/tex/extensions/ams.js"),
    ),
    (
        "assets/mathjax/input/tex/extensions/newcommand.js",
        include_bytes!("../assets/mathjax/input/tex/extensions/newcommand.js"),
    ),
    (
        "assets/mathjax/input/tex/extensions/configmacros.js",
        include_bytes!("../assets/mathjax/input/tex/extensions/configmacros.js"),
    ),
    (
        "assets/mathjax/output/svg.js",
        include_bytes!("../assets/mathjax/output/svg.js"),
    ),
    (
        "assets/mathjax/newcm/svg.js",
        include_bytes!("../assets/mathjax/newcm/svg.js"),
    ),
    (
        "assets/mathjax/newcm/svg/dynamic/accents.js",
        include_bytes!("../assets/mathjax/newcm/svg/dynamic/accents.js"),
    ),
    (
        "assets/mathjax/newcm/svg/dynamic/arrows.js",
        include_bytes!("../assets/mathjax/newcm/svg/dynamic/arrows.js"),
    ),
    (
        "assets/mathjax/newcm/svg/dynamic/calligraphic.js",
        include_bytes!("../assets/mathjax/newcm/svg/dynamic/calligraphic.js"),
    ),
    (
        "assets/mathjax/newcm/svg/dynamic/double-struck.js",
        include_bytes!("../assets/mathjax/newcm/svg/dynamic/double-struck.js"),
    ),
    (
        "assets/mathjax/newcm/svg/dynamic/fraktur.js",
        include_bytes!("../assets/mathjax/newcm/svg/dynamic/fraktur.js"),
    ),
    (
        "assets/mathjax/newcm/svg/dynamic/marrows.js",
        include_bytes!("../assets/mathjax/newcm/svg/dynamic/marrows.js"),
    ),
    (
        "assets/mathjax/newcm/svg/dynamic/math.js",
        include_bytes!("../assets/mathjax/newcm/svg/dynamic/math.js"),
    ),
    (
        "assets/mathjax/newcm/svg/dynamic/monospace.js",
        include_bytes!("../assets/mathjax/newcm/svg/dynamic/monospace.js"),
    ),
    (
        "assets/mathjax/newcm/svg/dynamic/mshapes.js",
        include_bytes!("../assets/mathjax/newcm/svg/dynamic/mshapes.js"),
    ),
    (
        "assets/mathjax/newcm/svg/dynamic/script.js",
        include_bytes!("../assets/mathjax/newcm/svg/dynamic/script.js"),
    ),
    (
        "assets/mathjax/newcm/svg/dynamic/symbols.js",
        include_bytes!("../assets/mathjax/newcm/svg/dynamic/symbols.js"),
    ),
    (
        "assets/mathjax/newcm/svg/dynamic/variants.js",
        include_bytes!("../assets/mathjax/newcm/svg/dynamic/variants.js"),
    ),
];

const CYTOSCAPE_ASSETS: &[(&str, &[u8])] = &[
    (
        "assets/cytoscape/LICENSE",
        include_bytes!("../assets/cytoscape/LICENSE"),
    ),
    (
        "assets/cytoscape/cytoscape.min.js",
        include_bytes!("../assets/cytoscape/cytoscape.min.js"),
    ),
];

const HAYAGRIVA_NOTICE: &[u8] = include_bytes!("../assets/HAYAGRIVA-NOTICE");

const THEME_CSS: &str = r#":root {
  color-scheme: light;
  --tx-bg: #fcfcfa;
  --tx-fg: #1c1f24;
  --tx-muted: #5a6270;
  --tx-border: #d8dce3;
  --tx-surface: #f4f6f9;
  --tx-accent: #1d4ed8;
  --tx-accent-soft: #eff6ff;
  --tx-error-bg: #fef2f2;
  --tx-error-fg: #991b1b;
  --tx-error-border: #fca5a5;
  --tx-chip-border: #bfdbfe;
  --tx-code-bg: #f8fafc;
  --tx-graph-bg: #ffffff;
  --tx-g-node: #2563eb;
  --tx-g-def: #0f766e;
  --tx-g-bib: #7c3aed;
  --tx-g-struct: #64748b;
  --tx-g-cluster-bg: #f1f5f9;
  --tx-g-cluster-border: #94a3b8;
  --tx-g-sel: #dc2626;
  --tx-g-edge: #94a3b8;
  --tx-g-edge-label: #475569;
  --tx-g-dep: #dc2626;
  --tx-g-proof: #059669;
}
:root[data-theme="light"] { color-scheme: light; }
:root[data-theme="dark"] {
  color-scheme: dark;
  --tx-bg: #14161a;
  --tx-fg: #e6e8ec;
  --tx-muted: #9aa3b2;
  --tx-border: #2e333b;
  --tx-surface: #1c2027;
  --tx-accent: #7aa2ff;
  --tx-accent-soft: #1e2a44;
  --tx-error-bg: #3a1a1a;
  --tx-error-fg: #fca5a5;
  --tx-error-border: #7f1d1d;
  --tx-chip-border: #2f4a7a;
  --tx-code-bg: #1a1e24;
  --tx-graph-bg: #101216;
  --tx-g-node: #60a5fa;
  --tx-g-def: #2dd4bf;
  --tx-g-bib: #a78bfa;
  --tx-g-struct: #94a3b8;
  --tx-g-cluster-bg: #1e232b;
  --tx-g-cluster-border: #475569;
  --tx-g-sel: #f87171;
  --tx-g-edge: #64748b;
  --tx-g-edge-label: #94a3b8;
  --tx-g-dep: #f87171;
  --tx-g-proof: #34d399;
}
@media (prefers-color-scheme: dark) {
  :root:not([data-theme]) {
    color-scheme: dark;
    --tx-bg: #14161a;
    --tx-fg: #e6e8ec;
    --tx-muted: #9aa3b2;
    --tx-border: #2e333b;
    --tx-surface: #1c2027;
    --tx-accent: #7aa2ff;
    --tx-accent-soft: #1e2a44;
    --tx-error-bg: #3a1a1a;
    --tx-error-fg: #fca5a5;
    --tx-error-border: #7f1d1d;
    --tx-chip-border: #2f4a7a;
    --tx-code-bg: #1a1e24;
    --tx-graph-bg: #101216;
  }
}
.tx-theme-toggle {
  font: inherit;
  font-size: 0.88rem;
  padding: 0.2rem 0.6rem;
  border: 1px solid var(--tx-border);
  border-radius: 4px;
  background: var(--tx-surface);
  color: var(--tx-fg);
  cursor: pointer;
}
.tx-theme-toggle:hover, .tx-theme-toggle:focus-visible {
  border-color: var(--tx-accent);
  outline: 2px solid var(--tx-accent);
  outline-offset: 1px;
}
* { box-sizing: border-box; }
body {
  margin: 0;
  padding: 2rem 1.25rem 4rem;
  background: var(--tx-bg);
  color: var(--tx-fg);
  font-family: "Noto Serif SC", "Source Han Serif SC", Georgia, "Times New Roman", serif;
  line-height: 1.75;
}
main {
  max-width: 52rem;
  margin: 0 auto;
}
main.tx-graph-main {
  max-width: 78rem;
}
.tx-nav {
  margin-bottom: 1.5rem;
  font-size: 0.92rem;
  color: var(--tx-muted);
  display: flex;
  flex-wrap: wrap;
  justify-content: space-between;
  align-items: center;
  gap: 0.75rem;
}
.tx-nav-tools {
  display: inline-flex;
  align-items: center;
  gap: 0.65rem;
}
.tx-nav a, a { color: var(--tx-accent); }
.tx-search-trigger {
  font: inherit;
  font-size: 0.88rem;
  padding: 0.2rem 0.6rem;
  border: 1px solid var(--tx-border);
  border-radius: 4px;
  background: var(--tx-surface);
  color: var(--tx-fg);
  cursor: pointer;
}
.tx-search-trigger:hover, .tx-search-trigger:focus-visible {
  border-color: var(--tx-accent);
  outline: 2px solid var(--tx-accent);
  outline-offset: 1px;
}
.tx-env {
  margin: 1.25rem 0;
  padding: 0.85rem 1.1rem;
  border-left: 3px solid var(--tx-accent);
  background: var(--tx-surface);
  border-radius: 0 4px 4px 0;
}
.tx-env-proof, .tx-env-solution, .tx-env-remark {
  border-left-color: var(--tx-muted);
  background: transparent;
}
.tx-env-header {
  font-weight: 700;
  margin-bottom: 0.35rem;
}
.tx-env-title {
  margin-left: 0.45rem;
  font-weight: 600;
}
.tx-equation {
  margin: 1.1rem 0;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  overflow-x: auto;
}
.tx-equation .tx-math-display {
  flex: 1 1 auto;
  text-align: center;
}
.tx-equation-number {
  flex: 0 0 auto;
  color: var(--tx-muted);
  font-variant-numeric: tabular-nums;
}
.tx-env-num, .tx-heading-num {
  margin-left: 0.35rem;
  font-variant-numeric: tabular-nums;
}
.tx-heading-num {
  margin-left: 0;
  margin-right: 0.45rem;
  color: var(--tx-muted);
}
.tx-toc ul, .tx-outline ul {
  padding-left: 1.3rem;
}
.tx-outline {
  margin: 1rem 0 1.5rem;
  padding: 0.75rem 1rem;
  background: var(--tx-surface);
  border: 1px solid var(--tx-border);
  border-radius: 4px;
  font-size: 0.94rem;
}
.tx-outline-title {
  font-weight: 700;
  margin-bottom: 0.35rem;
}
.tx-pager {
  margin-top: 2.5rem;
  padding-top: 1rem;
  border-top: 1px solid var(--tx-border);
  display: flex;
  justify-content: space-between;
  gap: 1rem;
  font-size: 0.95rem;
}
.tx-ref, .tx-cite {
  text-decoration: none;
  border-bottom: 1px dotted var(--tx-accent);
}
.tx-ref:hover, .tx-cite:hover {
  border-bottom-style: solid;
}
.tx-backlinks {
  margin-top: 2.25rem;
  padding: 1rem 1.15rem;
  background: var(--tx-surface);
  border: 1px solid var(--tx-border);
  border-radius: 6px;
}
.tx-backlinks h2 {
  margin: 0 0 0.65rem;
  font-size: 1.05rem;
}
.tx-backlinks-list {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  flex-direction: column;
  gap: 0.65rem;
}
.tx-backlinks-list li {
  padding: 0.5rem 0.7rem;
  background: var(--tx-bg);
  border: 1px solid var(--tx-border);
  border-radius: 4px;
}
.tx-backlink-meta {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.45rem;
  font-size: 0.9rem;
}
.tx-badge {
  display: inline-block;
  padding: 0.05rem 0.45rem;
  border-radius: 3px;
  font-size: 0.78rem;
  background: var(--tx-accent-soft);
  color: var(--tx-accent);
  border: 1px solid var(--tx-chip-border);
  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
}
.tx-backlink-snippet {
  margin: 0.3rem 0 0.2rem;
  font-size: 0.9rem;
  color: var(--tx-fg);
}
.tx-backlink-loc {
  font-size: 0.78rem;
  color: var(--tx-muted);
  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
}
.tx-bib-backlinks {
  display: inline-block;
  margin-left: 0.5rem;
  font-size: 0.84rem;
  color: var(--tx-muted);
}
.tx-hover-card {
  position: fixed;
  z-index: 1200;
  max-width: 24rem;
  padding: 0.7rem 0.9rem;
  background: var(--tx-bg);
  color: var(--tx-fg);
  border: 1px solid var(--tx-border);
  border-radius: 6px;
  box-shadow: 0 8px 24px rgba(15, 23, 42, 0.14);
  font-size: 0.88rem;
  line-height: 1.5;
  pointer-events: none;
}
.tx-hover-card-header {
  font-weight: 700;
  margin-bottom: 0.25rem;
}
.tx-hover-card-id {
  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
  font-size: 0.78rem;
  color: var(--tx-muted);
  margin-left: 0.4rem;
}
.tx-hover-card-body {
  color: var(--tx-muted);
}
.tx-search-backdrop {
  position: fixed;
  inset: 0;
  z-index: 1300;
  background: rgba(15, 23, 42, 0.42);
  display: flex;
  align-items: flex-start;
  justify-content: center;
  padding: 4rem 1rem 1rem;
}
.tx-search-backdrop[hidden] { display: none; }
.tx-search-dialog {
  width: 100%;
  max-width: 42rem;
  max-height: 80vh;
  display: flex;
  flex-direction: column;
  background: var(--tx-bg);
  border: 1px solid var(--tx-border);
  border-radius: 8px;
  box-shadow: 0 16px 40px rgba(15, 23, 42, 0.22);
  overflow: hidden;
}
.tx-search-controls {
  display: flex;
  flex-wrap: wrap;
  gap: 0.5rem;
  padding: 0.75rem;
  border-bottom: 1px solid var(--tx-border);
  background: var(--tx-surface);
}
.tx-search-input {
  flex: 1 1 14rem;
  padding: 0.45rem 0.65rem;
  font: inherit;
  border: 1px solid var(--tx-border);
  border-radius: 4px;
  background: var(--tx-bg);
  color: var(--tx-fg);
}
.tx-search-kind, .tx-search-close {
  padding: 0.4rem 0.6rem;
  font: inherit;
  font-size: 0.9rem;
  border: 1px solid var(--tx-border);
  border-radius: 4px;
  background: var(--tx-bg);
  color: var(--tx-fg);
  cursor: pointer;
}
.tx-search-status {
  padding: 0.35rem 0.75rem;
  font-size: 0.82rem;
  color: var(--tx-muted);
  border-bottom: 1px solid var(--tx-border);
}
.tx-search-results {
  list-style: none;
  margin: 0;
  padding: 0.5rem;
  overflow-y: auto;
  display: flex;
  flex-direction: column;
  gap: 0.4rem;
}
.tx-search-results a {
  display: block;
  padding: 0.55rem 0.7rem;
  border: 1px solid var(--tx-border);
  border-radius: 4px;
  text-decoration: none;
  color: var(--tx-fg);
}
.tx-search-results a:hover, .tx-search-results a:focus-visible {
  background: var(--tx-accent-soft);
  border-color: var(--tx-accent);
  outline: none;
}
.tx-search-item-head {
  font-weight: 700;
  font-size: 0.94rem;
}
.tx-search-item-preview {
  font-size: 0.84rem;
  color: var(--tx-muted);
  margin-top: 0.15rem;
}
.tx-graph-toolbar {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.55rem;
  padding: 0.75rem;
  background: var(--tx-surface);
  border: 1px solid var(--tx-border);
  border-radius: 6px;
  margin-bottom: 0.75rem;
  font-size: 0.88rem;
}
.tx-graph-toolbar label {
  display: inline-flex;
  align-items: center;
  gap: 0.3rem;
}
.tx-graph-toolbar select, .tx-graph-toolbar input[type="search"], .tx-graph-toolbar button {
  font: inherit;
  font-size: 0.86rem;
  padding: 0.25rem 0.5rem;
  border: 1px solid var(--tx-border);
  border-radius: 4px;
  background: var(--tx-bg);
  color: var(--tx-fg);
}
.tx-graph-toolbar button { cursor: pointer; }
.tx-graph-status {
  margin-bottom: 0.75rem;
  font-size: 0.88rem;
  color: var(--tx-muted);
}
.tx-graph-layout {
  display: grid;
  grid-template-columns: minmax(0, 2fr) minmax(18rem, 1fr);
  gap: 1rem;
  align-items: start;
}
#tx-graph-canvas {
  height: 540px;
  border: 1px solid var(--tx-border);
  border-radius: 6px;
  background: var(--tx-graph-bg);
}
.tx-graph-sidebar {
  display: flex;
  flex-direction: column;
  gap: 0.85rem;
}
.tx-graph-card {
  padding: 0.85rem 1rem;
  border: 1px solid var(--tx-border);
  border-radius: 6px;
  background: var(--tx-surface);
}
.tx-graph-card h2 {
  margin: 0 0 0.5rem;
  font-size: 1rem;
}
.tx-graph-node-list {
  list-style: none;
  margin: 0;
  padding: 0;
  max-height: 17rem;
  overflow-y: auto;
  display: flex;
  flex-direction: column;
  gap: 0.35rem;
}
.tx-graph-node-list li {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.4rem;
}
.tx-graph-node-btn {
  flex: 1 1 auto;
  text-align: left;
  font: inherit;
  font-size: 0.86rem;
  padding: 0.3rem 0.5rem;
  border: 1px solid var(--tx-border);
  border-radius: 4px;
  background: var(--tx-bg);
  color: var(--tx-fg);
  cursor: pointer;
}
.tx-graph-node-btn:focus-visible, .tx-graph-node-btn[aria-current="true"] {
  border-color: var(--tx-accent);
  background: var(--tx-accent-soft);
  outline: 2px solid var(--tx-accent);
  outline-offset: 1px;
}
.tx-graph-open-link {
  display: inline-block;
  margin-top: 0.5rem;
  margin-right: 0.65rem;
  font-weight: 600;
}
@media (max-width: 860px) {
  .tx-graph-layout {
    grid-template-columns: 1fr;
  }
}
.tx-math-error {
  display: inline-block;
  padding: 0.4rem 0.6rem;
  border: 1px solid var(--tx-error-border);
  background: var(--tx-error-bg);
  color: var(--tx-error-fg);
  border-radius: 4px;
  text-align: left;
  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
  font-size: 0.88rem;
}
.tx-math-error-src {
  display: block;
  margin-top: 0.25rem;
  white-space: pre-wrap;
}
.tx-math-error-loc {
  display: block;
  margin-top: 0.2rem;
  font-size: 0.8rem;
  color: var(--tx-muted);
}
pre {
  padding: 0.85rem 1rem;
  background: var(--tx-surface);
  border: 1px solid var(--tx-border);
  border-radius: 4px;
  overflow-x: auto;
}
pre.tx-output {
  background: var(--tx-code-bg);
  border-left: 3px solid var(--tx-border);
}
pre.tx-output-stderr {
  background: var(--tx-error-bg);
  color: var(--tx-error-fg);
  border-color: var(--tx-error-border);
}
code {
  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
  font-size: 0.92em;
}
blockquote {
  margin: 1rem 0;
  padding: 0.2rem 1rem;
  border-left: 3px solid var(--tx-border);
  color: var(--tx-muted);
}
table.tx-table {
  width: 100%;
  border-collapse: collapse;
  margin: 1.25rem 0;
  border-top: 2px solid var(--tx-fg);
  border-bottom: 2px solid var(--tx-fg);
  border-left: none;
  border-right: none;
}
table.tx-table caption {
  caption-side: top;
  text-align: center;
  font-weight: 600;
  margin-bottom: 0.45rem;
}
table.tx-table th, table.tx-table td {
  padding: 0.45rem 0.7rem;
  border-left: none;
  border-right: none;
  border-top: none;
  border-bottom: none;
}
table.tx-table thead th {
  border-bottom: 1px solid var(--tx-fg);
}
.tx-align-left { text-align: left; }
.tx-align-center { text-align: center; }
.tx-align-right { text-align: right; }
.tx-figure, .tx-figure-group {
  margin: 1.4rem auto;
  text-align: center;
}
.tx-figure-align-left { margin-left: 0; margin-right: auto; text-align: left; }
.tx-figure-align-center { margin-left: auto; margin-right: auto; text-align: center; }
.tx-figure-align-right { margin-left: auto; margin-right: 0; text-align: right; }
.tx-figure img, .tx-subfig img {
  max-width: 100%;
  height: auto;
  display: block;
  margin: 0 auto;
}
.tx-inline-img {
  max-height: 1.8em;
  vertical-align: middle;
}
.tx-figure figcaption, .tx-subfig figcaption, .tx-figure-group-caption {
  margin-top: 0.45rem;
  font-size: 0.92rem;
  color: var(--tx-muted);
}
.tx-table-label, .tx-fig-label {
  font-weight: 700;
  color: var(--tx-fg);
  margin-right: 0.35rem;
}
.tx-figure-group-grid {
  display: grid;
  align-items: start;
}
.tx-subfig {
  margin: 0;
  text-align: center;
}
@media (max-width: 720px) {
  .tx-figure-group-grid {
    grid-template-columns: 1fr !important;
    grid-template-areas: none !important;
  }
  .tx-figure-group-grid > .tx-subfig {
    grid-area: auto !important;
  }
}
.tx-bibliography {
  margin-top: 2rem;
  padding-top: 1rem;
  border-top: 1px solid var(--tx-border);
}
.tx-bib-list {
  padding-left: 1.5rem;
}
.tx-bib-list li {
  margin-bottom: 0.5rem;
}
.tx-footnote {
  margin-top: 1.5rem;
  padding-top: 0.5rem;
  border-top: 1px solid var(--tx-border);
  font-size: 0.92rem;
}
"#;

const TEXEL_JS: &str = r#"(function () {
  function showMathError(el, message, tex) {
    el.textContent = '';
    el.classList.add('tx-math-error');
    var msg = document.createElement('span');
    msg.className = 'tx-math-error-msg';
    msg.textContent = 'TeX render error: ' + message;
    var src = document.createElement('code');
    src.className = 'tx-math-error-src';
    src.textContent = tex;
    var loc = document.createElement('span');
    loc.className = 'tx-math-error-loc';
    loc.textContent = (el.dataset.source || '') + ' [' + (el.dataset.span || '') + ']';
    el.appendChild(msg);
    el.appendChild(src);
    el.appendChild(loc);
  }

  function loadScript(src) {
    return new Promise(function (resolve, reject) {
      var s = document.createElement('script');
      s.src = src;
      s.onload = resolve;
      s.onerror = function () { reject(new Error('Failed to load ' + src)); };
      document.head.appendChild(s);
    });
  }

  function renderKatex(nodes, strict, rawMacros) {
    var baseMacros = Object.create(null);
    Object.keys(rawMacros).forEach(function (key) {
      baseMacros['\\' + key] = rawMacros[key];
    });
    var errorCount = 0;
    nodes.forEach(function (el) {
      var tex = el.dataset.tex || '';
      var displayMode = el.dataset.display === 'true';
      if (typeof window.katex === 'undefined') {
        errorCount += 1;
        showMathError(el, 'Local KaTeX runtime failed to load', tex);
        return;
      }
      var macros = Object.assign({}, baseMacros);
      try {
        window.katex.render(tex, el, {
          displayMode: displayMode,
          trust: false,
          strict: strict ? 'error' : 'ignore',
          maxExpand: 1000,
          throwOnError: true,
          macros: macros,
        });
      } catch (err) {
        errorCount += 1;
        showMathError(el, err && err.message ? err.message : String(err), tex);
      }
    });
    return errorCount;
  }

  async function renderMathJax(nodes, rawMacros) {
    var rootPrefix = document.body.dataset.rootPrefix || '..';
    var mjMacros = {};
    Object.keys(rawMacros).forEach(function (key) {
      mjMacros[key] = rawMacros[key];
    });
    window.MathJax = {
      loader: {
        load: ['input/tex-base', '[tex]/ams', '[tex]/newcommand', '[tex]/configmacros', 'output/svg'],
        paths: {
          mathjax: rootPrefix + '/assets/mathjax',
          'mathjax-newcm': rootPrefix + '/assets/mathjax/newcm',
        },
      },
      tex: {
        packages: ['base', 'ams', 'newcommand', 'configmacros'],
        tags: 'none',
        macros: mjMacros,
      },
      startup: { typeset: false },
    };
    var errorCount = 0;
    try {
      await loadScript(rootPrefix + '/assets/mathjax/startup.js');
      await window.MathJax.startup.promise;
    } catch (err) {
      nodes.forEach(function (el) {
        errorCount += 1;
        showMathError(el, err && err.message ? err.message : String(err), el.dataset.tex || '');
      });
      return errorCount;
    }
    for (var i = 0; i < nodes.length; i += 1) {
      var el = nodes[i];
      var tex = el.dataset.tex || '';
      var displayMode = el.dataset.display === 'true';
      try {
        var rendered = await window.MathJax.tex2svgPromise(tex, { display: displayMode });
        if (rendered.querySelector('[data-mml-node="merror"]')) {
          errorCount += 1;
          showMathError(el, 'MathJax TeX error', tex);
        } else {
          el.textContent = '';
          el.appendChild(rendered);
        }
      } catch (err) {
        errorCount += 1;
        showMathError(el, err && err.message ? err.message : String(err), tex);
      }
    }
    return errorCount;
  }

  function resolveHrefFromRoot(rootHref) {
    var prefix = document.body.dataset.rootPrefix || '.';
    if (!rootHref) return '#';
    if (prefix === '.') return rootHref;
    return prefix + '/' + rootHref;
  }

  function initHoverPreviews(searchById) {
    var links = Array.prototype.slice.call(document.querySelectorAll('a.tx-ref, a.tx-cite'));
    if (links.length === 0) return;
    var card = null;
    var timer = null;

    function hideCard() {
      if (timer) {
        clearTimeout(timer);
        timer = null;
      }
      if (card && card.parentNode) {
        card.parentNode.removeChild(card);
      }
      card = null;
    }

    function showCard(el, item) {
      hideCard();
      card = document.createElement('div');
      card.className = 'tx-hover-card';
      card.setAttribute('role', 'tooltip');
      card.dataset.previewId = item.id;

      var header = document.createElement('div');
      header.className = 'tx-hover-card-header';
      var titleParts = [];
      if (item.kind_label) titleParts.push(item.kind_label);
      if (item.number) titleParts.push(item.number);
      if (item.title) titleParts.push(item.title);
      header.textContent = titleParts.join(' ') || item.id;

      var idSpan = document.createElement('span');
      idSpan.className = 'tx-hover-card-id';
      idSpan.textContent = '#' + item.id;
      header.appendChild(idSpan);

      var body = document.createElement('div');
      body.className = 'tx-hover-card-body';
      body.textContent = item.preview || '';

      card.appendChild(header);
      if (item.preview) card.appendChild(body);
      document.body.appendChild(card);

      var rect = el.getBoundingClientRect();
      var top = Math.min(window.innerHeight - card.offsetHeight - 12, rect.bottom + 8);
      if (top < 8) top = Math.max(8, rect.top - card.offsetHeight - 8);
      var left = Math.min(window.innerWidth - card.offsetWidth - 12, Math.max(8, rect.left));
      card.style.top = top + 'px';
      card.style.left = left + 'px';
    }

    links.forEach(function (el) {
      var targetId = el.classList.contains('tx-cite')
        ? ('bib:' + (el.dataset.bibKey || ''))
        : (el.dataset.target || '');
      var item = searchById[targetId];
      if (!item) return;

      function schedule() {
        if (timer) clearTimeout(timer);
        timer = setTimeout(function () { showCard(el, item); }, 250);
      }
      el.addEventListener('mouseenter', schedule);
      el.addEventListener('focusin', schedule);
      el.addEventListener('mouseleave', hideCard);
      el.addEventListener('focusout', hideCard);
    });
    window.addEventListener('scroll', hideCard, { passive: true });
    document.addEventListener('keydown', function (ev) {
      if (ev.key === 'Escape') hideCard();
    });
  }

  function initOfflineSearch(items) {
    var triggers = Array.prototype.slice.call(document.querySelectorAll('.tx-search-trigger'));
    if (triggers.length === 0 || !Array.isArray(items)) return;

    var zh = (document.documentElement.lang || '').toLowerCase().indexOf('zh') === 0;
    var backdrop = document.createElement('div');
    backdrop.className = 'tx-search-backdrop';
    backdrop.hidden = true;

    var dialog = document.createElement('div');
    dialog.className = 'tx-search-dialog';
    dialog.setAttribute('role', 'dialog');
    dialog.setAttribute('aria-modal', 'true');
    dialog.setAttribute('aria-label', zh ? '对象搜索' : 'Object Search');

    var controls = document.createElement('div');
    controls.className = 'tx-search-controls';

    var input = document.createElement('input');
    input.type = 'search';
    input.className = 'tx-search-input';
    input.placeholder = zh ? '按 ID、标题、编号或正文搜索…' : 'Search by ID, title, number, or text...';

    var kindSelect = document.createElement('select');
    kindSelect.className = 'tx-search-kind';
    kindSelect.setAttribute('aria-label', zh ? '按类型筛选' : 'Filter by kind');
    var allOpt = document.createElement('option');
    allOpt.value = 'all';
    allOpt.textContent = zh ? '全部类型' : 'All kinds';
    kindSelect.appendChild(allOpt);
    var seenKinds = Object.create(null);
    items.forEach(function (it) {
      if (!seenKinds[it.kind]) {
        seenKinds[it.kind] = it.kind_label || it.kind;
      }
    });
    Object.keys(seenKinds).sort().forEach(function (k) {
      var opt = document.createElement('option');
      opt.value = k;
      opt.textContent = seenKinds[k] + ' (' + k + ')';
      kindSelect.appendChild(opt);
    });

    var closeBtn = document.createElement('button');
    closeBtn.type = 'button';
    closeBtn.className = 'tx-search-close';
    closeBtn.textContent = zh ? '关闭' : 'Close';

    controls.appendChild(input);
    controls.appendChild(kindSelect);
    controls.appendChild(closeBtn);

    var status = document.createElement('div');
    status.className = 'tx-search-status';

    var results = document.createElement('ul');
    results.className = 'tx-search-results';

    dialog.appendChild(controls);
    dialog.appendChild(status);
    dialog.appendChild(results);
    backdrop.appendChild(dialog);
    document.body.appendChild(backdrop);

    var lastFocused = null;

    function renderResults() {
      var q = input.value.trim().toLowerCase();
      var kind = kindSelect.value;
      var matched = [];
      for (var i = 0; i < items.length; i += 1) {
        var it = items[i];
        if (kind !== 'all' && it.kind !== kind) continue;
        if (!q) {
          matched.push({ score: 3, item: it });
          continue;
        }
        var idLow = (it.id || '').toLowerCase();
        var titleLow = (it.title || '').toLowerCase();
        var numLow = (it.number || '').toLowerCase();
        var textLow = (it.text || '').toLowerCase();
        var labelLow = (it.kind_label || '').toLowerCase();
        var score = 0;
        if (idLow === q || numLow === q) score = 100;
        else if (idLow.indexOf(q) !== -1) score = 80;
        else if (titleLow.indexOf(q) !== -1) score = 70;
        else if (numLow.indexOf(q) !== -1 || labelLow.indexOf(q) !== -1) score = 50;
        else if (textLow.indexOf(q) !== -1) score = 30;
        if (score > 0) matched.push({ score: score, item: it });
      }
      matched.sort(function (a, b) {
        if (b.score !== a.score) return b.score - a.score;
        return a.item.id < b.item.id ? -1 : a.item.id > b.item.id ? 1 : 0;
      });
      status.textContent = zh
        ? ('匹配 ' + matched.length + ' 项' + (matched.length > 80 ? '（显示前 80 项）' : ''))
        : (matched.length + ' matches' + (matched.length > 80 ? ' (showing first 80)' : ''));

      results.textContent = '';
      var limit = Math.min(80, matched.length);
      for (var j = 0; j < limit; j += 1) {
        var entry = matched[j].item;
        var li = document.createElement('li');
        var a = document.createElement('a');
        a.href = resolveHrefFromRoot(entry.href);
        a.dataset.searchId = entry.id;

        var head = document.createElement('div');
        head.className = 'tx-search-item-head';
        var parts = [entry.kind_label || entry.kind];
        if (entry.number) parts.push(entry.number);
        if (entry.title) parts.push(entry.title);
        head.textContent = parts.join(' ') + ' [' + entry.id + ']';

        a.appendChild(head);
        if (entry.preview) {
          var prev = document.createElement('div');
          prev.className = 'tx-search-item-preview';
          prev.textContent = entry.preview;
          a.appendChild(prev);
        }
        li.appendChild(a);
        results.appendChild(li);
      }
    }

    function openSearch() {
      lastFocused = document.activeElement;
      backdrop.hidden = false;
      renderResults();
      input.focus();
    }

    function closeSearch() {
      backdrop.hidden = true;
      if (lastFocused && typeof lastFocused.focus === 'function') {
        lastFocused.focus();
      }
    }

    triggers.forEach(function (btn) {
      btn.addEventListener('click', openSearch);
    });
    closeBtn.addEventListener('click', closeSearch);
    backdrop.addEventListener('click', function (ev) {
      if (ev.target === backdrop) closeSearch();
    });
    input.addEventListener('input', renderResults);
    kindSelect.addEventListener('change', renderResults);
    document.addEventListener('keydown', function (ev) {
      if (ev.key === 'Escape' && !backdrop.hidden) {
        closeSearch();
        return;
      }
      var tag = (document.activeElement && document.activeElement.tagName || '').toLowerCase();
      var inField = tag === 'input' || tag === 'textarea' || tag === 'select';
      if ((ev.key === 'k' || ev.key === 'K') && (ev.ctrlKey || ev.metaKey)) {
        ev.preventDefault();
        openSearch();
      } else if (ev.key === '/' && !inField && backdrop.hidden) {
        ev.preventDefault();
        openSearch();
      }
    });
  }

  async function renderAll() {
    var body = document.body;
    var searchData = window.TEXEL_SEARCH && Array.isArray(window.TEXEL_SEARCH.items)
      ? window.TEXEL_SEARCH.items
      : [];
    var searchById = Object.create(null);
    searchData.forEach(function (it) { searchById[it.id] = it; });

    initHoverPreviews(searchById);
    initOfflineSearch(searchData);

    var renderer = body.dataset.mathRenderer || 'mathjax';
    var strict = body.dataset.mathStrict !== 'false';
    var rawMacros = {};
    try {
      rawMacros = JSON.parse(body.dataset.mathMacros || '{}');
    } catch (_err) {
      rawMacros = {};
    }
    var nodes = Array.prototype.slice.call(document.querySelectorAll('.tx-math'));
    var errorCount = 0;
    if (nodes.length > 0) {
      if (renderer === 'katex') {
        errorCount = renderKatex(nodes, strict, rawMacros);
      } else {
        errorCount = await renderMathJax(nodes, rawMacros);
      }
    }
    body.dataset.mathErrors = String(errorCount);
    body.dataset.mathReady = 'true';
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', function () { void renderAll(); }, { once: true });
  } else {
    void renderAll();
  }
})();
"#;

const GRAPH_JS: &str = r#"(function () {
  function initGraph() {
    var canvas = document.getElementById('tx-graph-canvas');
    var graph = window.TEXEL_GRAPH;
    if (!canvas || !graph || typeof window.cytoscape !== 'function') {
      return;
    }

    var zh = (document.documentElement.lang || '').toLowerCase().indexOf('zh') === 0;
    var searchItems = window.TEXEL_SEARCH && Array.isArray(window.TEXEL_SEARCH.items)
      ? window.TEXEL_SEARCH.items
      : [];
    var searchById = Object.create(null);
    searchItems.forEach(function (it) { searchById[it.id] = it; });

    var nodesById = Object.create(null);
    graph.nodes.forEach(function (n) { nodesById[n.id] = n; });

    var modeEl = document.getElementById('tx-graph-mode');
    var focusEl = document.getElementById('tx-graph-focus');
    var depthEl = document.getElementById('tx-graph-depth');
    var kindEl = document.getElementById('tx-graph-kind');
    var relEl = document.getElementById('tx-graph-relation');
    var partEl = document.getElementById('tx-graph-part');
    var searchEl = document.getElementById('tx-graph-search');
    var containsEl = document.getElementById('tx-graph-contains');
    var statusEl = document.getElementById('tx-graph-status');
    var previewEl = document.getElementById('tx-graph-preview');
    var listEl = document.getElementById('tx-graph-list');

    var maxLocal = Math.max(1, Number(graph.max_local_nodes) || 300);

    // Populate focus, kind, relation, and part selectors from compiler graph JSON.
    var kinds = Object.create(null);
    var rels = Object.create(null);
    var parts = [];
    graph.nodes.forEach(function (n) {
      kinds[n.kind] = true;
      if (n.kind === 'part') parts.push(n);
      var opt = document.createElement('option');
      opt.value = n.id;
      opt.textContent = (n.number ? n.number + ' ' : '') + (n.title || n.id) + ' [' + n.id + ']';
      focusEl.appendChild(opt);
    });
    graph.edges.forEach(function (e) {
      if (e.kind !== 'contains') rels[e.kind] = true;
    });
    Object.keys(kinds).sort().forEach(function (k) {
      var opt = document.createElement('option');
      opt.value = k;
      opt.textContent = k;
      kindEl.appendChild(opt);
    });
    Object.keys(rels).sort().forEach(function (r) {
      var opt = document.createElement('option');
      opt.value = r;
      opt.textContent = r;
      relEl.appendChild(opt);
    });
    parts.forEach(function (p) {
      var opt = document.createElement('option');
      opt.value = p.id;
      opt.textContent = (p.number ? p.number + ' ' : '') + (p.title || p.id);
      partEl.appendChild(opt);
    });

    var urlParams = new URLSearchParams(window.location.search);
    var paramFocus = urlParams.get('focus');
    var defaultFocus = paramFocus && nodesById[paramFocus]
      ? paramFocus
      : (graph.nodes.find(function (n) {
          return n.kind !== 'part' && n.kind !== 'chapter' && n.kind !== 'section';
        }) || graph.nodes[0] || { id: '' }).id;
    focusEl.value = defaultFocus;

    var selectedId = defaultFocus;

    function computeSubgraph() {
      var mode = modeEl.value;
      var focus = focusEl.value || defaultFocus;
      var depth = Math.min(3, Math.max(1, Number(depthEl.value) || 2));
      var kindFilter = kindEl.value;
      var relFilter = relEl.value;
      var partFilter = partEl.value;
      var q = (searchEl.value || '').trim().toLowerCase();
      var includeContains = !!containsEl.checked;

      function edgeAllowed(e) {
        if (!includeContains && e.kind === 'contains') return false;
        if (relFilter !== 'all' && e.kind !== relFilter) return false;
        return true;
      }

      var candidateIds = null;
      var truncated = false;

      if (mode === 'local' && focus && nodesById[focus]) {
        var adj = Object.create(null);
        graph.edges.forEach(function (e) {
          if (!edgeAllowed(e)) return;
          if (!adj[e.from]) adj[e.from] = [];
          if (!adj[e.to]) adj[e.to] = [];
          adj[e.from].push(e.to);
          adj[e.to].push(e.from);
        });
        Object.keys(adj).forEach(function (k) { adj[k].sort(); });

        var visited = Object.create(null);
        var visitedCount = 1;
        visited[focus] = true;
        var queue = [{ id: focus, d: 0 }];
        var head = 0;
        while (head < queue.length) {
          var cur = queue[head++];
          if (cur.d >= depth) continue;
          var peers = adj[cur.id] || [];
          for (var i = 0; i < peers.length; i += 1) {
            var p = peers[i];
            if (visited[p]) continue;
            if (visitedCount >= maxLocal) {
              truncated = true;
              continue;
            }
            visited[p] = true;
            visitedCount += 1;
            queue.push({ id: p, d: cur.d + 1 });
          }
        }
        candidateIds = visited;
      }

      var visibleNodes = graph.nodes.filter(function (n) {
        if (candidateIds && !candidateIds[n.id]) return false;
        if (kindFilter !== 'all' && n.kind !== kindFilter) return false;
        if (partFilter !== 'all' && n.part !== partFilter && n.id !== partFilter) return false;
        if (q) {
          var hay = ((n.id || '') + ' ' + (n.title || '') + ' ' + (n.number || '')).toLowerCase();
          if (hay.indexOf(q) === -1) return false;
        }
        return true;
      });

      var visibleSet = Object.create(null);
      visibleNodes.forEach(function (n) { visibleSet[n.id] = true; });

      var visibleEdges = graph.edges.filter(function (e) {
        return edgeAllowed(e) && visibleSet[e.from] && visibleSet[e.to];
      });

      return {
        mode: mode,
        nodes: visibleNodes,
        edges: visibleEdges,
        truncated: truncated,
      };
    }

    function themeColor(name) {
      return getComputedStyle(document.documentElement).getPropertyValue(name).trim();
    }
    function graphStyle() {
      return [
        {
          selector: 'node',
          style: {
            'label': 'data(label)',
            'background-color': themeColor('--tx-g-node'),
            'color': themeColor('--tx-fg'),
            'font-size': 11,
            'text-valign': 'bottom',
            'text-margin-y': 4,
            'width': 26,
            'height': 26,
          },
        },
        {
          selector: 'node[kind = "definition"]',
          style: { 'background-color': themeColor('--tx-g-def') },
        },
        {
          selector: 'node[kind = "bibliography"]',
          style: { 'background-color': themeColor('--tx-g-bib'), 'shape': 'round-rectangle' },
        },
        {
          selector: 'node[kind = "section"], node[kind = "chapter"], node[kind = "part"]',
          style: { 'background-color': themeColor('--tx-g-struct') },
        },
        {
          selector: 'node.tx-cluster',
          style: {
            'background-color': themeColor('--tx-g-cluster-bg'),
            'border-color': themeColor('--tx-g-cluster-border'),
            'border-width': 1,
            'text-valign': 'top',
            'font-weight': 'bold',
            'padding': 14,
          },
        },
        {
          selector: 'node:selected',
          style: {
            'border-width': 3,
            'border-color': themeColor('--tx-g-sel'),
          },
        },
        {
          selector: 'edge',
          style: {
            'width': 1.8,
            'line-color': themeColor('--tx-g-edge'),
            'target-arrow-color': themeColor('--tx-g-edge'),
            'target-arrow-shape': 'triangle',
            'curve-style': 'bezier',
            'label': 'data(kind)',
            'font-size': 9,
            'color': themeColor('--tx-g-edge-label'),
          },
        },
        {
          selector: 'edge[kind = "depends_on"]',
          style: {
            'line-color': themeColor('--tx-g-dep'),
            'target-arrow-color': themeColor('--tx-g-dep'),
            'width': 2.4,
          },
        },
        {
          selector: 'edge[kind = "proves"]',
          style: {
            'line-color': themeColor('--tx-g-proof'),
            'target-arrow-color': themeColor('--tx-g-proof'),
          },
        },
        {
          selector: 'edge[kind = "related_to"]',
          style: {
            'target-arrow-shape': 'none',
            'line-style': 'dashed',
          },
        },
        { selector: 'node.tx-faded', style: { 'opacity': 0.15 } },
        { selector: 'edge.tx-faded', style: { 'opacity': 0.08 } },
      ];
    }
    var cy = window.cytoscape({
      container: canvas,
      elements: [],
      style: graphStyle(),
      wheelSensitivity: 0.3,
    });
    window.texelCy = cy;
    document.addEventListener('tx-theme-change', function () {
      cy.style(graphStyle());
    });
    cy.on('mouseover', 'node', function (evt) {
      cy.elements().not(evt.target.closedNeighborhood()).addClass('tx-faded');
    });
    cy.on('mouseout', 'node', function () {
      cy.elements().removeClass('tx-faded');
    });
    cy.on('dbltap', 'node', function (evt) {
      var n = nodesById[evt.target.id()];
      if (n && n.href) window.location.href = n.href;
    });

    function renderPreview(id) {
      selectedId = id;
      var node = nodesById[id];
      previewEl.textContent = '';

      var heading = document.createElement('h2');
      heading.textContent = zh ? '节点预览' : 'Node Preview';
      previewEl.appendChild(heading);

      if (!node) {
        var empty = document.createElement('p');
        empty.textContent = zh ? '点击画布节点或右侧列表项以查看详情。' : 'Select a node to inspect details.';
        previewEl.appendChild(empty);
        return;
      }

      var searchItem = searchById[id];
      var titleEl = document.createElement('div');
      titleEl.id = 'tx-graph-selected-title';
      titleEl.style.fontWeight = '700';
      var parts = [];
      if (searchItem && searchItem.kind_label) parts.push(searchItem.kind_label);
      else parts.push(node.kind);
      if (node.number) parts.push(node.number);
      if (node.title) parts.push(node.title);
      titleEl.textContent = parts.join(' ');
      previewEl.appendChild(titleEl);

      var idEl = document.createElement('div');
      idEl.id = 'tx-graph-selected-id';
      idEl.className = 'tx-backlink-loc';
      idEl.textContent = node.id;
      previewEl.appendChild(idEl);

      if (searchItem && searchItem.preview) {
        var p = document.createElement('p');
        p.className = 'tx-backlink-snippet';
        p.textContent = searchItem.preview;
        previewEl.appendChild(p);
      }

      var incoming = graph.edges.filter(function (e) {
        if (e.kind === 'contains' || e.from === e.to) return false;
        return e.to === id || (e.kind === 'related_to' && e.from === id);
      });
      var outgoing = graph.edges.filter(function (e) {
        if (e.kind === 'contains' || e.from === e.to) return false;
        return e.from === id;
      });
      var relInfo = document.createElement('div');
      relInfo.className = 'tx-backlink-loc';
      relInfo.textContent = zh
        ? ('出边：' + outgoing.length + ' · 反链：' + incoming.length)
        : ('Outgoing: ' + outgoing.length + ' · Backlinks: ' + incoming.length);
      previewEl.appendChild(relInfo);

      var openLink = document.createElement('a');
      openLink.id = 'tx-graph-open';
      openLink.className = 'tx-graph-open-link';
      openLink.href = node.href;
      openLink.textContent = zh ? '打开原段落' : 'Open source paragraph';
      previewEl.appendChild(openLink);

      var focusBtn = document.createElement('button');
      focusBtn.type = 'button';
      focusBtn.id = 'tx-graph-set-focus';
      focusBtn.textContent = zh ? '设为局部中心' : 'Center local graph';
      focusBtn.addEventListener('click', function () {
        modeEl.value = 'local';
        focusEl.value = node.id;
        refresh();
      });
      previewEl.appendChild(focusBtn);

      // Update aria-current in keyboard list.
      var btns = listEl.querySelectorAll('.tx-graph-node-btn');
      btns.forEach(function (b) {
        b.setAttribute('aria-current', b.dataset.nodeId === id ? 'true' : 'false');
      });
    }

    function refresh() {
      var sub = computeSubgraph();
      var elements = [];
      var clusterIds = Object.create(null);

      if (sub.mode === 'global') {
        // Cluster non-structural nodes under Part -> Chapter compound nodes.
        sub.nodes.forEach(function (n) {
          if (n.kind !== 'part' && n.kind !== 'chapter') {
            if (n.part && nodesById[n.part] && !clusterIds['cluster:' + n.part]) {
              clusterIds['cluster:' + n.part] = true;
              var pn = nodesById[n.part];
              elements.push({
                data: { id: 'cluster:' + pn.id, label: pn.title || pn.id, kind: 'cluster' },
                classes: 'tx-cluster',
              });
            }
            if (n.chapter && nodesById[n.chapter] && !clusterIds['cluster:' + n.chapter]) {
              clusterIds['cluster:' + n.chapter] = true;
              var cn = nodesById[n.chapter];
              elements.push({
                data: {
                  id: 'cluster:' + cn.id,
                  label: cn.title || cn.id,
                  kind: 'cluster',
                  parent: n.part && clusterIds['cluster:' + n.part] ? ('cluster:' + n.part) : undefined,
                },
                classes: 'tx-cluster',
              });
            }
          }
        });
      }

      sub.nodes.forEach(function (n) {
        var parentCluster = undefined;
        if (sub.mode === 'global' && n.kind !== 'part' && n.kind !== 'chapter') {
          if (n.chapter && clusterIds['cluster:' + n.chapter]) parentCluster = 'cluster:' + n.chapter;
          else if (n.part && clusterIds['cluster:' + n.part]) parentCluster = 'cluster:' + n.part;
        }
        elements.push({
          data: {
            id: n.id,
            label: n.title ? (n.title + ' (' + n.id + ')') : n.id,
            kind: n.kind,
            href: n.href,
            parent: parentCluster,
          },
        });
      });

      sub.edges.forEach(function (e, idx) {
        elements.push({
          data: {
            id: 'e-' + idx + '-' + e.from + '-' + e.to + '-' + e.kind,
            source: e.from,
            target: e.to,
            kind: e.kind,
            count: e.count,
          },
        });
      });

      cy.elements().remove();
      cy.add(elements);
      cy.layout({
        name: 'cose',
        randomize: true,
        idealEdgeLength: 90,
        nodeRepulsion: 9000,
        nodeDimensionsIncludeLabels: true,
        padding: 28,
        animate: false,
      }).run();

      statusEl.dataset.truncated = sub.truncated ? 'true' : 'false';
      statusEl.dataset.nodeCount = String(sub.nodes.length);
      statusEl.dataset.edgeCount = String(sub.edges.length);
      statusEl.textContent = zh
        ? ('显示 ' + sub.nodes.length + ' 个节点、' + sub.edges.length + ' 条边' +
            (sub.truncated ? '（已按 max_local_nodes=' + maxLocal + ' 截断）' : ''))
        : ('Showing ' + sub.nodes.length + ' nodes, ' + sub.edges.length + ' edges' +
            (sub.truncated ? ' (truncated at max_local_nodes=' + maxLocal + ')' : ''));

      // Populate keyboard-accessible alternative node list.
      listEl.textContent = '';
      sub.nodes.forEach(function (n) {
        var li = document.createElement('li');
        var btn = document.createElement('button');
        btn.type = 'button';
        btn.className = 'tx-graph-node-btn';
        btn.dataset.nodeId = n.id;
        btn.textContent = (n.number ? n.number + ' ' : '') + (n.title || n.id) + ' [' + n.kind + ']';
        btn.addEventListener('click', function () {
          cy.nodes().unselect();
          var target = cy.getElementById(n.id);
          if (target && target.length > 0) target.select();
          renderPreview(n.id);
        });
        var link = document.createElement('a');
        link.href = n.href;
        link.textContent = zh ? '跳转' : 'Open';
        link.setAttribute('aria-label', (zh ? '打开 ' : 'Open ') + n.id);
        li.appendChild(btn);
        li.appendChild(link);
        listEl.appendChild(li);
      });

      if (selectedId && sub.nodes.some(function (n) { return n.id === selectedId; })) {
        renderPreview(selectedId);
      } else if (sub.nodes.length > 0) {
        renderPreview(sub.nodes[0].id);
      } else {
        renderPreview('');
      }
    }

    cy.on('tap', 'node', function (evt) {
      var id = evt.target.id();
      if (nodesById[id]) {
        renderPreview(id);
      }
    });

    [modeEl, focusEl, depthEl, kindEl, relEl, partEl, containsEl].forEach(function (el) {
      el.addEventListener('change', refresh);
    });
    searchEl.addEventListener('input', refresh);

    document.getElementById('tx-graph-zoom-in').addEventListener('click', function () {
      cy.zoom({ level: cy.zoom() * 1.25, renderedPosition: { x: canvas.clientWidth / 2, y: canvas.clientHeight / 2 } });
    });
    document.getElementById('tx-graph-zoom-out').addEventListener('click', function () {
      cy.zoom({ level: cy.zoom() / 1.25, renderedPosition: { x: canvas.clientWidth / 2, y: canvas.clientHeight / 2 } });
    });
    document.getElementById('tx-graph-fit').addEventListener('click', function () {
      cy.fit(undefined, 28);
    });

    refresh();
    document.body.dataset.graphReady = 'true';
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', initGraph, { once: true });
  } else {
    initGraph();
  }
})();
"#;

const THEME_JS: &str = r#"(function () {
  var KEY = 'texel-theme';
  var root = document.documentElement;
  function stored() {
    try {
      var v = window.localStorage.getItem(KEY);
      return v === 'light' || v === 'dark' ? v : null;
    } catch (e) { return null; }
  }
  var mq = window.matchMedia ? window.matchMedia('(prefers-color-scheme: dark)') : null;
  function system() { return mq && mq.matches ? 'dark' : 'light'; }
  function current() { return root.getAttribute('data-theme') === 'dark' ? 'dark' : 'light'; }
  var zh = /^zh/i.test(root.lang || '');
  function sync() {
    var dark = current() === 'dark';
    var label = dark ? (zh ? '浅色' : 'Light') : (zh ? '深色' : 'Dark');
    var btns = document.querySelectorAll('.tx-theme-toggle');
    for (var i = 0; i < btns.length; i++) {
      btns[i].textContent = label;
      btns[i].setAttribute('aria-pressed', dark ? 'true' : 'false');
      btns[i].setAttribute('aria-label', zh ? '切换主题' : 'Toggle theme');
    }
  }
  function apply(theme, persist) {
    root.setAttribute('data-theme', theme);
    if (persist) {
      try { window.localStorage.setItem(KEY, theme); } catch (e) { /* ignore */ }
    }
    sync();
    document.dispatchEvent(new CustomEvent('tx-theme-change', { detail: { theme: theme } }));
  }
  root.setAttribute('data-theme', stored() || system());
  if (mq && mq.addEventListener) {
    mq.addEventListener('change', function () {
      if (!stored()) apply(system(), false);
    });
  }
  document.addEventListener('DOMContentLoaded', function () {
    sync();
    var btns = document.querySelectorAll('.tx-theme-toggle');
    for (var i = 0; i < btns.length; i++) {
      btns[i].addEventListener('click', function () {
        apply(current() === 'dark' ? 'light' : 'dark', true);
      });
    }
  });
  window.texelTheme = { get: current, set: function (t) { apply(t === 'dark' ? 'dark' : 'light', true); } };
})();
"#;

pub fn static_assets(renderer: &str, include_hayagriva_notice: bool) -> Vec<Artifact> {
    let math_list = if renderer == "katex" {
        KATEX_ASSETS
    } else {
        MATHJAX_ASSETS
    };
    let mut out = Vec::with_capacity(math_list.len() + CYTOSCAPE_ASSETS.len() + 4);
    out.push(Artifact {
        path: "assets/texel.js".into(),
        bytes: TEXEL_JS.as_bytes().to_vec(),
    });
    out.push(Artifact {
        path: "assets/graph.js".into(),
        bytes: GRAPH_JS.as_bytes().to_vec(),
    });
    out.push(Artifact {
        path: "assets/favicon.svg".into(),
        bytes: include_bytes!("../assets/favicon.svg").to_vec(),
    });
    out.push(Artifact {
        path: "assets/theme.js".into(),
        bytes: THEME_JS.as_bytes().to_vec(),
    });
    out.push(Artifact {
        path: "assets/theme.css".into(),
        bytes: THEME_CSS.as_bytes().to_vec(),
    });
    for &(path, bytes) in CYTOSCAPE_ASSETS {
        out.push(Artifact {
            path: path.into(),
            bytes: bytes.to_vec(),
        });
    }
    for &(path, bytes) in math_list {
        out.push(Artifact {
            path: path.into(),
            bytes: bytes.to_vec(),
        });
    }
    if include_hayagriva_notice {
        out.push(Artifact {
            path: "assets/HAYAGRIVA-NOTICE".into(),
            bytes: HAYAGRIVA_NOTICE.to_vec(),
        });
    }
    out
}
