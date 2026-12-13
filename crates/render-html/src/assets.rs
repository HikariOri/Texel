//! Embedded Cytoscape 3.35.1, Hayagriva notice, CSS, and reader JS (KaTeX/MathJax load from pinned CDN).

use crate::themes;
use texel_core::Artifact;

pub const KATEX_CDN_CSS: &str = "https://cdn.jsdelivr.net/npm/katex@0.19.1/dist/katex.min.css";
pub const KATEX_CDN_JS: &str = "https://cdn.jsdelivr.net/npm/katex@0.19.1/dist/katex.min.js";
pub const KATEX_CDN_COPY_TEX_JS: &str =
    "https://cdn.jsdelivr.net/npm/katex@0.19.1/dist/contrib/copy-tex.min.js";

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
  --tx-hl-kw: #cf222e;
  --tx-hl-fn: #8250df;
  --tx-hl-str: #0a3069;
  --tx-hl-cmt: #6e7781;
  --tx-hl-num: #0550ae;
  --tx-hl-const: #0550ae;
  --tx-hl-type: #953800;
  --tx-hl-key: #116329;
  --tx-env-concept: #0f766e;
  --tx-env-concept-bg: rgba(15, 118, 110, 0.06);
  --tx-env-result: #1d4ed8;
  --tx-env-result-bg: rgba(29, 78, 216, 0.055);
  --tx-env-example: #047857;
  --tx-env-example-bg: rgba(4, 120, 87, 0.06);
  --tx-env-algorithm: #7c3aed;
  --tx-env-algorithm-bg: rgba(124, 58, 237, 0.06);
  --tx-env-exercise: #b45309;
  --tx-env-exercise-bg: rgba(180, 83, 9, 0.065);
  --tx-env-alert: #be123c;
  --tx-env-alert-bg: rgba(190, 18, 60, 0.06);
  --tx-rel-depends: #dc2626;
  --tx-rel-depends-bg: rgba(220, 38, 38, 0.1);
  --tx-rel-proves: #059669;
  --tx-rel-proves-bg: rgba(5, 150, 105, 0.1);
  --tx-rel-illustrates: #0f766e;
  --tx-rel-illustrates-bg: rgba(15, 118, 110, 0.1);
  --tx-rel-derives: #7c3aed;
  --tx-rel-derives-bg: rgba(124, 58, 237, 0.1);
  --tx-rel-contradicts: #be123c;
  --tx-rel-contradicts-bg: rgba(190, 18, 60, 0.11);
  --tx-rel-references: #1d4ed8;
  --tx-rel-references-bg: rgba(29, 78, 216, 0.1);
  --tx-rel-related: #475569;
  --tx-rel-related-bg: rgba(71, 85, 105, 0.1);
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
  --tx-hl-kw: #ff7b72;
  --tx-hl-fn: #d2a8ff;
  --tx-hl-str: #a5d6ff;
  --tx-hl-cmt: #8b949e;
  --tx-hl-num: #79c0ff;
  --tx-hl-const: #79c0ff;
  --tx-hl-type: #ffa657;
  --tx-hl-key: #7ee787;
  --tx-env-concept: #2dd4bf;
  --tx-env-concept-bg: rgba(45, 212, 191, 0.09);
  --tx-env-result: #60a5fa;
  --tx-env-result-bg: rgba(96, 165, 250, 0.09);
  --tx-env-example: #34d399;
  --tx-env-example-bg: rgba(52, 211, 153, 0.09);
  --tx-env-algorithm: #a78bfa;
  --tx-env-algorithm-bg: rgba(167, 139, 250, 0.1);
  --tx-env-exercise: #fbbf24;
  --tx-env-exercise-bg: rgba(251, 191, 36, 0.09);
  --tx-env-alert: #fb7185;
  --tx-env-alert-bg: rgba(251, 113, 133, 0.1);
  --tx-rel-depends: #f87171;
  --tx-rel-depends-bg: rgba(248, 113, 113, 0.16);
  --tx-rel-proves: #34d399;
  --tx-rel-proves-bg: rgba(52, 211, 153, 0.16);
  --tx-rel-illustrates: #2dd4bf;
  --tx-rel-illustrates-bg: rgba(45, 212, 191, 0.16);
  --tx-rel-derives: #a78bfa;
  --tx-rel-derives-bg: rgba(167, 139, 250, 0.16);
  --tx-rel-contradicts: #fb7185;
  --tx-rel-contradicts-bg: rgba(251, 113, 133, 0.18);
  --tx-rel-references: #60a5fa;
  --tx-rel-references-bg: rgba(96, 165, 250, 0.16);
  --tx-rel-related: #94a3b8;
  --tx-rel-related-bg: rgba(148, 163, 184, 0.16);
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
    --tx-hl-kw: #ff7b72;
    --tx-hl-fn: #d2a8ff;
    --tx-hl-str: #a5d6ff;
    --tx-hl-cmt: #8b949e;
    --tx-hl-num: #79c0ff;
    --tx-hl-const: #79c0ff;
    --tx-hl-type: #ffa657;
    --tx-hl-key: #7ee787;
    --tx-env-concept: #2dd4bf;
    --tx-env-concept-bg: rgba(45, 212, 191, 0.09);
    --tx-env-result: #60a5fa;
    --tx-env-result-bg: rgba(96, 165, 250, 0.09);
    --tx-env-example: #34d399;
    --tx-env-example-bg: rgba(52, 211, 153, 0.09);
    --tx-env-algorithm: #a78bfa;
    --tx-env-algorithm-bg: rgba(167, 139, 250, 0.1);
    --tx-env-exercise: #fbbf24;
    --tx-env-exercise-bg: rgba(251, 191, 36, 0.09);
    --tx-env-alert: #fb7185;
    --tx-env-alert-bg: rgba(251, 113, 133, 0.1);
    --tx-rel-depends: #f87171;
    --tx-rel-depends-bg: rgba(248, 113, 113, 0.16);
    --tx-rel-proves: #34d399;
    --tx-rel-proves-bg: rgba(52, 211, 153, 0.16);
    --tx-rel-illustrates: #2dd4bf;
    --tx-rel-illustrates-bg: rgba(45, 212, 191, 0.16);
    --tx-rel-derives: #a78bfa;
    --tx-rel-derives-bg: rgba(167, 139, 250, 0.16);
    --tx-rel-contradicts: #fb7185;
    --tx-rel-contradicts-bg: rgba(251, 113, 133, 0.18);
    --tx-rel-references: #60a5fa;
    --tx-rel-references-bg: rgba(96, 165, 250, 0.16);
    --tx-rel-related: #94a3b8;
    --tx-rel-related-bg: rgba(148, 163, 184, 0.16);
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
  border-left: 3px solid var(--tx-env-color, var(--tx-accent));
  background: var(--tx-env-tint, var(--tx-surface));
  border-radius: 0 4px 4px 0;
}
.tx-env[data-env="definition"],
.tx-env[data-env="axiom"],
.tx-env[data-env="notation"],
.tx-env[data-env="assumption"] {
  --tx-env-color: var(--tx-env-concept);
  --tx-env-tint: var(--tx-env-concept-bg);
}
.tx-env[data-env="theorem"],
.tx-env[data-env="lemma"],
.tx-env[data-env="corollary"],
.tx-env[data-env="proposition"],
.tx-env[data-env="property"],
.tx-env[data-env="identity"] {
  --tx-env-color: var(--tx-env-result);
  --tx-env-tint: var(--tx-env-result-bg);
}
.tx-env[data-env="example"],
.tx-env[data-env="technique"] {
  --tx-env-color: var(--tx-env-example);
  --tx-env-tint: var(--tx-env-example-bg);
}
.tx-env[data-env="algorithm"] {
  --tx-env-color: var(--tx-env-algorithm);
  --tx-env-tint: var(--tx-env-algorithm-bg);
}
.tx-env[data-env="exercise"] {
  --tx-env-color: var(--tx-env-exercise);
  --tx-env-tint: var(--tx-env-exercise-bg);
}
.tx-env[data-env="conjecture"],
.tx-env[data-env="counterexample"] {
  --tx-env-color: var(--tx-env-alert);
  --tx-env-tint: var(--tx-env-alert-bg);
}
.tx-env-proof, .tx-env-solution, .tx-env-remark,
.tx-env[data-env="proof"],
.tx-env[data-env="solution"],
.tx-env[data-env="remark"] {
  --tx-env-color: var(--tx-muted);
  --tx-env-tint: transparent;
}
.tx-env-header {
  font-weight: 700;
  margin-bottom: 0.35rem;
}
.tx-env-header .tx-env-kind,
.tx-env-header .tx-env-num {
  color: var(--tx-env-color, var(--tx-accent));
}
.tx-env-header .tx-env-num {
  margin-left: 0.3rem;
}
.tx-env-title {
  margin-left: 0.55rem;
  font-weight: 600;
  color: var(--tx-fg);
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
.tx-home .tx-logo { height: 2rem; vertical-align: middle; margin-right: .8rem; }
.tx-home .tx-banner, .tx-cover { max-width: 100%; max-height: 20rem; }
.tx-home .tx-entry img { max-width: 100%; max-height: 10rem; display: block; }
.tx-subtitle { font-size: 1.15rem; margin: .25rem 0; }
.tx-meta, .tx-description { color: var(--tx-muted); margin: .25rem 0; }
.tx-tags { list-style: none; padding: 0; margin: .4rem 0; display: flex; flex-wrap: wrap; gap: .4rem; }
.tx-tags li { font-size: .85rem; padding: .05rem .55rem; border: 1px solid var(--tx-chip-border); border-radius: 999px; background: var(--tx-badge-bg); color: var(--tx-badge-fg); }
.tx-profile { display: flex; gap: 1rem; align-items: flex-start; margin: 1.5rem 0; padding: 1rem; border: 1px solid var(--tx-border); border-radius: 8px; background: var(--tx-surface); }
.tx-profile p { margin: .2rem 0; }
.tx-profile-name { font-weight: 600; }
.tx-avatar { width: 4.5rem; height: 4.5rem; border-radius: 50%; object-fit: cover; flex: none; }
.tx-links { list-style: none; padding: 0; margin: .5rem 0 0; display: flex; flex-wrap: wrap; gap: .4rem 1rem; }
.tx-footer { max-width: var(--tx-page-width, 52rem); margin: 3rem auto 1.5rem; padding: 1rem 1.5rem 0; border-top: 1px solid var(--tx-border); color: var(--tx-muted); font-size: .9rem; text-align: center; }
.tx-ref.tx-unavailable { border-bottom-style: dashed; cursor: help; }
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
.tx-backlink-group {
  margin-top: 0.85rem;
}
.tx-backlink-group:first-of-type {
  margin-top: 0.25rem;
}
.tx-backlink-group-head {
  display: flex;
  flex-wrap: wrap;
  align-items: baseline;
  justify-content: space-between;
  gap: 0.5rem;
  margin-bottom: 0.45rem;
  padding-bottom: 0.25rem;
  border-bottom: 1px dashed var(--tx-border);
}
.tx-backlink-target-link {
  font-weight: 700;
  font-size: 0.94rem;
  color: var(--tx-fg);
  text-decoration: none;
}
a.tx-backlink-target-link:hover {
  color: var(--tx-accent);
  text-decoration: underline;
}
.tx-backlink-count {
  font-size: 0.78rem;
  color: var(--tx-muted);
}
.tx-backlinks-local {
  margin-top: 1rem;
  padding-top: 0.75rem;
  border-top: 1px solid var(--tx-border);
}
.tx-backlinks-local > summary {
  cursor: pointer;
  font-size: 0.88rem;
  font-weight: 600;
  color: var(--tx-muted);
  user-select: none;
}
.tx-backlinks-local > summary:hover {
  color: var(--tx-fg);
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
  padding: 0.08rem 0.5rem;
  border-radius: 999px;
  font-size: 0.76rem;
  font-weight: 600;
  background: var(--tx-badge-bg, var(--tx-accent-soft));
  color: var(--tx-badge-fg, var(--tx-accent));
  border: 1px solid var(--tx-badge-fg, var(--tx-chip-border));
}
.tx-rel-depends_on {
  --tx-badge-fg: var(--tx-rel-depends);
  --tx-badge-bg: var(--tx-rel-depends-bg);
}
.tx-rel-proves {
  --tx-badge-fg: var(--tx-rel-proves);
  --tx-badge-bg: var(--tx-rel-proves-bg);
}
.tx-rel-illustrates {
  --tx-badge-fg: var(--tx-rel-illustrates);
  --tx-badge-bg: var(--tx-rel-illustrates-bg);
}
.tx-rel-derives_from,
.tx-rel-generalizes,
.tx-rel-specializes {
  --tx-badge-fg: var(--tx-rel-derives);
  --tx-badge-bg: var(--tx-rel-derives-bg);
}
.tx-rel-contradicts {
  --tx-badge-fg: var(--tx-rel-contradicts);
  --tx-badge-bg: var(--tx-rel-contradicts-bg);
}
.tx-rel-references,
.tx-rel-cites {
  --tx-badge-fg: var(--tx-rel-references);
  --tx-badge-bg: var(--tx-rel-references-bg);
}
.tx-rel-related_to {
  --tx-badge-fg: var(--tx-rel-related);
  --tx-badge-bg: var(--tx-rel-related-bg);
}
.tx-backlink-snippet {
  margin: 0.4rem 0 0.3rem;
  font-size: 0.9rem;
  color: var(--tx-fg);
}
.tx-backlink-snippet > :first-child,
.tx-search-item-preview > :first-child { margin-top: 0; }
.tx-backlink-snippet > :last-child,
.tx-search-item-preview > :last-child { margin-bottom: 0; }
.tx-backlink-snippet img,
.tx-search-item-preview img {
  max-width: 100%;
  max-height: 11rem;
  height: auto;
}
.tx-backlink-snippet pre,
.tx-search-item-preview pre {
  margin: 0.4rem 0;
  padding: 0.5rem 0.7rem;
  font-size: 0.82rem;
  overflow-x: auto;
}
.tx-backlink-snippet pre[data-lang],
.tx-search-item-preview pre[data-lang] {
  padding-top: 1.35rem;
}
.tx-backlink-snippet .tx-table,
.tx-search-item-preview .tx-table {
  margin: 0.4rem 0;
  font-size: 0.85rem;
}
.tx-backlink-snippet .tx-equation,
.tx-backlink-snippet .tx-figure,
.tx-backlink-snippet .tx-figure-group,
.tx-backlink-snippet .tx-env,
.tx-search-item-preview .tx-equation,
.tx-search-item-preview .tx-figure,
.tx-search-item-preview .tx-figure-group,
.tx-search-item-preview .tx-env {
  margin: 0.4rem 0;
}
[id] {
  scroll-margin-top: 2rem;
}
@keyframes tx-target-flash {
  0% {
    box-shadow: 0 0 0 4px var(--tx-accent);
    background-color: var(--tx-accent-soft);
  }
  35% {
    box-shadow: 0 0 0 3px var(--tx-accent);
    background-color: var(--tx-accent-soft);
  }
  100% {
    box-shadow: 0 0 0 0 transparent;
  }
}
.tx-jump-highlight {
  border-radius: 4px;
  animation: tx-target-flash 2.2s ease-out;
}
@media (prefers-reduced-motion: reduce) {
  .tx-jump-highlight {
    animation: none;
    box-shadow: 0 0 0 3px var(--tx-accent);
    background-color: var(--tx-accent-soft);
  }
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
  max-width: min(36rem, calc(100vw - 24px));
  max-height: min(26rem, calc(100vh - 24px));
  overflow: auto;
  padding: 0.75rem 0.95rem;
  background: var(--tx-bg);
  color: var(--tx-fg);
  border: 1px solid var(--tx-border);
  border-radius: 6px;
  box-shadow: 0 8px 24px rgba(15, 23, 42, 0.16);
  font-size: 0.88rem;
  line-height: 1.55;
  pointer-events: auto;
}
.tx-hover-card-header {
  font-weight: 700;
  margin-bottom: 0.45rem;
  padding-bottom: 0.3rem;
  border-bottom: 1px solid var(--tx-border);
}
.tx-hover-card-id {
  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
  font-size: 0.78rem;
  color: var(--tx-muted);
  margin-left: 0.4rem;
}
.tx-hover-card-body {
  color: var(--tx-fg);
}
.tx-hover-card-body > :first-child { margin-top: 0; }
.tx-hover-card-body > :last-child { margin-bottom: 0; }
.tx-hover-card-body img {
  max-width: 100%;
  max-height: 14rem;
  height: auto;
}
.tx-hover-card-body pre {
  margin: 0.45rem 0;
  padding: 0.55rem 0.75rem;
  font-size: 0.82rem;
  overflow-x: auto;
}
.tx-hover-card-body .tx-table {
  margin: 0.45rem 0;
  font-size: 0.85rem;
}
.tx-hover-card-body .tx-figure,
.tx-hover-card-body .tx-figure-group,
.tx-hover-card-body .tx-equation,
.tx-hover-card-body .tx-env {
  margin: 0.45rem 0;
}
.tx-ref-plain {
  color: var(--tx-accent);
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
.tx-search-item-context {
  font-size: 0.78rem;
  color: var(--tx-muted);
  margin-top: 0.12rem;
}
.tx-hover-card-context {
  font-size: 0.78rem;
  color: var(--tx-muted);
  margin-bottom: 0.35rem;
}
.tx-search-item-preview {
  font-size: 0.86rem;
  color: var(--tx-fg);
  margin-top: 0.35rem;
  max-height: 11rem;
  overflow: hidden;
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
  position: relative;
  padding: 0.85rem 1rem;
  background: var(--tx-surface);
  border: 1px solid var(--tx-border);
  border-radius: 4px;
  overflow-x: auto;
}
pre[data-lang] {
  padding-top: 1.65rem;
}
pre[data-lang]::before {
  content: attr(data-lang);
  position: absolute;
  top: 0.3rem;
  right: 0.65rem;
  font-family: system-ui, -apple-system, sans-serif;
  font-size: 0.72rem;
  letter-spacing: 0.03em;
  text-transform: lowercase;
  color: var(--tx-muted);
  opacity: 0.85;
  pointer-events: none;
  user-select: none;
}
.tx-code-block {
  position: relative;
  margin: 1rem 0;
  min-width: 0;
}
.tx-code-block > pre { margin: 0; padding-top: 2.6rem; }
.tx-code-block > pre[data-lang]::before {
  left: 1rem;
  right: 7rem;
  top: 0.65rem;
  overflow: hidden;
  text-overflow: ellipsis;
}
.tx-code-copy {
  position: absolute;
  top: 0.35rem;
  right: 0.5rem;
  padding: 0.25rem 0.65rem;
  border: 1px solid var(--tx-border);
  border-radius: 5px;
  background: var(--tx-surface);
  color: var(--tx-fg);
  font: 0.8rem/1.5 system-ui, sans-serif;
  cursor: pointer;
}
.tx-code-copy:hover, .tx-code-copy:focus-visible {
  border-color: var(--tx-accent);
  color: var(--tx-accent);
}
@media print {
  .tx-code-copy { display: none; }
}
.tx-hl-kw { color: var(--tx-hl-kw); font-weight: 500; }
.tx-hl-fn { color: var(--tx-hl-fn); }
.tx-hl-str { color: var(--tx-hl-str); }
.tx-hl-cmt { color: var(--tx-hl-cmt); font-style: italic; }
.tx-hl-num { color: var(--tx-hl-num); }
.tx-hl-const { color: var(--tx-hl-const); }
.tx-hl-type { color: var(--tx-hl-type); }
.tx-hl-key { color: var(--tx-hl-key); }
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
/* A bare th is centered by the browser even when td starts at the left. */
:where(table.tx-table th, table.tx-table td) { text-align: start; }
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
.tx-figure video { display: block; width: 100%; height: auto; }
.tx-figure img, .tx-subfig img {
  max-width: 100%;
  height: auto;
  display: block;
  margin: 0 auto;
  cursor: zoom-in;
}
.tx-nb-img {
  cursor: zoom-in;
}
.tx-lightbox-backdrop {
  position: fixed;
  inset: 0;
  margin: 0;
  border: 0;
  width: 100%;
  height: 100%;
  max-width: none;
  max-height: none;
  overflow: hidden;
  z-index: 1400;
  background: rgba(10, 14, 22, 0.84);
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  padding: clamp(6px, 2vw, 20px);
  gap: 0.5rem;
}
.tx-lightbox-backdrop::backdrop { background: transparent; }
.tx-lightbox-backdrop[hidden] { display: none; }
.tx-lightbox-toolbar {
  display: flex;
  align-items: center;
  justify-content: center;
  flex-wrap: wrap;
  max-width: 100%;
  gap: clamp(2px, 1vw, 8px);
  padding: 4px;
  border-radius: 14px;
  background: rgba(20, 24, 32, 0.9);
  border: 1px solid rgba(255, 255, 255, 0.16);
  color: #f3f4f6;
  font-size: 0.85rem;
  z-index: 2;
}
.tx-lightbox-toolbar button {
  font: 20px/1 system-ui, sans-serif;
  min-width: 40px;
  min-height: 40px;
  padding: 4px;
  border: 0;
  border-radius: 10px;
  background: transparent;
  color: #f3f4f6;
  cursor: pointer;
}
.tx-lightbox-toolbar .tx-lightbox-reset {
  font-size: 14px;
  font-variant-numeric: tabular-nums;
  min-width: 56px;
  background: rgba(255,255,255,.1);
}
.tx-lightbox-toolbar .tx-lightbox-close { background: rgba(255,255,255,.14); }
img[aria-haspopup="dialog"] { cursor: zoom-in; }
img[aria-haspopup="dialog"]:focus-visible { outline: 3px solid var(--tx-accent); }
.tx-lightbox-toolbar button:hover,
.tx-lightbox-toolbar button:focus-visible {
  background: rgba(255, 255, 255, 0.2);
  outline: 2px solid var(--tx-accent);
  outline-offset: 1px;
}
.tx-lightbox-toolbar button:disabled {
  opacity: 0.38;
  cursor: default;
}
.tx-lightbox-stage {
  flex: 1 1 0;
  min-height: 0;
  width: 100%;
  display: flex;
  align-items: center;
  justify-content: center;
  overflow: hidden;
}
.tx-lightbox-img {
  display: block;
  max-width: 100%;
  max-height: 100%;
  height: auto;
  object-fit: contain;
  background: var(--tx-bg);
  padding: 0.65rem;
  border-radius: 6px;
  box-shadow: 0 18px 48px rgba(0, 0, 0, 0.45);
  transform-origin: center center;
  user-select: none;
  touch-action: none;
  cursor: zoom-in;
}
.tx-lightbox-img[data-zoomed="true"] {
  cursor: grab;
}
.tx-lightbox-img[data-zoomed="true"]:active { cursor: grabbing; }
.tx-lightbox-caption {
  max-width: min(100%, 48rem);
  max-height: 20vh;
  overflow: auto;
  overflow-wrap: anywhere;
  text-align: center;
  color: #e5e7eb;
  font-size: 0.92rem;
  line-height: 1.5;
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

  var mathJaxReadyPromise = null;

  function ensureMathJax(rawMacros) {
    if (mathJaxReadyPromise) return mathJaxReadyPromise;
    var mjBase = 'https://cdn.jsdelivr.net/npm/mathjax@4.1.3';
    var fontName = document.body.dataset.mathFont === 'newcm' ? 'mathjax-newcm' : 'mathjax-tex';
    var mjFontBase = fontName === 'mathjax-newcm'
      ? 'https://cdn.jsdelivr.net/npm/@mathjax/mathjax-newcm-font@4.1.3'
      : 'https://cdn.jsdelivr.net/npm/@mathjax/mathjax-tex-font@4.1.3';
    var mjMacros = {};
    Object.keys(rawMacros).forEach(function (key) {
      mjMacros[key] = rawMacros[key];
    });
    window.MathJax = {
      loader: {
        load: ['input/tex-base', '[tex]/ams', '[tex]/newcommand', '[tex]/configmacros', 'output/svg', 'ui/menu'],
        paths: {
          mathjax: mjBase,
          [fontName]: mjFontBase,
        },
      },
      output: {
        font: fontName,
      },
      tex: {
        packages: ['base', 'ams', 'newcommand', 'configmacros'],
        tags: 'none',
        macros: mjMacros,
        inlineMath: [['\\(', '\\)']],
        displayMath: [['\\[', '\\]']],
      },
      options: {
        enableMenu: true,
        ignoreHtmlClass: '.*',
        processHtmlClass: 'tx-math',
        menuOptions: {
          settings: {
            renderer: 'SVG',
            enrich: false,
            collapsible: false,
            speech: false,
            braille: false,
            assistiveMml: false,
          },
        },
      },
      startup: {
        typeset: false,
        ready: function () {
          try {
            var svgMath = window.MathJax._ && window.MathJax._.output && window.MathJax._.output.svg
              && window.MathJax._.output.svg.Wrappers && window.MathJax._.output.svg.Wrappers.math
              && window.MathJax._.output.svg.Wrappers.math.SvgMath;
            if (svgMath && svgMath.styles) {
              delete svgMath.styles['@font-face /* zero */'];
            }
          } catch (_e) { /* ignore */ }
          window.MathJax.startup.defaultReady();
        },
      },
    };
    mathJaxReadyPromise = loadScript(mjBase + '/startup.js').then(function () {
      return window.MathJax.startup.promise;
    });
    return mathJaxReadyPromise;
  }

  async function renderMathJax(nodes, rawMacros) {
    var errorCount = 0;
    try {
      await ensureMathJax(rawMacros);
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
        if (typeof window.MathJax.texReset === 'function') {
          window.MathJax.texReset();
        }
        el.textContent = displayMode ? ('\\[' + tex + '\\]') : ('\\(' + tex + '\\)');
        await window.MathJax.typesetPromise([el]);
        if (el.querySelector('[data-mml-node="merror"]') || !el.querySelector('mjx-container')) {
          errorCount += 1;
          showMathError(el, 'MathJax TeX error', tex);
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

  function populateRichPreview(container, richHtml, fallbackText, stripLinks) {
    container.textContent = '';
    if (richHtml) {
      var parsed = new DOMParser().parseFromString(richHtml, 'text/html');
      parsed.body.querySelectorAll('script').forEach(function (s) { s.remove(); });
      parsed.body.querySelectorAll('img[data-tx-asset]').forEach(function (img) {
        img.setAttribute('src', resolveHrefFromRoot(img.dataset.txAsset));
      });
      if (stripLinks) {
        parsed.body.querySelectorAll('a').forEach(function (a) {
          var span = parsed.createElement('span');
          span.className = 'tx-ref-plain';
          while (a.firstChild) span.appendChild(a.firstChild);
          a.parentNode.replaceChild(span, a);
        });
      }
      while (parsed.body.firstChild) {
        container.appendChild(parsed.body.firstChild);
      }
      return container.childNodes.length > 0;
    }
    if (fallbackText) {
      container.textContent = fallbackText;
      return true;
    }
    return false;
  }

  async function renderMathInContainer(container) {
    var body = document.body;
    if (!body || !container) return 0;
    var subNodes = Array.prototype.slice.call(
      container.querySelectorAll('.tx-math:not([data-prerendered="true"])')
    );
    if (subNodes.length === 0) return 0;
    var renderer = body.dataset.mathRenderer || 'mathjax';
    var strict = body.dataset.mathStrict !== 'false';
    var rawMacros = {};
    try {
      rawMacros = JSON.parse(body.dataset.mathMacros || '{}');
    } catch (_err) {
      rawMacros = {};
    }
    if (renderer === 'katex') {
      return renderKatex(subNodes, strict, rawMacros);
    }
    return await renderMathJax(subNodes, rawMacros);
  }

  window.texelRenderPreview = populateRichPreview;
  window.texelRenderMath = renderMathInContainer;

  var activeHighlightEl = null;
  var activeHighlightTimer = null;

  function decodeHashId(hash) {
    if (!hash || hash.length <= 1) return '';
    var raw = hash.charAt(0) === '#' ? hash.slice(1) : hash;
    try {
      return decodeURIComponent(raw);
    } catch (_e) {
      return raw;
    }
  }

  function highlightAnchorTarget(id, shouldScroll) {
    if (!id) return false;
    var el = document.getElementById(id);
    if (!el) return false;
    if (activeHighlightTimer) {
      clearTimeout(activeHighlightTimer);
      activeHighlightTimer = null;
    }
    if (activeHighlightEl) {
      activeHighlightEl.classList.remove('tx-jump-highlight');
      delete activeHighlightEl.dataset.jumpHighlighted;
    }
    void el.offsetWidth;
    el.classList.add('tx-jump-highlight');
    el.dataset.jumpHighlighted = 'true';
    activeHighlightEl = el;
    if (shouldScroll && typeof el.scrollIntoView === 'function') {
      var reduced = window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
      el.scrollIntoView({ behavior: reduced ? 'auto' : 'smooth', block: 'center' });
    }
    activeHighlightTimer = setTimeout(function () {
      if (activeHighlightEl === el) {
        el.classList.remove('tx-jump-highlight');
        delete el.dataset.jumpHighlighted;
        activeHighlightEl = null;
      }
      activeHighlightTimer = null;
    }, 2300);
    return true;
  }

  function initAnchorHighlight() {
    window.addEventListener('hashchange', function () {
      var id = decodeHashId(window.location.hash);
      if (id) highlightAnchorTarget(id, false);
    });
    document.addEventListener('click', function (ev) {
      var a = ev.target && ev.target.closest ? ev.target.closest('a[href]') : null;
      if (!a || ev.defaultPrevented || ev.button !== 0 || ev.metaKey || ev.ctrlKey || ev.shiftKey || ev.altKey) {
        return;
      }
      var href = a.getAttribute('href') || '';
      var hashIdx = href.indexOf('#');
      if (hashIdx === -1) return;
      var samePage = false;
      try {
        var resolved = new URL(a.href, window.location.href);
        samePage = resolved.origin === window.location.origin
          && resolved.pathname === window.location.pathname
          && resolved.search === window.location.search
          && resolved.hash.length > 1;
        if (samePage) {
          var targetId = decodeHashId(resolved.hash);
          if (targetId && document.getElementById(targetId)) {
            if (window.location.hash !== resolved.hash) {
              window.history.pushState(null, '', resolved.hash);
            }
            ev.preventDefault();
            highlightAnchorTarget(targetId, true);
          }
        }
      } catch (_e) { /* ignore */ }
    });
  }

  function initHoverPreviews(searchById, previewsById, renderMathIn) {
    var links = Array.prototype.slice.call(document.querySelectorAll('.tx-ref[data-target], a.tx-cite'));
    if (links.length === 0) return;
    var card = null;
    var showTimer = null;
    var hideTimer = null;

    function clearTimers() {
      if (showTimer) { clearTimeout(showTimer); showTimer = null; }
      if (hideTimer) { clearTimeout(hideTimer); hideTimer = null; }
    }

    function hideCard() {
      clearTimers();
      if (card && card.parentNode) {
        card.parentNode.removeChild(card);
      }
      card = null;
    }

    function scheduleHide() {
      if (showTimer) { clearTimeout(showTimer); showTimer = null; }
      if (hideTimer) clearTimeout(hideTimer);
      hideTimer = setTimeout(hideCard, 180);
    }

    function positionCard(el, targetCard) {
      if (!targetCard || !targetCard.parentNode) return;
      var rect = el.getBoundingClientRect();
      var top = Math.min(window.innerHeight - targetCard.offsetHeight - 12, rect.bottom + 8);
      if (top < 8) top = Math.max(8, rect.top - targetCard.offsetHeight - 8);
      var left = Math.min(window.innerWidth - targetCard.offsetWidth - 12, Math.max(8, rect.left));
      targetCard.style.top = top + 'px';
      targetCard.style.left = left + 'px';
    }

    function showCard(el, item) {
      hideCard();
      card = document.createElement('div');
      card.className = 'tx-hover-card';
      card.setAttribute('role', 'tooltip');
      card.dataset.previewId = item.id;
      card.addEventListener('mouseenter', function () {
        if (hideTimer) { clearTimeout(hideTimer); hideTimer = null; }
      });
      card.addEventListener('mouseleave', scheduleHide);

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

      var ctxEl = null;
      if (item.context) {
        ctxEl = document.createElement('div');
        ctxEl.className = 'tx-hover-card-context';
        ctxEl.textContent = item.context;
      }

      var body = document.createElement('div');
      body.className = 'tx-hover-card-body';

      var richHtml = previewsById && previewsById[item.id];
      var hasContent = populateRichPreview(body, richHtml, item.preview, false);

      card.appendChild(header);
      if (ctxEl) card.appendChild(ctxEl);
      if (hasContent) card.appendChild(body);
      document.body.appendChild(card);

      var activeCard = card;
      positionCard(el, activeCard);

      if (hasContent && typeof renderMathIn === 'function') {
        void Promise.resolve(renderMathIn(body)).then(function () {
          if (card === activeCard) {
            activeCard.dataset.previewMathReady = 'true';
            positionCard(el, activeCard);
          }
        });
      }
    }

    links.forEach(function (el) {
      var targetId = el.classList.contains('tx-cite')
        ? ('bib:' + (el.dataset.bibKey || ''))
        : (el.dataset.target || '');
      var item = searchById[targetId] || (window.TEXEL_EXTERNAL || {})[targetId];
      if (!item) return;

      function scheduleShow() {
        clearTimers();
        showTimer = setTimeout(function () { showCard(el, item); }, 250);
      }
      el.addEventListener('mouseenter', scheduleShow);
      el.addEventListener('focusin', scheduleShow);
      if (el.classList.contains('tx-unavailable')) el.addEventListener('click', function () {clearTimers();showCard(el,item);});
      el.addEventListener('mouseleave', scheduleHide);
      el.addEventListener('focusout', scheduleHide);
    });
    window.addEventListener('scroll', function () {
      if (card) hideCard();
    }, { passive: true });
    document.addEventListener('keydown', function (ev) {
      if (ev.key === 'Escape') hideCard();
    });
  }

  function initOfflineSearch(items, previewsById, renderMathIn) {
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
    var renderSeq = 0;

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
        var ctxLow = (it.context || '').toLowerCase();
        var textLow = (it.text || '').toLowerCase();
        var labelLow = (it.kind_label || '').toLowerCase();
        var score = 0;
        if (idLow === q || numLow === q) score = 100;
        else if (idLow.indexOf(q) !== -1) score = 80;
        else if (titleLow.indexOf(q) !== -1) score = 70;
        else if (ctxLow.indexOf(q) !== -1) score = 60;
        else if (numLow.indexOf(q) !== -1 || labelLow.indexOf(q) !== -1) score = 50;
        else if (textLow.indexOf(q) !== -1) score = 30;
        if (score > 0) matched.push({ score: score, item: it });
      }
      matched.sort(function (a, b) {
        if (b.score !== a.score) return b.score - a.score;
        return a.item.id < b.item.id ? -1 : a.item.id > b.item.id ? 1 : 0;
      });
      var cap = 40;
      status.textContent = zh
        ? ('匹配 ' + matched.length + ' 项' + (matched.length > cap ? ('（显示前 ' + cap + ' 项）') : ''))
        : (matched.length + ' matches' + (matched.length > cap ? (' (showing first ' + cap + ')') : ''));

      results.textContent = '';
      results.dataset.searchMathReady = 'false';
      var limit = Math.min(cap, matched.length);
      for (var j = 0; j < limit; j += 1) {
        var entry = matched[j].item;
        var li = document.createElement('li');
        var a = document.createElement('a');
        a.href = resolveHrefFromRoot(entry.href);
        a.dataset.searchId = entry.id;
        a.addEventListener('click', function () {
          closeSearch();
        });

        var head = document.createElement('div');
        head.className = 'tx-search-item-head';
        var parts = [entry.kind_label || entry.kind];
        if (entry.number) parts.push(entry.number);
        if (entry.title) parts.push(entry.title);
        head.textContent = parts.join(' ') + ' [' + entry.id + ']';

        a.appendChild(head);
        if (entry.context) {
          var ctxLine = document.createElement('div');
          ctxLine.className = 'tx-search-item-context';
          ctxLine.textContent = entry.context;
          a.appendChild(ctxLine);
        }
        var richHtml = previewsById && previewsById[entry.id];
        if (richHtml || entry.preview) {
          var prev = document.createElement('div');
          prev.className = 'tx-search-item-preview';
          if (populateRichPreview(prev, richHtml, entry.preview, true)) {
            a.appendChild(prev);
          }
        }
        li.appendChild(a);
        results.appendChild(li);
      }

      renderSeq += 1;
      var seq = renderSeq;
      if (typeof renderMathIn === 'function') {
        void Promise.resolve(renderMathIn(results)).then(function () {
          if (seq === renderSeq) {
            results.dataset.searchMathReady = 'true';
          }
        });
      } else {
        results.dataset.searchMathReady = 'true';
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

  function initCodeCopy() {
    var lang = document.documentElement.lang.toLowerCase().split(/[-_]/)[0];
    var labels = lang === 'zh' ? ['复制', '已复制', '复制失败']
      : lang === 'ja' ? ['コピー', 'コピー済み', 'コピー失敗']
      : ['Copy', 'Copied', 'Copy failed'];
    document.querySelectorAll('article pre:not(.tx-output) > code').forEach(function (code) {
      var pre = code.parentNode;
      var block = document.createElement('div');
      block.className = 'tx-code-block';
      var button = document.createElement('button');
      button.type = 'button';
      button.className = 'tx-code-copy';
      button.textContent = labels[0];
      button.setAttribute('aria-live', 'polite');
      var timer;
      var pending = false;
      button.addEventListener('click', async function () {
        if (pending) return;
        pending = true;
        clearTimeout(timer);
        button.textContent = labels[0];
        try {
          await navigator.clipboard.writeText(code.textContent);
          button.textContent = labels[1];
        } catch (_) {
          button.textContent = labels[2];
        }
        pending = false;
        timer = setTimeout(function () { button.textContent = labels[0]; }, 2000);
      });
      pre.replaceWith(block);
      block.append(pre, button);
    });
  }

  function initLightbox() {
    var lang = document.documentElement.lang.toLowerCase().split(/[-_]/)[0];
    function label(zh, en, ja) {
      return lang === 'zh' ? zh : lang === 'ja' ? ja : en;
    }
    var backdrop = document.createElement('dialog');
    backdrop.className = 'tx-lightbox-backdrop';
    backdrop.setAttribute('role', 'dialog');
    backdrop.setAttribute('aria-modal', 'true');
    backdrop.setAttribute('aria-label', label('图片灯箱预览', 'Image lightbox', '画像プレビュー'));
    backdrop.hidden = true;

    var toolbar = document.createElement('div');
    toolbar.className = 'tx-lightbox-toolbar';

    var prevBtn = document.createElement('button');
    prevBtn.type = 'button';
    prevBtn.className = 'tx-lightbox-prev';
    prevBtn.textContent = '←';
    prevBtn.title = label('上一张', 'Previous image', '前の画像');

    var nextBtn = document.createElement('button');
    nextBtn.type = 'button';
    nextBtn.className = 'tx-lightbox-next';
    nextBtn.textContent = '→';
    nextBtn.title = label('下一张', 'Next image', '次の画像');

    var zoomOutBtn = document.createElement('button');
    zoomOutBtn.type = 'button';
    zoomOutBtn.className = 'tx-lightbox-zoom-out';
    zoomOutBtn.textContent = '−';
    zoomOutBtn.title = label('缩小', 'Zoom out', '縮小');

    var resetBtn = document.createElement('button');
    resetBtn.type = 'button';
    resetBtn.className = 'tx-lightbox-reset';
    resetBtn.textContent = '100%';
    resetBtn.title = label('重置缩放', 'Reset zoom', '倍率をリセット');

    var zoomInBtn = document.createElement('button');
    zoomInBtn.type = 'button';
    zoomInBtn.className = 'tx-lightbox-zoom-in';
    zoomInBtn.textContent = '+';
    zoomInBtn.title = label('放大', 'Zoom in', '拡大');

    var closeBtn = document.createElement('button');
    closeBtn.type = 'button';
    closeBtn.className = 'tx-lightbox-close';
    closeBtn.textContent = '×';
    closeBtn.title = label('关闭灯箱', 'Close lightbox', '閉じる');

    toolbar.appendChild(prevBtn);
    toolbar.appendChild(nextBtn);
    toolbar.appendChild(zoomOutBtn);
    toolbar.appendChild(resetBtn);
    toolbar.appendChild(zoomInBtn);
    toolbar.appendChild(closeBtn);
    Array.from(toolbar.children).forEach(function (button) {
      button.setAttribute('aria-label', button.title);
    });

    var stage = document.createElement('div');
    stage.className = 'tx-lightbox-stage';

    var lbImg = document.createElement('img');
    lbImg.className = 'tx-lightbox-img';
    lbImg.draggable = false;
    stage.appendChild(lbImg);

    var caption = document.createElement('div');
    caption.className = 'tx-lightbox-caption';
    caption.setAttribute('aria-live', 'polite');

    backdrop.appendChild(toolbar);
    backdrop.appendChild(stage);
    backdrop.appendChild(caption);
    document.body.appendChild(backdrop);

    var gallery = [];
    var currentIdx = -1;
    var zoom = 1;
    var lastFocused = null;
    var previousOverflow;
    var x = 0, y = 0, drag = null, moved = false;

    function isZoomableImg(el) {
      if (!el || el.tagName !== 'IMG') return false;
      if (el.classList.contains('tx-inline-img') || el.classList.contains('tx-lightbox-img')) return false;
      if (el.closest && el.closest('a[href]')) return false;
      return Boolean(el.closest && (el.closest('figure') || el.classList.contains('tx-nb-img') || el.closest('.tx-hover-card') || el.closest('.tx-backlink-snippet')));
    }

    function captionFor(img) {
      var fig = img.closest ? img.closest('figure') : null;
      if (fig) {
        var fc = fig.querySelector('figcaption');
        if (fc && fc.textContent && fc.textContent.trim()) {
          return fc.textContent.trim();
        }
      }
      return img.getAttribute('alt') || '';
    }

    function positionImage() {
      var limitX = Math.max(0, (lbImg.offsetWidth * zoom - stage.clientWidth) / 2);
      var limitY = Math.max(0, (lbImg.offsetHeight * zoom - stage.clientHeight) / 2);
      x = Math.max(-limitX, Math.min(limitX, x));
      y = Math.max(-limitY, Math.min(limitY, y));
      lbImg.style.transform = 'translate(' + x + 'px,' + y + 'px) scale(' + zoom + ')';
    }
    new ResizeObserver(positionImage).observe(stage);
    lbImg.addEventListener('load', positionImage);

    function applyZoom(nextZoom) {
      zoom = Math.max(0.5, Math.min(4, Math.round(nextZoom * 100) / 100));
      drag = null;
      if (zoom <= 1) x = y = 0;
      positionImage();
      lbImg.dataset.zoomed = zoom > 1 ? 'true' : 'false';
      backdrop.dataset.zoom = String(zoom);
      resetBtn.textContent = Math.round(zoom * 100) + '%';
      resetBtn.setAttribute('aria-label', resetBtn.title + ' (' + resetBtn.textContent + ')');
    }

    function showIndex(idx) {
      if (gallery.length === 0) return;
      currentIdx = ((idx % gallery.length) + gallery.length) % gallery.length;
      var srcImg = gallery[currentIdx];
      var src = srcImg.currentSrc || srcImg.getAttribute('src') || '';
      lbImg.src = src;
      lbImg.alt = srcImg.getAttribute('alt') || '';
      var isSvg = /\.svg(?:$|[?#])/i.test(src);
      if (isSvg && srcImg.naturalWidth > 0 && srcImg.naturalWidth < 360) {
        lbImg.style.width = 'min(480px, 72vw)';
      } else {
        lbImg.style.width = '';
      }
      var cap = captionFor(srcImg);
      caption.textContent = (gallery.length > 1 ? (currentIdx + 1) + ' / ' + gallery.length + '  ' : '') + cap;
      caption.hidden = !caption.textContent;
      caption.scrollTop = 0;
      prevBtn.disabled = gallery.length <= 1;
      nextBtn.disabled = gallery.length <= 1;
      applyZoom(1);
    }

    function openFor(img) {
      var pageImgs = Array.prototype.slice.call(
        document.querySelectorAll('article figure img, article img.tx-nb-img')
      ).filter(isZoomableImg);
      var idx = pageImgs.indexOf(img);
      if (idx === -1) {
        gallery = [img];
        idx = 0;
      } else {
        gallery = pageImgs;
      }
      lastFocused = img.tabIndex >= 0 ? img : document.activeElement;
      previousOverflow = document.body.style.overflow;
      backdrop.hidden = false;
      backdrop.showModal();
      document.body.style.overflow = 'hidden';
      showIndex(idx);
      closeBtn.focus();
    }

    function closeLightbox() {
      if (backdrop.hidden) return;
      drag = null;
      backdrop.close();
      backdrop.hidden = true;
      document.body.style.overflow = previousOverflow;
      if (lastFocused && typeof lastFocused.focus === 'function') {
        lastFocused.focus({ preventScroll: true });
      }
    }

    backdrop.addEventListener('cancel', function (ev) {
      ev.preventDefault();
      closeLightbox();
    });
    document.querySelectorAll('article figure img, article img.tx-nb-img').forEach(function (img) {
      if (!isZoomableImg(img)) return;
      img.tabIndex = 0;
      img.setAttribute('role', 'button');
      img.setAttribute('aria-haspopup', 'dialog');
      img.setAttribute('aria-label', label('查看图片', 'View image', '画像を表示') + ' ' + captionFor(img));
      img.addEventListener('keydown', function (ev) {
        if (ev.key !== 'Enter' && ev.key !== ' ') return;
        ev.preventDefault();
        openFor(img);
      });
    });
    document.addEventListener('click', function (ev) {
      var target = ev.target;
      if (isZoomableImg(target)) {
        ev.preventDefault();
        openFor(target);
      }
    });

    prevBtn.addEventListener('click', function () { showIndex(currentIdx - 1); });
    nextBtn.addEventListener('click', function () { showIndex(currentIdx + 1); });
    zoomOutBtn.addEventListener('click', function () { applyZoom(zoom - 0.25); });
    zoomInBtn.addEventListener('click', function () { applyZoom(zoom + 0.25); });
    resetBtn.addEventListener('click', function () { applyZoom(1); });
    closeBtn.addEventListener('click', closeLightbox);

    lbImg.addEventListener('pointerdown', function (ev) {
      if (!ev.isPrimary || ev.button !== 0) return;
      moved = false;
      if (zoom <= 1) return;
      drag = { id: ev.pointerId, left: ev.clientX, top: ev.clientY, x: x, y: y };
      lbImg.setPointerCapture(ev.pointerId);
    });
    lbImg.addEventListener('pointermove', function (ev) {
      if (!drag || drag.id !== ev.pointerId) return;
      var dx = ev.clientX - drag.left, dy = ev.clientY - drag.top;
      if (!moved && Math.hypot(dx, dy) < 4) return;
      moved = true;
      x = drag.x + dx;
      y = drag.y + dy;
      positionImage();
    });
    lbImg.addEventListener('lostpointercapture', function (ev) {
      if (drag && drag.id === ev.pointerId) drag = null;
    });
    lbImg.addEventListener('click', function (ev) {
      ev.stopPropagation();
      if (moved) return;
      applyZoom(zoom > 1 ? 1 : 2);
    });
    backdrop.addEventListener('click', function (ev) {
      if (ev.target === backdrop || ev.target === stage) {
        closeLightbox();
      }
    });
    stage.addEventListener('wheel', function (ev) {
      if (backdrop.hidden) return;
      ev.preventDefault();
      applyZoom(zoom + (ev.deltaY < 0 ? 0.25 : -0.25));
    }, { passive: false });
    backdrop.addEventListener('keydown', function (ev) {
      if (ev.ctrlKey || ev.metaKey || ev.altKey) return;
      if (ev.key === 'Tab') {
        var first = prevBtn.disabled ? zoomOutBtn : prevBtn;
        if (ev.shiftKey && ev.target === first) closeBtn.focus();
        else if (!ev.shiftKey && ev.target === closeBtn) first.focus();
        else return;
      } else if (ev.key === 'Escape') closeLightbox();
      else if (ev.key === 'ArrowLeft' && gallery.length > 1) showIndex(currentIdx - 1);
      else if (ev.key === 'ArrowRight' && gallery.length > 1) showIndex(currentIdx + 1);
      else if (ev.key === '+' || ev.key === '=') applyZoom(zoom + 0.25);
      else if (ev.key === '-') applyZoom(zoom - 0.25);
      else if (ev.key === '0') applyZoom(1);
      else return;
      ev.preventDefault();
    });
  }

  async function renderAll() {
    var body = document.body;
    var searchData = window.TEXEL_SEARCH && Array.isArray(window.TEXEL_SEARCH.items)
      ? window.TEXEL_SEARCH.items
      : [];
    var searchById = Object.create(null);
    searchData.forEach(function (it) { searchById[it.id] = it; });

    var previewsById = window.TEXEL_PREVIEWS || Object.create(null);

    initHoverPreviews(searchById, previewsById, renderMathInContainer);
    initOfflineSearch(searchData, previewsById, renderMathInContainer);
    initAnchorHighlight();
    initCodeCopy();
    initLightbox();

    var initialHashId = decodeHashId(window.location.hash);
    var errorCount = await renderMathInContainer(document);
    body.dataset.mathErrors = String(errorCount);
    body.dataset.mathReady = 'true';

    if (initialHashId && initialHashId === decodeHashId(window.location.hash)) {
      highlightAnchorTarget(initialHashId, true);
    }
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
          selector: 'node[kind = "definition"], node[kind = "axiom"], node[kind = "notation"], node[kind = "assumption"]',
          style: { 'background-color': themeColor('--tx-env-concept') || themeColor('--tx-g-def') },
        },
        {
          selector: 'node[kind = "theorem"], node[kind = "lemma"], node[kind = "corollary"], node[kind = "proposition"], node[kind = "property"], node[kind = "identity"]',
          style: { 'background-color': themeColor('--tx-env-result') || themeColor('--tx-g-node') },
        },
        {
          selector: 'node[kind = "example"], node[kind = "technique"]',
          style: { 'background-color': themeColor('--tx-env-example') || themeColor('--tx-g-proof') },
        },
        {
          selector: 'node[kind = "algorithm"]',
          style: { 'background-color': themeColor('--tx-env-algorithm') || themeColor('--tx-g-bib') },
        },
        {
          selector: 'node[kind = "exercise"]',
          style: { 'background-color': themeColor('--tx-env-exercise') || themeColor('--tx-g-node') },
        },
        {
          selector: 'node[kind = "conjecture"], node[kind = "counterexample"]',
          style: { 'background-color': themeColor('--tx-env-alert') || themeColor('--tx-g-dep') },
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
            'line-color': themeColor('--tx-rel-depends') || themeColor('--tx-g-dep'),
            'target-arrow-color': themeColor('--tx-rel-depends') || themeColor('--tx-g-dep'),
            'color': themeColor('--tx-rel-depends') || themeColor('--tx-g-dep'),
            'width': 2.4,
          },
        },
        {
          selector: 'edge[kind = "proves"]',
          style: {
            'line-color': themeColor('--tx-rel-proves') || themeColor('--tx-g-proof'),
            'target-arrow-color': themeColor('--tx-rel-proves') || themeColor('--tx-g-proof'),
            'color': themeColor('--tx-rel-proves') || themeColor('--tx-g-proof'),
            'width': 2.1,
          },
        },
        {
          selector: 'edge[kind = "illustrates"]',
          style: {
            'line-color': themeColor('--tx-rel-illustrates') || themeColor('--tx-g-def'),
            'target-arrow-color': themeColor('--tx-rel-illustrates') || themeColor('--tx-g-def'),
            'color': themeColor('--tx-rel-illustrates') || themeColor('--tx-g-def'),
          },
        },
        {
          selector: 'edge[kind = "derives_from"], edge[kind = "generalizes"], edge[kind = "specializes"]',
          style: {
            'line-color': themeColor('--tx-rel-derives') || themeColor('--tx-g-bib'),
            'target-arrow-color': themeColor('--tx-rel-derives') || themeColor('--tx-g-bib'),
            'color': themeColor('--tx-rel-derives') || themeColor('--tx-g-bib'),
          },
        },
        {
          selector: 'edge[kind = "contradicts"]',
          style: {
            'line-color': themeColor('--tx-rel-contradicts') || themeColor('--tx-g-dep'),
            'target-arrow-color': themeColor('--tx-rel-contradicts') || themeColor('--tx-g-dep'),
            'color': themeColor('--tx-rel-contradicts') || themeColor('--tx-g-dep'),
            'line-style': 'dotted',
            'width': 2.2,
          },
        },
        {
          selector: 'edge[kind = "references"], edge[kind = "cites"]',
          style: {
            'line-color': themeColor('--tx-rel-references') || themeColor('--tx-g-node'),
            'target-arrow-color': themeColor('--tx-rel-references') || themeColor('--tx-g-node'),
            'color': themeColor('--tx-rel-references') || themeColor('--tx-g-node'),
          },
        },
        {
          selector: 'edge[kind = "related_to"]',
          style: {
            'line-color': themeColor('--tx-rel-related') || themeColor('--tx-g-edge'),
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

      var richPreview = window.TEXEL_PREVIEWS && window.TEXEL_PREVIEWS[id];
      if (richPreview || (searchItem && searchItem.preview)) {
        var p = document.createElement('div');
        p.className = 'tx-backlink-snippet';
        if (typeof window.texelRenderPreview === 'function') {
          window.texelRenderPreview(p, richPreview, searchItem ? searchItem.preview : '', false);
        } else {
          p.textContent = searchItem ? searchItem.preview : '';
        }
        previewEl.appendChild(p);
        if (typeof window.texelRenderMath === 'function') {
          void window.texelRenderMath(p);
        }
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

const THEME_JS_NIGHT_PREF: &str = r#"(function () {
  var KEY = 'texel-theme';
  var root = document.documentElement;
  function stored() {
    try {
      var v = window.localStorage.getItem(KEY);
      return v === 'light' || v === 'dark' ? v : null;
    } catch (e) { return null; }
  }
  function current() { return root.getAttribute('data-theme') === 'light' ? 'light' : 'dark'; }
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
  root.setAttribute('data-theme', stored() || 'dark');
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

pub fn static_assets(theme_name: &str, include_hayagriva_notice: bool) -> Vec<Artifact> {
    let mut out = Vec::with_capacity(CYTOSCAPE_ASSETS.len() + 6);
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
    let theme_js = if themes::default_prefers_dark(theme_name) {
        THEME_JS_NIGHT_PREF
    } else {
        THEME_JS
    };
    out.push(Artifact {
        path: "assets/theme.js".into(),
        bytes: theme_js.as_bytes().to_vec(),
    });
    let mut css = String::from(THEME_CSS);
    css.push_str(themes::theme_override_css(theme_name));
    out.push(Artifact {
        path: "assets/theme.css".into(),
        bytes: css.into_bytes(),
    });
    for &(path, bytes) in CYTOSCAPE_ASSETS {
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
