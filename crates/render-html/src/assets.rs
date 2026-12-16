//! Embedded first-party graph renderer, Hayagriva notice, CSS, and reader JS (math loads from pinned CDN).

use texel_core::Artifact;

pub const KATEX_CDN_CSS: &str = "https://cdn.jsdelivr.net/npm/katex@0.19.1/dist/katex.min.css";
pub const KATEX_CDN_JS: &str = "https://cdn.jsdelivr.net/npm/katex@0.19.1/dist/katex.min.js";
pub const KATEX_CDN_COPY_TEX_JS: &str =
    "https://cdn.jsdelivr.net/npm/katex@0.19.1/dist/contrib/copy-tex.min.js";

const HAYAGRIVA_NOTICE: &[u8] = include_bytes!("../assets/HAYAGRIVA-NOTICE");

const THEME_CSS: &str = r#":root {
  color-scheme: light;
  --tx-bg: #ffffff;
  --tx-canvas: #f5f6f8;
  --tx-card: #ffffff;
  --tx-sidebar-bg: #f8f9fb;
  --tx-topbar-bg: rgba(255, 255, 255, 0.86);
  --tx-fg: #181a1f;
  --tx-muted: #5b6472;
  --tx-border: #e5e8ee;
  --tx-border-strong: #d1d6e0;
  --tx-surface: #f6f8fa;
  --tx-table-head-bg: #f4f6f9;
  --tx-accent: #1d4ed8;
  --tx-accent-hover: #163b9e;
  --tx-accent-soft: #edf3ff;
  --tx-error-bg: #fef2f2;
  --tx-error-fg: #991b1b;
  --tx-error-border: #fca5a5;
  --tx-chip-border: #c7d9fc;
  --tx-code-bg: #f6f8fa;
  --tx-graph-bg: #ffffff;
  --tx-shadow-card: 0 1px 3px rgba(15, 23, 42, 0.04), 0 1px 2px rgba(15, 23, 42, 0.03);
  --tx-shadow-float: 0 8px 24px rgba(15, 23, 42, 0.12);
  --tx-font-sans: "Inter", "IBM Plex Sans", -apple-system, BlinkMacSystemFont, "PingFang SC", "Noto Sans SC", "Hiragino Sans GB", "Microsoft YaHei", sans-serif;
  --tx-font-serif: "Source Serif 4", "Noto Serif SC", "Source Han Serif SC", "Songti SC", Georgia, "Times New Roman", serif;
  --tx-font-mono: "JetBrains Mono", "Cascadia Code", ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
  --tx-font-body: var(--tx-font-sans);
  --tx-leading-body: 1.72;
  --tx-topbar-h: 3.5rem;
  --tx-sidebar-w: 276px;
  --tx-g-node: #1d4ed8;
  --tx-g-def: #0f766e;
  --tx-g-bib: #6d28d9;
  --tx-g-struct: #64748b;
  --tx-g-cluster-bg: #f3f5f9;
  --tx-g-cluster-border: #cbd5e1;
  --tx-g-sel: #dc2626;
  --tx-g-edge: #94a3b8;
  --tx-g-edge-label: #475569;
  --tx-g-dep: #dc2626;
  --tx-g-proof: #059669;
  --tx-hl-kw: #cf222e;
  --tx-hl-fn: #7c3aed;
  --tx-hl-str: #0a3069;
  --tx-hl-cmt: #6e7781;
  --tx-hl-num: #0550ae;
  --tx-hl-const: #0550ae;
  --tx-hl-type: #953800;
  --tx-hl-key: #116329;
  --tx-env-concept: #0f766e;
  --tx-env-concept-bg: rgba(15, 118, 110, 0.055);
  --tx-env-result: #1d4ed8;
  --tx-env-result-bg: rgba(29, 78, 216, 0.05);
  --tx-env-example: #047857;
  --tx-env-example-bg: rgba(4, 120, 87, 0.055);
  --tx-env-algorithm: #6d28d9;
  --tx-env-algorithm-bg: rgba(109, 40, 217, 0.055);
  --tx-env-exercise: #b45309;
  --tx-env-exercise-bg: rgba(180, 83, 9, 0.06);
  --tx-env-alert: #be123c;
  --tx-env-alert-bg: rgba(190, 18, 60, 0.055);
  --tx-rel-depends: #dc2626;
  --tx-rel-depends-bg: rgba(220, 38, 38, 0.1);
  --tx-rel-proves: #059669;
  --tx-rel-proves-bg: rgba(5, 150, 105, 0.1);
  --tx-rel-illustrates: #0f766e;
  --tx-rel-illustrates-bg: rgba(15, 118, 110, 0.1);
  --tx-rel-derives: #6d28d9;
  --tx-rel-derives-bg: rgba(109, 40, 217, 0.1);
  --tx-rel-contradicts: #be123c;
  --tx-rel-contradicts-bg: rgba(190, 18, 60, 0.11);
  --tx-rel-references: #1d4ed8;
  --tx-rel-references-bg: rgba(29, 78, 216, 0.1);
  --tx-rel-related: #475569;
  --tx-rel-related-bg: rgba(71, 85, 105, 0.1);
  --tx-callout-note: #1d4ed8;
  --tx-callout-note-bg: rgba(29, 78, 216, 0.055);
  --tx-callout-tip: #047857;
  --tx-callout-tip-bg: rgba(4, 120, 87, 0.06);
  --tx-callout-info: #0369a1;
  --tx-callout-info-bg: rgba(3, 105, 161, 0.055);
  --tx-callout-important: #6d28d9;
  --tx-callout-important-bg: rgba(109, 40, 217, 0.06);
  --tx-callout-warning: #b45309;
  --tx-callout-warning-bg: rgba(180, 83, 9, 0.065);
  --tx-callout-danger: #be123c;
  --tx-callout-danger-bg: rgba(190, 18, 60, 0.065);
  --tx-callout-question: #a16207;
  --tx-callout-question-bg: rgba(161, 98, 7, 0.06);
  --tx-callout-abstract: #0f766e;
  --tx-callout-abstract-bg: rgba(15, 118, 110, 0.06);
  --tx-callout-success: #15803d;
  --tx-callout-success-bg: rgba(21, 128, 61, 0.06);
  --tx-callout-example: #6d28d9;
  --tx-callout-example-bg: rgba(109, 40, 217, 0.055);
  --tx-callout-quote: #475569;
  --tx-callout-quote-bg: rgba(71, 85, 105, 0.055);
}
:root[data-font="serif"] {
  --tx-font-body: var(--tx-font-serif);
  --tx-leading-body: 1.82;
}
:root[data-theme="light"] { color-scheme: light; }
:root[data-theme="dark"] {
  color-scheme: dark;
  --tx-bg: #16171a;
  --tx-canvas: #16171a;
  --tx-card: #1e2024;
  --tx-sidebar-bg: #1a1c20;
  --tx-topbar-bg: rgba(22, 23, 26, 0.86);
  --tx-fg: #e5e7eb;
  --tx-muted: #969ba6;
  --tx-border: #2c2f36;
  --tx-border-strong: #3a3e47;
  --tx-surface: #1e2024;
  --tx-table-head-bg: #25282e;
  --tx-accent: #6ea8fe;
  --tx-accent-hover: #93c0ff;
  --tx-accent-soft: rgba(110, 168, 254, 0.13);
  --tx-error-bg: #36191a;
  --tx-error-fg: #fca5a5;
  --tx-error-border: #7f1d1d;
  --tx-chip-border: #31496e;
  --tx-code-bg: #1b1d21;
  --tx-graph-bg: #121316;
  --tx-shadow-card: none;
  --tx-shadow-float: 0 10px 28px rgba(0, 0, 0, 0.45);
  --tx-g-node: #6ea8fe;
  --tx-g-def: #2dd4bf;
  --tx-g-bib: #a78bfa;
  --tx-g-struct: #969ba6;
  --tx-g-cluster-bg: #1e2024;
  --tx-g-cluster-border: #3a3e47;
  --tx-g-sel: #f87171;
  --tx-g-edge: #5c6270;
  --tx-g-edge-label: #969ba6;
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
  --tx-env-concept-bg: rgba(45, 212, 191, 0.08);
  --tx-env-result: #6ea8fe;
  --tx-env-result-bg: rgba(110, 168, 254, 0.09);
  --tx-env-example: #34d399;
  --tx-env-example-bg: rgba(52, 211, 153, 0.08);
  --tx-env-algorithm: #a78bfa;
  --tx-env-algorithm-bg: rgba(167, 139, 250, 0.09);
  --tx-env-exercise: #fbbf24;
  --tx-env-exercise-bg: rgba(251, 191, 36, 0.08);
  --tx-env-alert: #fb7185;
  --tx-env-alert-bg: rgba(251, 113, 133, 0.09);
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
  --tx-rel-references: #6ea8fe;
  --tx-rel-references-bg: rgba(110, 168, 254, 0.16);
  --tx-rel-related: #969ba6;
  --tx-rel-related-bg: rgba(150, 155, 166, 0.16);
  --tx-callout-note: #6ea8fe;
  --tx-callout-note-bg: rgba(110, 168, 254, 0.09);
  --tx-callout-tip: #34d399;
  --tx-callout-tip-bg: rgba(52, 211, 153, 0.09);
  --tx-callout-info: #38bdf8;
  --tx-callout-info-bg: rgba(56, 189, 248, 0.09);
  --tx-callout-important: #a78bfa;
  --tx-callout-important-bg: rgba(167, 139, 250, 0.1);
  --tx-callout-warning: #fbbf24;
  --tx-callout-warning-bg: rgba(251, 191, 36, 0.09);
  --tx-callout-danger: #fb7185;
  --tx-callout-danger-bg: rgba(251, 113, 133, 0.1);
  --tx-callout-question: #facc15;
  --tx-callout-question-bg: rgba(250, 204, 21, 0.09);
  --tx-callout-abstract: #2dd4bf;
  --tx-callout-abstract-bg: rgba(45, 212, 191, 0.09);
  --tx-callout-success: #4ade80;
  --tx-callout-success-bg: rgba(74, 222, 128, 0.09);
  --tx-callout-example: #c084fc;
  --tx-callout-example-bg: rgba(192, 132, 252, 0.09);
  --tx-callout-quote: #969ba6;
  --tx-callout-quote-bg: rgba(150, 155, 166, 0.09);
}
@media (prefers-color-scheme: dark) {
  :root:not([data-theme]) {
    color-scheme: dark;
    --tx-bg: #16171a;
    --tx-canvas: #16171a;
    --tx-card: #1e2024;
    --tx-sidebar-bg: #1a1c20;
    --tx-topbar-bg: rgba(22, 23, 26, 0.86);
    --tx-fg: #e5e7eb;
    --tx-muted: #969ba6;
    --tx-border: #2c2f36;
    --tx-border-strong: #3a3e47;
    --tx-surface: #1e2024;
    --tx-table-head-bg: #25282e;
    --tx-accent: #6ea8fe;
    --tx-accent-hover: #93c0ff;
    --tx-accent-soft: rgba(110, 168, 254, 0.13);
    --tx-error-bg: #36191a;
    --tx-error-fg: #fca5a5;
    --tx-error-border: #7f1d1d;
    --tx-chip-border: #31496e;
    --tx-code-bg: #1b1d21;
    --tx-graph-bg: #121316;
    --tx-shadow-card: none;
    --tx-shadow-float: 0 10px 28px rgba(0, 0, 0, 0.45);
    --tx-g-node: #6ea8fe;
    --tx-g-def: #2dd4bf;
    --tx-g-bib: #a78bfa;
    --tx-g-struct: #969ba6;
    --tx-g-cluster-bg: #1e2024;
    --tx-g-cluster-border: #3a3e47;
    --tx-g-sel: #f87171;
    --tx-g-edge: #5c6270;
    --tx-g-edge-label: #969ba6;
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
    --tx-env-concept-bg: rgba(45, 212, 191, 0.08);
    --tx-env-result: #6ea8fe;
    --tx-env-result-bg: rgba(110, 168, 254, 0.09);
    --tx-env-example: #34d399;
    --tx-env-example-bg: rgba(52, 211, 153, 0.08);
    --tx-env-algorithm: #a78bfa;
    --tx-env-algorithm-bg: rgba(167, 139, 250, 0.09);
    --tx-env-exercise: #fbbf24;
    --tx-env-exercise-bg: rgba(251, 191, 36, 0.08);
    --tx-env-alert: #fb7185;
    --tx-env-alert-bg: rgba(251, 113, 133, 0.09);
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
    --tx-rel-references: #6ea8fe;
    --tx-rel-references-bg: rgba(110, 168, 254, 0.16);
    --tx-rel-related: #969ba6;
    --tx-rel-related-bg: rgba(150, 155, 166, 0.16);
    --tx-callout-note: #6ea8fe;
    --tx-callout-note-bg: rgba(110, 168, 254, 0.09);
    --tx-callout-tip: #34d399;
    --tx-callout-tip-bg: rgba(52, 211, 153, 0.09);
    --tx-callout-info: #38bdf8;
    --tx-callout-info-bg: rgba(56, 189, 248, 0.09);
    --tx-callout-important: #a78bfa;
    --tx-callout-important-bg: rgba(167, 139, 250, 0.1);
    --tx-callout-warning: #fbbf24;
    --tx-callout-warning-bg: rgba(251, 191, 36, 0.09);
    --tx-callout-danger: #fb7185;
    --tx-callout-danger-bg: rgba(251, 113, 133, 0.1);
    --tx-callout-question: #facc15;
    --tx-callout-question-bg: rgba(250, 204, 21, 0.09);
    --tx-callout-abstract: #2dd4bf;
    --tx-callout-abstract-bg: rgba(45, 212, 191, 0.09);
    --tx-callout-success: #4ade80;
    --tx-callout-success-bg: rgba(74, 222, 128, 0.09);
    --tx-callout-example: #c084fc;
    --tx-callout-example-bg: rgba(192, 132, 252, 0.09);
    --tx-callout-quote: #969ba6;
    --tx-callout-quote-bg: rgba(150, 155, 166, 0.09);
  }
}
* { box-sizing: border-box; }
body {
  margin: 0;
  padding: 0;
  background: var(--tx-bg);
  color: var(--tx-fg);
  font-family: var(--tx-font-body);
  font-size: 16px;
  line-height: var(--tx-leading-body);
  -webkit-font-smoothing: antialiased;
  text-rendering: optimizeLegibility;
}
body.tx-shell-post {
  background: var(--tx-canvas);
}
a {
  color: var(--tx-accent);
  text-decoration: none;
}
a:hover {
  color: var(--tx-accent-hover);
  text-decoration: underline;
  text-underline-offset: 0.2em;
}
h1, h2, h3, h4, h5, h6 {
  color: var(--tx-fg);
  line-height: 1.32;
  letter-spacing: -0.015em;
  font-weight: 650;
}
h1 {
  font-size: clamp(1.75rem, 2.8vw, 2.25rem);
  margin: 0 0 1rem;
}
h2 {
  font-size: 1.4rem;
  margin: 2.15rem 0 0.85rem;
  padding-bottom: 0.35rem;
  border-bottom: 1px solid var(--tx-border);
}
h3 {
  font-size: 1.15rem;
  margin: 1.6rem 0 0.65rem;
}
p {
  margin: 0.85rem 0;
}
hr {
  border: 0;
  border-top: 1px solid var(--tx-border);
  margin: 2rem 0;
}

/* Frosted sticky topbar shared by all shells */
.tx-topbar {
  position: sticky;
  top: 0;
  z-index: 40;
  min-height: var(--tx-topbar-h);
  background: var(--tx-topbar-bg);
  backdrop-filter: saturate(180%) blur(12px);
  -webkit-backdrop-filter: saturate(180%) blur(12px);
  border-bottom: 1px solid var(--tx-border);
}
.tx-nav.tx-topbar-inner {
  margin: 0 auto;
  padding: 0.55rem 1.25rem;
  max-width: 72rem;
  min-height: var(--tx-topbar-h);
  font-family: var(--tx-font-sans);
  font-size: 0.9rem;
  color: var(--tx-muted);
  display: flex;
  flex-wrap: wrap;
  justify-content: space-between;
  align-items: center;
  gap: 0.5rem 1rem;
}
.tx-shell-home .tx-topbar-inner {
  max-width: 60rem;
}
.tx-shell-book .tx-topbar-inner {
  max-width: none;
  padding: 0.5rem 1rem;
}
.tx-shell-graph .tx-topbar-inner {
  max-width: 82rem;
}
.tx-topbar-left, .tx-brand {
  display: inline-flex;
  align-items: center;
  gap: 0.6rem;
  min-width: 0;
}
.tx-brand-title {
  color: var(--tx-fg);
  font-weight: 650;
  font-size: 0.98rem;
  letter-spacing: -0.01em;
}
.tx-brand-title:hover {
  color: var(--tx-accent);
  text-decoration: none;
}
.tx-logo {
  height: 1.65rem;
  width: auto;
  display: block;
}
.tx-breadcrumb {
  color: var(--tx-muted);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.tx-breadcrumb a {
  color: var(--tx-muted);
}
.tx-breadcrumb a:hover {
  color: var(--tx-accent);
}
.tx-nav-links {
  display: inline-flex;
  align-items: center;
  gap: 1.1rem;
}
.tx-nav-links a {
  color: var(--tx-muted);
  font-weight: 500;
}
.tx-nav-links a:hover,
.tx-nav-links a.is-active {
  color: var(--tx-accent);
  text-decoration: none;
}
.tx-nav-links a.is-active {
  font-weight: 620;
}
.tx-nav-tools {
  display: inline-flex;
  align-items: center;
  gap: 0.45rem;
  margin-left: auto;
}
.tx-graph-link,
.tx-search-trigger,
.tx-font-toggle,
.tx-theme-toggle,
.tx-sidebar-toggle {
  font-family: var(--tx-font-sans);
  font-size: 0.84rem;
  line-height: 1.25;
  padding: 0.32rem 0.62rem;
  border: 1px solid var(--tx-border);
  border-radius: 6px;
  background: transparent;
  color: var(--tx-fg);
  cursor: pointer;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  text-decoration: none;
  transition: border-color 0.15s ease, color 0.15s ease, background-color 0.15s ease;
}
.tx-sidebar-toggle {
  padding: 0.34rem 0.46rem;
  color: var(--tx-muted);
}
.tx-graph-link:hover,
.tx-search-trigger:hover,
.tx-font-toggle:hover,
.tx-theme-toggle:hover,
.tx-sidebar-toggle:hover {
  border-color: var(--tx-accent);
  color: var(--tx-accent);
  background: var(--tx-accent-soft);
  text-decoration: none;
}
.tx-graph-link:focus-visible,
.tx-search-trigger:focus-visible,
.tx-font-toggle:focus-visible,
.tx-theme-toggle:focus-visible,
.tx-sidebar-toggle:focus-visible {
  outline: 2px solid var(--tx-accent);
  outline-offset: 2px;
}

/* Shell 1: Homepage (davidsunok-inspired flat editorial personal site) */
main.tx-home {
  max-width: 60rem;
  margin: 0 auto;
  padding: 2.5rem 1.25rem 4rem;
}
.tx-home .tx-banner {
  width: 100%;
  max-height: 11rem;
  object-fit: cover;
  border-radius: 8px;
  border: 1px solid var(--tx-border);
  margin-bottom: 1.75rem;
  display: block;
}
:root[data-theme="dark"] .tx-home .tx-banner {
  filter: brightness(0.82) contrast(1.06);
  opacity: 0.92;
}
@media (prefers-color-scheme: dark) {
  :root:not([data-theme]) .tx-home .tx-banner {
    filter: brightness(0.82) contrast(1.06);
    opacity: 0.92;
  }
}
.tx-home-hero h1 {
  font-size: clamp(2rem, 3.8vw, 2.75rem);
  font-weight: 700;
  letter-spacing: -0.025em;
  margin: 0 0 0.55rem;
}
.tx-home-desc {
  font-size: 1.08rem;
  color: var(--tx-muted);
  max-width: 44rem;
  margin: 0;
}
.tx-profile {
  display: flex;
  flex-direction: row-reverse;
  justify-content: space-between;
  align-items: flex-start;
  gap: 2rem;
  margin: 1.75rem 0 0;
  padding: 1.6rem 0 0;
  border-top: 1px solid var(--tx-border);
  background: transparent;
}
.tx-profile > div {
  flex: 1 1 auto;
  min-width: 0;
}
.tx-profile p {
  margin: 0.25rem 0;
}
.tx-profile-name {
  font-size: 1.2rem;
  font-weight: 650;
  color: var(--tx-fg);
}
.tx-profile-bio {
  color: var(--tx-muted);
  max-width: 42rem;
}
.tx-avatar {
  width: 5.5rem;
  height: 5.5rem;
  border-radius: 50%;
  object-fit: cover;
  flex: 0 0 auto;
  border: 1px solid var(--tx-border);
  background: var(--tx-surface);
}
.tx-links {
  list-style: none;
  padding: 0;
  margin: 0.75rem 0 0;
  display: flex;
  flex-wrap: wrap;
  gap: 0.45rem 1.15rem;
  font-family: var(--tx-font-sans);
  font-size: 0.92rem;
}
.tx-home-portals {
  margin-top: 2.5rem;
  padding-top: 1.75rem;
  border-top: 1px solid var(--tx-border);
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(12.5rem, 1fr));
  gap: 0.9rem;
}
.tx-portal-card {
  display: flex;
  flex-direction: column;
  gap: 0.3rem;
  padding: 1rem 1.1rem;
  border: 1px solid var(--tx-border);
  border-radius: 8px;
  background: var(--tx-surface);
  color: var(--tx-fg);
  font-family: var(--tx-font-sans);
  transition: border-color 0.15s ease, background-color 0.15s ease;
}
.tx-portal-card:hover {
  border-color: var(--tx-accent);
  background: var(--tx-accent-soft);
  text-decoration: none;
}
.tx-portal-title {
  font-size: 1.02rem;
  font-weight: 650;
  color: var(--tx-fg);
}
.tx-portal-card:hover .tx-portal-title {
  color: var(--tx-accent);
}
.tx-portal-meta {
  font-size: 0.84rem;
  color: var(--tx-muted);
  font-variant-numeric: tabular-nums;
}
.tx-home-section {
  margin-top: 2.75rem;
  padding-top: 1.5rem;
  border-top: 1px solid var(--tx-border);
}
.tx-section-head {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 1rem;
  margin-bottom: 1.1rem;
}
.tx-home-section > h2,
.tx-section-head > h2 {
  border-bottom: 0;
  padding-bottom: 0;
  margin: 0;
  font-size: 1.28rem;
  font-weight: 650;
}
.tx-section-more {
  font-family: var(--tx-font-sans);
  font-size: 0.86rem;
  color: var(--tx-muted);
}
.tx-section-more:hover {
  color: var(--tx-accent);
  text-decoration: none;
}
.tx-reading-stats {
  color: var(--tx-muted);
  font-family: var(--tx-font-sans);
  font-size: 0.83rem;
  font-variant-numeric: tabular-nums;
  margin: 0.2rem 0 0.4rem;
}
.tx-sidebar-quicklinks {
  display: flex;
  justify-content: center;
  gap: 0.65rem;
  margin: 0.7rem 0 0.4rem;
  font-size: 0.83rem;
}
.tx-sidebar-quicklinks a {
  padding: 0.2rem 0.6rem;
  border: 1px solid var(--tx-border);
  border-radius: 999px;
  color: var(--tx-muted);
}
.tx-sidebar-quicklinks a:hover {
  border-color: var(--tx-accent);
  color: var(--tx-accent);
  background: var(--tx-accent-soft);
  text-decoration: none;
}
.tx-blog-feed {
  display: flex;
  flex-direction: column;
  gap: 1.15rem;
}
.tx-feed-card {
  padding: 1.5rem clamp(1.15rem, 3vw, 2.25rem);
}
.tx-feed-card > h2 {
  margin: 0 0 0.35rem;
  padding-bottom: 0;
  border-bottom: 0;
  font-size: 1.32rem;
}
.tx-tags a {
  color: inherit;
  text-decoration: none;
}
.tx-tags a:hover {
  text-decoration: none;
}
.tx-archive-group {
  margin-top: 1.75rem;
}
.tx-archive-group:first-of-type {
  margin-top: 1.25rem;
}
.tx-archive-year {
  font-size: 1.2rem;
  font-variant-numeric: tabular-nums;
  margin: 0 0 0.65rem;
  padding-bottom: 0.35rem;
  border-bottom: 1px solid var(--tx-border);
}
.tx-archive-list {
  list-style: none;
  margin: 0;
  padding: 0;
}
.tx-archive-row {
  display: grid;
  grid-template-columns: 6.5rem minmax(0, 1fr);
  gap: 0.75rem 1rem;
  align-items: baseline;
  padding: 0.65rem 0;
  border-bottom: 1px solid var(--tx-border);
}
.tx-archive-row:last-child {
  border-bottom: 0;
}
.tx-archive-date {
  font-family: var(--tx-font-mono);
  font-size: 0.84rem;
  font-variant-numeric: tabular-nums;
  color: var(--tx-muted);
}
.tx-archive-body {
  min-width: 0;
}
.tx-archive-updated {
  display: inline-block;
  margin-left: 0.65rem;
  font-size: 0.8rem;
  color: var(--tx-muted);
}
.tx-tag-cloud {
  display: flex;
  flex-wrap: wrap;
  gap: 0.55rem;
  margin: 1rem 0 2rem;
  padding-bottom: 1.25rem;
  border-bottom: 1px solid var(--tx-border);
}
.tx-tag-pill {
  display: inline-flex;
  align-items: center;
  gap: 0.4rem;
  padding: 0.28rem 0.72rem;
  border: 1px solid var(--tx-chip-border);
  border-radius: 999px;
  background: var(--tx-accent-soft);
  color: var(--tx-accent);
  font-family: var(--tx-font-sans);
  font-size: 0.86rem;
  font-weight: 550;
}
.tx-tag-pill:hover {
  border-color: var(--tx-accent);
  text-decoration: none;
}
.tx-tag-count {
  font-size: 0.76rem;
  font-variant-numeric: tabular-nums;
  color: var(--tx-muted);
}
.tx-tag-section {
  margin-top: 1.75rem;
}
.tx-tag-section > h2 {
  font-size: 1.18rem;
  margin: 0 0 0.55rem;
}
.tx-tag-kind {
  display: inline-block;
  font-family: var(--tx-font-sans);
  font-size: 0.74rem;
  font-weight: 560;
  line-height: 1.3;
  padding: 0.1rem 0.48rem;
  border-radius: 4px;
  border: 1px solid var(--tx-border);
  background: var(--tx-surface);
  color: var(--tx-muted);
}
.tx-tag-kind-book {
  border-color: var(--tx-chip-border);
  background: var(--tx-accent-soft);
  color: var(--tx-accent);
}
.tx-tag-kind-chapter {
  border-color: var(--tx-chip-border);
  color: var(--tx-accent);
}
.tx-tag-context {
  display: inline-block;
  margin-left: 0.5rem;
  font-size: 0.84rem;
  color: var(--tx-muted);
}
.tx-chapter-tags {
  margin: -0.35rem 0 1.2rem;
}
.tx-about-page .tx-about-article > h1 {
  margin-bottom: 1.1rem;
}
.tx-books, .tx-articles {
  list-style: none;
  margin: 0;
  padding: 0;
}
.tx-home-item {
  padding: 1rem 0;
  border-top: 1px solid var(--tx-border);
}
.tx-home-item:first-child {
  border-top: 0;
  padding-top: 0.25rem;
}
.tx-entry {
  display: inline-block;
  font-size: 1.1rem;
  font-weight: 620;
  color: var(--tx-fg);
  letter-spacing: -0.01em;
}
.tx-entry:hover {
  color: var(--tx-accent);
  text-decoration: none;
}
.tx-home .tx-entry img {
  max-width: 100%;
  max-height: 11rem;
  border-radius: 6px;
  margin-bottom: 0.55rem;
  display: block;
}
.tx-cover {
  max-width: 100%;
  max-height: 20rem;
  border-radius: 8px;
  margin-bottom: 1rem;
  display: block;
}
.tx-subtitle {
  font-size: 1.04rem;
  color: var(--tx-fg);
  opacity: 0.88;
  margin: 0.25rem 0;
}
.tx-meta, .tx-description {
  color: var(--tx-muted);
  margin: 0.3rem 0;
  font-size: 0.92rem;
}
.tx-meta time {
  font-family: var(--tx-font-mono);
  font-size: 0.84rem;
  font-variant-numeric: tabular-nums;
}
.tx-tags {
  list-style: none;
  padding: 0;
  margin: 0.45rem 0;
  display: flex;
  flex-wrap: wrap;
  gap: 0.35rem;
}
.tx-tags li {
  font-family: var(--tx-font-sans);
  font-size: 0.78rem;
  padding: 0.1rem 0.55rem;
  border: 1px solid var(--tx-chip-border);
  border-radius: 999px;
  background: var(--tx-accent-soft);
  color: var(--tx-accent);
}

/* Shell 2: Blog post (NexT.Gemini two-column refined card style) */
.tx-post-layout {
  max-width: 72rem;
  margin: 0 auto;
  padding: 1.75rem 1.25rem 3.5rem;
  display: grid;
  grid-template-columns: 16.5rem minmax(0, 1fr);
  gap: 1.5rem;
  align-items: start;
}
.tx-post-sidebar {
  position: sticky;
  top: calc(var(--tx-topbar-h) + 1.25rem);
  max-height: calc(100vh - var(--tx-topbar-h) - 2.5rem);
  overflow-y: auto;
}
.tx-post-sidebar-card {
  background: var(--tx-card);
  border: 1px solid var(--tx-border);
  border-radius: 8px;
  box-shadow: var(--tx-shadow-card);
  padding: 0.95rem 1rem 1.1rem;
  font-family: var(--tx-font-sans);
}
.tx-sidebar-tabs {
  display: grid;
  grid-template-columns: 1fr 1fr;
  border-bottom: 1px solid var(--tx-border);
  margin-bottom: 0.85rem;
}
.tx-sidebar-tab {
  font: inherit;
  font-size: 0.86rem;
  font-weight: 550;
  padding: 0.42rem 0.5rem 0.55rem;
  border: 0;
  border-bottom: 2px solid transparent;
  margin-bottom: -1px;
  background: transparent;
  color: var(--tx-muted);
  cursor: pointer;
}
.tx-sidebar-tab:hover {
  color: var(--tx-fg);
}
.tx-sidebar-tab.is-active {
  color: var(--tx-accent);
  border-bottom-color: var(--tx-accent);
}
.tx-sidebar-panel[hidden] {
  display: none;
}
.tx-post-sidebar .tx-outline {
  margin: 0;
  padding: 0;
  background: transparent;
  border: 0;
  font-size: 0.87rem;
}
.tx-post-sidebar .tx-outline-title {
  display: none;
}
.tx-post-sidebar .tx-outline ul {
  list-style: none;
  margin: 0;
  padding: 0;
}
.tx-post-sidebar .tx-outline li {
  margin: 0.15rem 0;
}
.tx-post-sidebar .tx-outline li[data-level="3"] {
  padding-left: 0.8rem;
}
.tx-post-sidebar .tx-outline li[data-level="4"] {
  padding-left: 1.5rem;
}
.tx-post-sidebar .tx-outline a {
  display: block;
  padding: 0.24rem 0.5rem;
  border-left: 2px solid transparent;
  border-radius: 0 4px 4px 0;
  color: var(--tx-muted);
  line-height: 1.4;
}
.tx-post-sidebar .tx-outline a:hover,
.tx-post-sidebar .tx-outline a.is-active {
  color: var(--tx-accent);
  border-left-color: var(--tx-accent);
  background: var(--tx-accent-soft);
  text-decoration: none;
}
.tx-outline-empty {
  color: var(--tx-muted);
  font-size: 0.85rem;
  margin: 0.25rem 0;
}
.tx-sidebar-overview {
  text-align: center;
  padding: 0.25rem 0.15rem;
}
.tx-sidebar-overview .tx-avatar {
  width: 4.75rem;
  height: 4.75rem;
  border-radius: 50%;
  margin: 0 auto 0.6rem;
  display: block;
}
.tx-sidebar-overview .tx-profile-name {
  font-size: 1.02rem;
  margin: 0.15rem 0;
}
.tx-sidebar-overview .tx-profile-bio {
  font-size: 0.84rem;
  margin: 0.25rem 0 0.75rem;
  color: var(--tx-muted);
  text-wrap: balance;
}
.tx-site-stats {
  display: flex;
  justify-content: center;
  gap: 1.15rem;
  margin: 0.75rem 0;
  padding: 0.65rem 0;
  border-top: 1px solid var(--tx-border);
  border-bottom: 1px solid var(--tx-border);
}
.tx-site-stats > div {
  display: flex;
  flex-direction: column-reverse;
  align-items: center;
}
.tx-site-stats dt {
  font-size: 0.75rem;
  color: var(--tx-muted);
}
.tx-site-stats dd {
  margin: 0;
  font-size: 1.02rem;
  font-weight: 650;
  font-variant-numeric: tabular-nums;
  color: var(--tx-fg);
}
.tx-sidebar-overview .tx-links {
  justify-content: center;
  gap: 0.4rem 0.85rem;
  font-size: 0.84rem;
}
main.tx-post-main {
  min-width: 0;
  max-width: none;
  margin: 0;
}
main.tx-post-bib-main {
  max-width: 52rem;
  margin: 1.75rem auto 3.5rem;
  padding: 0 1.25rem;
}
.tx-post-card {
  background: var(--tx-card);
  border: 1px solid var(--tx-border);
  border-radius: 8px;
  box-shadow: var(--tx-shadow-card);
  padding: 2.1rem clamp(1.25rem, 3.6vw, 3rem);
}

/* Shell 3: Book reader (mdBook-inspired flat shell with collapsible resizable sidebar) */
.tx-book-shell {
  display: flex;
  align-items: stretch;
  min-height: calc(100vh - var(--tx-topbar-h));
}
.tx-book-sidebar {
  position: sticky;
  top: var(--tx-topbar-h);
  height: calc(100vh - var(--tx-topbar-h));
  width: var(--tx-sidebar-w);
  flex: 0 0 var(--tx-sidebar-w);
  background: var(--tx-sidebar-bg);
  border-right: 1px solid var(--tx-border);
  display: flex;
  flex-direction: column;
  font-family: var(--tx-font-sans);
  font-size: 0.88rem;
  transition: width 0.16s ease, flex-basis 0.16s ease, opacity 0.16s ease;
}
body.tx-sidebar-resizing .tx-book-sidebar {
  transition: none;
  user-select: none;
}
@media (min-width: 961px) {
  :root[data-sidebar="collapsed"] .tx-book-sidebar {
    width: 0;
    flex-basis: 0;
    border-right-width: 0;
    opacity: 0;
    overflow: hidden;
    pointer-events: none;
  }
}
.tx-sidebar-inner {
  flex: 1 1 auto;
  overflow-y: auto;
  padding: 1rem 0.8rem 2rem;
}
.tx-sidebar-head {
  padding: 0.2rem 0.45rem 0.75rem;
  margin-bottom: 0.65rem;
  border-bottom: 1px solid var(--tx-border);
}
.tx-sidebar-book-title {
  display: block;
  font-weight: 650;
  font-size: 0.94rem;
  color: var(--tx-fg);
}
.tx-sidebar-book-title.is-active,
.tx-sidebar-book-title:hover {
  color: var(--tx-accent);
  text-decoration: none;
}
.tx-sidebar-tree,
.tx-sidebar-chapters,
.tx-sidebar-sections {
  list-style: none;
  margin: 0;
  padding: 0;
}
.tx-sidebar-part {
  margin: 0.9rem 0 0.35rem;
}
.tx-sidebar-part:first-child {
  margin-top: 0.2rem;
}
.tx-sidebar-part-link {
  display: block;
  padding: 0.25rem 0.5rem;
  font-weight: 650;
  font-size: 0.82rem;
  color: var(--tx-muted);
  letter-spacing: 0.01em;
}
.tx-sidebar-part-link:hover,
.tx-sidebar-part-link.is-active {
  color: var(--tx-accent);
  text-decoration: none;
}
.tx-sidebar-link,
.tx-sidebar-sec-link {
  display: block;
  padding: 0.32rem 0.55rem;
  margin: 0.1rem 0;
  border-left: 3px solid transparent;
  border-radius: 0 5px 5px 0;
  color: var(--tx-fg);
  line-height: 1.4;
}
.tx-sidebar-sec-link {
  padding-left: 1.25rem;
  font-size: 0.84rem;
  color: var(--tx-muted);
}
.tx-sidebar-num {
  margin-right: 0.35rem;
  font-variant-numeric: tabular-nums;
  color: var(--tx-muted);
}
.tx-sidebar-link:hover,
.tx-sidebar-sec-link:hover {
  background: var(--tx-accent-soft);
  color: var(--tx-accent);
  text-decoration: none;
}
.tx-sidebar-link.is-active,
.tx-sidebar-sec-link.is-active {
  border-left-color: var(--tx-accent);
  background: var(--tx-accent-soft);
  color: var(--tx-accent);
  font-weight: 600;
}
.tx-sidebar-foot {
  margin-top: 1.15rem;
  padding-top: 0.75rem;
  border-top: 1px solid var(--tx-border);
  display: flex;
  flex-direction: column;
  gap: 0.15rem;
}
.tx-sidebar-resizer {
  position: absolute;
  top: 0;
  right: -3px;
  width: 7px;
  height: 100%;
  cursor: col-resize;
  z-index: 5;
}
.tx-sidebar-resizer:hover,
.tx-sidebar-resizer:focus-visible,
body.tx-sidebar-resizing .tx-sidebar-resizer {
  background: var(--tx-accent);
  opacity: 0.35;
  outline: none;
}
.tx-sidebar-backdrop {
  position: fixed;
  inset: var(--tx-topbar-h) 0 0 0;
  background: rgba(15, 23, 42, 0.42);
  z-index: 45;
}
.tx-sidebar-backdrop[hidden] {
  display: none;
}
.tx-book-content {
  flex: 1 1 auto;
  min-width: 0;
}
main.tx-book-main {
  max-width: 48rem;
  margin: 0 auto;
  padding: 2.2rem clamp(1.25rem, 4vw, 3rem) 4rem;
}
main.tx-graph-main {
  max-width: 82rem;
  margin: 0 auto;
  padding: 1.5rem 1.25rem 3.5rem;
}

/* Footer & floating Back-to-top with scroll progress */
.tx-footer {
  max-width: 60rem;
  margin: 2.5rem auto 1.75rem;
  padding: 1.15rem 1.25rem 0;
  border-top: 1px solid var(--tx-border);
  color: var(--tx-muted);
  font-family: var(--tx-font-sans);
  font-size: 0.86rem;
  text-align: center;
}
.tx-back-to-top {
  position: fixed;
  right: 1.35rem;
  bottom: 1.35rem;
  z-index: 35;
  display: inline-flex;
  align-items: center;
  gap: 0.3rem;
  padding: 0.42rem 0.72rem;
  border: 1px solid var(--tx-border);
  border-radius: 999px;
  background: var(--tx-card);
  color: var(--tx-muted);
  box-shadow: var(--tx-shadow-float);
  font-family: var(--tx-font-sans);
  font-size: 0.8rem;
  font-variant-numeric: tabular-nums;
  cursor: pointer;
  transition: border-color 0.15s ease, color 0.15s ease;
}
.tx-back-to-top[hidden] {
  display: none;
}
.tx-back-to-top:hover,
.tx-back-to-top:focus-visible {
  border-color: var(--tx-accent);
  color: var(--tx-accent);
  outline: none;
}

/* Responsive layouts */
@media (max-width: 960px) {
  .tx-post-layout {
    grid-template-columns: minmax(0, 1fr);
    padding: 1rem 0.85rem 2.75rem;
    gap: 1rem;
  }
  .tx-post-sidebar {
    position: static;
    max-height: none;
  }
  .tx-post-card {
    padding: 1.5rem 1.15rem;
  }
  .tx-book-sidebar {
    position: fixed;
    left: 0;
    top: var(--tx-topbar-h);
    height: calc(100vh - var(--tx-topbar-h));
    width: min(82vw, 300px);
    z-index: 50;
    transform: translateX(-102%);
    box-shadow: var(--tx-shadow-float);
    transition: transform 0.2s ease;
  }
  body.tx-sidebar-mobile-open .tx-book-sidebar {
    transform: translateX(0);
  }
  .tx-sidebar-resizer {
    display: none;
  }
}
@media (max-width: 680px) {
  .tx-profile {
    flex-direction: column;
    gap: 1rem;
  }
  .tx-avatar {
    width: 4.75rem;
    height: 4.75rem;
  }
  .tx-nav.tx-topbar-inner {
    padding: 0.45rem 0.85rem;
  }
  .tx-back-to-top {
    right: 0.85rem;
    bottom: 0.85rem;
  }
}
@media (prefers-reduced-motion: reduce) {
  .tx-book-sidebar,
  .tx-graph-link,
  .tx-search-trigger,
  .tx-font-toggle,
  .tx-theme-toggle,
  .tx-sidebar-toggle,
  .tx-back-to-top {
    transition: none;
  }
}
@media print {
  .tx-topbar, .tx-book-sidebar, .tx-post-sidebar, .tx-back-to-top, .tx-sidebar-backdrop {
    display: none !important;
  }
}

.tx-env {
  margin: 1.35rem 0;
  padding: 0.9rem 1.15rem;
  border-left: 3px solid var(--tx-env-color, var(--tx-accent));
  background: var(--tx-env-tint, var(--tx-surface));
  border-radius: 0 6px 6px 0;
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
  font-weight: 680;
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
  margin: 1.15rem 0;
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
  padding-left: 1.25rem;
}
.tx-chapter-toc {
  margin: 1rem 0 1.65rem;
  padding: 0.85rem 1.1rem;
  background: var(--tx-surface);
  border: 1px solid var(--tx-border);
  border-radius: 6px;
  font-family: var(--tx-font-sans);
  font-size: 0.92rem;
}
.tx-chapter-toc ul {
  margin: 0;
}
.tx-outline {
  margin: 1rem 0 1.5rem;
  padding: 0.75rem 1rem;
  background: var(--tx-surface);
  border: 1px solid var(--tx-border);
  border-radius: 6px;
  font-size: 0.92rem;
}
.tx-outline-title {
  font-weight: 650;
  margin-bottom: 0.35rem;
}
.tx-pager {
  margin-top: 2.75rem;
  padding-top: 1.25rem;
  border-top: 1px solid var(--tx-border);
  display: flex;
  justify-content: space-between;
  align-items: stretch;
  gap: 1rem;
  font-family: var(--tx-font-sans);
  font-size: 0.94rem;
}
.tx-pager a {
  display: inline-flex;
  align-items: center;
  gap: 0.5rem;
  padding: 0.65rem 0.95rem;
  border: 1px solid var(--tx-border);
  border-radius: 7px;
  background: var(--tx-surface);
  color: var(--tx-fg);
  font-weight: 550;
  max-width: 48%;
  transition: border-color 0.15s ease, color 0.15s ease, background-color 0.15s ease;
}
.tx-pager a:hover {
  border-color: var(--tx-accent);
  color: var(--tx-accent);
  background: var(--tx-accent-soft);
  text-decoration: none;
}
.tx-pager-arrow {
  font-size: 1.2rem;
  line-height: 1;
  color: var(--tx-muted);
}
.tx-pager a:hover .tx-pager-arrow {
  color: var(--tx-accent);
}
.tx-ref.tx-unavailable { border-bottom-style: dashed; cursor: help; }
.tx-ref, .tx-cite {
  text-decoration: none;
  border-bottom: 1px dotted var(--tx-accent);
}
.tx-ref:hover, .tx-cite:hover {
  border-bottom-style: solid;
  text-decoration: none;
}
.tx-callout {
  --tx-callout-color: var(--tx-callout-note);
  --tx-callout-bg: var(--tx-callout-note-bg);
  margin: 1.15rem 0;
  border-left: 4px solid var(--tx-callout-color);
  border-radius: 6px;
  background: var(--tx-callout-bg);
  padding: 0.75rem 1rem;
}
.tx-callout-note { --tx-callout-color: var(--tx-callout-note); --tx-callout-bg: var(--tx-callout-note-bg); }
.tx-callout-tip { --tx-callout-color: var(--tx-callout-tip); --tx-callout-bg: var(--tx-callout-tip-bg); }
.tx-callout-info { --tx-callout-color: var(--tx-callout-info); --tx-callout-bg: var(--tx-callout-info-bg); }
.tx-callout-important { --tx-callout-color: var(--tx-callout-important); --tx-callout-bg: var(--tx-callout-important-bg); }
.tx-callout-warning { --tx-callout-color: var(--tx-callout-warning); --tx-callout-bg: var(--tx-callout-warning-bg); }
.tx-callout-danger { --tx-callout-color: var(--tx-callout-danger); --tx-callout-bg: var(--tx-callout-danger-bg); }
.tx-callout-question { --tx-callout-color: var(--tx-callout-question); --tx-callout-bg: var(--tx-callout-question-bg); }
.tx-callout-abstract { --tx-callout-color: var(--tx-callout-abstract); --tx-callout-bg: var(--tx-callout-abstract-bg); }
.tx-callout-success { --tx-callout-color: var(--tx-callout-success); --tx-callout-bg: var(--tx-callout-success-bg); }
.tx-callout-example { --tx-callout-color: var(--tx-callout-example); --tx-callout-bg: var(--tx-callout-example-bg); }
.tx-callout-quote { --tx-callout-color: var(--tx-callout-quote); --tx-callout-bg: var(--tx-callout-quote-bg); }
.tx-callout-title {
  display: flex;
  align-items: center;
  gap: 0.45rem;
  font-weight: 700;
  color: var(--tx-callout-color);
  line-height: 1.45;
  list-style: none;
}
.tx-callout-title::-webkit-details-marker { display: none; }
details.tx-callout > summary.tx-callout-title {
  cursor: pointer;
  border-radius: 4px;
}
details.tx-callout > summary.tx-callout-title:focus-visible {
  outline: 2px solid var(--tx-callout-color);
  outline-offset: 2px;
}
.tx-callout-icon {
  display: inline-flex;
  align-items: center;
  flex-shrink: 0;
}
.tx-callout-title-text {
  flex: 1 1 auto;
  min-width: 0;
}
.tx-callout-fold-indicator {
  display: inline-block;
  width: 0.5rem;
  height: 0.5rem;
  margin-left: auto;
  border-right: 2px solid currentColor;
  border-bottom: 2px solid currentColor;
  transform: rotate(-45deg);
  transition: transform 0.16s ease;
  flex-shrink: 0;
}
details.tx-callout[open] > summary .tx-callout-fold-indicator {
  transform: rotate(45deg);
}
.tx-callout-body {
  margin-top: 0.5rem;
  color: var(--tx-fg);
}
.tx-callout-body > :first-child { margin-top: 0; }
.tx-callout-body > :last-child { margin-bottom: 0; }
.tx-callout-body .tx-callout { margin: 0.75rem 0; }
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
  scroll-margin-top: calc(var(--tx-topbar-h) + 1.25rem);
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
.tx-graph-settings summary {
  cursor: pointer;
  font-weight: 600;
  font-size: 0.94rem;
  list-style-position: inside;
}
.tx-graph-controls {
  display: flex;
  flex-direction: column;
  gap: 0.55rem;
  margin-top: 0.65rem;
  font-size: 0.85rem;
}
.tx-graph-controls label {
  display: flex;
  flex-direction: column;
  gap: 0.2rem;
}
.tx-graph-controls label span {
  display: flex;
  justify-content: space-between;
  align-items: center;
  color: var(--tx-muted);
}
.tx-graph-controls output {
  font-variant-numeric: tabular-nums;
  color: var(--tx-fg);
}
.tx-graph-controls input[type="range"] {
  width: 100%;
  accent-color: var(--tx-accent);
}
.tx-graph-controls label.tx-graph-toggle {
  flex-direction: row;
  align-items: center;
  gap: 0.45rem;
}
.tx-graph-reset-btn {
  align-self: flex-start;
  font: inherit;
  font-size: 0.84rem;
  padding: 0.28rem 0.65rem;
  border: 1px solid var(--tx-border);
  border-radius: 4px;
  background: var(--tx-bg);
  color: var(--tx-fg);
  cursor: pointer;
}
.tx-graph-reset-btn:hover {
  border-color: var(--tx-accent);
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
table.tx-table.tx-table-normal {
  border: 1px solid var(--tx-border-strong);
}
table.tx-table.tx-table-normal th,
table.tx-table.tx-table-normal td {
  border: 1px solid var(--tx-border-strong);
}
table.tx-table.tx-table-normal thead th {
  background: var(--tx-table-head-bg);
  font-weight: 600;
  border-bottom: 1px solid var(--tx-border-strong);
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

const TEXEL_JS: &str = r##"(function () {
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

  function initBookSidebar() {
    var sidebar = document.getElementById('tx-book-sidebar');
    if (!sidebar) return;
    var root = document.documentElement;
    var body = document.body;
    var toggles = Array.prototype.slice.call(document.querySelectorAll('.tx-sidebar-toggle'));
    var backdrop = document.querySelector('.tx-sidebar-backdrop');
    var resizer = sidebar.querySelector('.tx-sidebar-resizer');
    var COLLAPSE_KEY = 'texel-sidebar-collapsed';
    var WIDTH_KEY = 'texel-sidebar-width';
    var mqMobile = window.matchMedia ? window.matchMedia('(max-width: 960px)') : null;
    function isMobile() { return !!(mqMobile && mqMobile.matches); }

    function syncAria() {
      var expanded = isMobile()
        ? body.classList.contains('tx-sidebar-mobile-open')
        : root.getAttribute('data-sidebar') !== 'collapsed';
      toggles.forEach(function (btn) {
        btn.setAttribute('aria-expanded', expanded ? 'true' : 'false');
      });
      if (backdrop) {
        backdrop.hidden = !(isMobile() && body.classList.contains('tx-sidebar-mobile-open'));
      }
    }

    function setMobileOpen(open) {
      body.classList.toggle('tx-sidebar-mobile-open', open);
      syncAria();
    }

    toggles.forEach(function (btn) {
      btn.addEventListener('click', function () {
        if (isMobile()) {
          setMobileOpen(!body.classList.contains('tx-sidebar-mobile-open'));
          return;
        }
        var nextCollapsed = root.getAttribute('data-sidebar') !== 'collapsed';
        root.setAttribute('data-sidebar', nextCollapsed ? 'collapsed' : 'open');
        try { window.localStorage.setItem(COLLAPSE_KEY, nextCollapsed ? 'true' : 'false'); } catch (_e) { /* ignore */ }
        syncAria();
      });
    });

    if (backdrop) {
      backdrop.addEventListener('click', function () { setMobileOpen(false); });
    }
    sidebar.addEventListener('click', function (ev) {
      if (isMobile() && ev.target && ev.target.closest && ev.target.closest('a[href]')) {
        setMobileOpen(false);
      }
    });
    document.addEventListener('keydown', function (ev) {
      if (ev.key === 'Escape' && body.classList.contains('tx-sidebar-mobile-open')) {
        setMobileOpen(false);
      }
    });
    if (mqMobile && mqMobile.addEventListener) {
      mqMobile.addEventListener('change', function () {
        if (!isMobile()) setMobileOpen(false);
        syncAria();
      });
    }

    function setWidth(px) {
      var clamped = Math.max(210, Math.min(420, Math.round(px)));
      root.style.setProperty('--tx-sidebar-w', clamped + 'px');
      try { window.localStorage.setItem(WIDTH_KEY, String(clamped)); } catch (_e) { /* ignore */ }
    }

    if (resizer) {
      var dragging = null;
      resizer.addEventListener('pointerdown', function (ev) {
        if (isMobile() || ev.button !== 0) return;
        dragging = { id: ev.pointerId, startX: ev.clientX, startW: sidebar.getBoundingClientRect().width };
        body.classList.add('tx-sidebar-resizing');
        if (resizer.setPointerCapture) resizer.setPointerCapture(ev.pointerId);
        ev.preventDefault();
      });
      resizer.addEventListener('pointermove', function (ev) {
        if (!dragging || dragging.id !== ev.pointerId) return;
        setWidth(dragging.startW + (ev.clientX - dragging.startX));
      });
      function endDrag(ev) {
        if (!dragging || (ev && dragging.id !== ev.pointerId)) return;
        dragging = null;
        body.classList.remove('tx-sidebar-resizing');
      }
      resizer.addEventListener('pointerup', endDrag);
      resizer.addEventListener('pointercancel', endDrag);
      resizer.addEventListener('lostpointercapture', endDrag);
      resizer.addEventListener('keydown', function (ev) {
        if (isMobile()) return;
        var cur = sidebar.getBoundingClientRect().width;
        if (ev.key === 'ArrowRight') { setWidth(cur + 16); ev.preventDefault(); }
        else if (ev.key === 'ArrowLeft') { setWidth(cur - 16); ev.preventDefault(); }
      });
    }

    syncAria();
  }

  function initPostSidebarTabs() {
    var sidebar = document.querySelector('.tx-post-sidebar');
    if (!sidebar) return;
    var tabs = Array.prototype.slice.call(sidebar.querySelectorAll('.tx-sidebar-tab'));
    var panels = Array.prototype.slice.call(sidebar.querySelectorAll('.tx-sidebar-panel'));
    function activate(name) {
      tabs.forEach(function (t) {
        var active = t.dataset.tab === name;
        t.classList.toggle('is-active', active);
        t.setAttribute('aria-selected', active ? 'true' : 'false');
      });
      panels.forEach(function (p) {
        p.hidden = p.dataset.panel !== name;
      });
    }
    tabs.forEach(function (tab) {
      tab.addEventListener('click', function () {
        if (tab.dataset.tab) activate(tab.dataset.tab);
      });
    });

    var outlineLinks = Array.prototype.slice.call(sidebar.querySelectorAll('.tx-outline a[href^="#"]'));
    if (outlineLinks.length === 0) return;
    var targets = outlineLinks.map(function (a) {
      var id = decodeHashId(a.getAttribute('href'));
      return { link: a, el: id ? document.getElementById(id) : null };
    }).filter(function (pair) { return !!pair.el; });
    if (targets.length === 0) return;

    function updateSpy() {
      var active = targets[0];
      var offset = 110;
      for (var i = 0; i < targets.length; i += 1) {
        if (targets[i].el.getBoundingClientRect().top <= offset) {
          active = targets[i];
        } else {
          break;
        }
      }
      targets.forEach(function (pair) {
        pair.link.classList.toggle('is-active', pair === active);
      });
    }
    window.addEventListener('scroll', updateSpy, { passive: true });
    updateSpy();
  }

  function initBackToTop() {
    var btn = document.querySelector('.tx-back-to-top');
    if (!btn) return;
    var pctEl = btn.querySelector('.tx-btt-pct');
    function update() {
      var doc = document.documentElement;
      var maxScroll = Math.max(0, doc.scrollHeight - window.innerHeight);
      var y = window.scrollY || doc.scrollTop || 0;
      if (maxScroll < 200 || y < 140) {
        btn.hidden = true;
        return;
      }
      btn.hidden = false;
      var pct = Math.max(0, Math.min(100, Math.round((y / maxScroll) * 100)));
      if (pctEl) pctEl.textContent = pct + '%';
    }
    btn.addEventListener('click', function () {
      var reduced = window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
      window.scrollTo({ top: 0, behavior: reduced ? 'auto' : 'smooth' });
    });
    window.addEventListener('scroll', update, { passive: true });
    window.addEventListener('resize', update, { passive: true });
    update();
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
    initBookSidebar();
    initPostSidebarTabs();
    initBackToTop();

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
"##;

const GRAPH_JS: &str = r#"(function () {
  function initGraph() {
    var canvas = document.getElementById('tx-graph-canvas');
    var graph = window.TEXEL_GRAPH;
    if (!canvas || !graph || typeof window.texelCreateGraph !== 'function') {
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

    var renderer = window.texelCreateGraph(canvas, function (id) {
      renderPreview(id);
    }, function (id) {
      var node = nodesById[id];
      if (node && node.href) window.location.href = node.href;
    });
    window.texelGraph = renderer;

    function renderPreview(id) {
      selectedId = id;
      renderer.select(id);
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
      renderer.setGraph(sub);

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

    [modeEl, focusEl, depthEl, kindEl, relEl, partEl, containsEl].forEach(function (el) {
      el.addEventListener('change', refresh);
    });
    searchEl.addEventListener('input', refresh);

    document.getElementById('tx-graph-zoom-in').addEventListener('click', function () {
      renderer.zoomBy(1.25);
    });
    document.getElementById('tx-graph-zoom-out').addEventListener('click', function () {
      renderer.zoomBy(1 / 1.25);
    });
    document.getElementById('tx-graph-fit').addEventListener('click', function () {
      renderer.fit();
    });

    var centerEl = document.getElementById('tx-graph-center');
    var repelEl = document.getElementById('tx-graph-repel');
    var linkEl = document.getElementById('tx-graph-link');
    var distEl = document.getElementById('tx-graph-distance');
    var arrowsEl = document.getElementById('tx-graph-arrows');
    var resetEl = document.getElementById('tx-graph-reset');

    function syncControlOutputs() {
      var pairs = [
        [centerEl, 'tx-graph-center-val', 1],
        [repelEl, 'tx-graph-repel-val', 1],
        [linkEl, 'tx-graph-link-val', 1],
        [distEl, 'tx-graph-distance-val', 0],
      ];
      pairs.forEach(function (pair) {
        if (!pair[0]) return;
        var out = document.getElementById(pair[1]);
        if (out) out.textContent = Number(pair[0].value).toFixed(pair[2]);
      });
    }

    function applyForces() {
      syncControlOutputs();
      if (typeof renderer.setForces === 'function') {
        renderer.setForces({
          center: centerEl ? Number(centerEl.value) : 1.0,
          repel: repelEl ? Number(repelEl.value) : 1.0,
          link: linkEl ? Number(linkEl.value) : 1.0,
          distance: distEl ? Number(distEl.value) : 100,
        });
      }
    }

    [centerEl, repelEl, linkEl, distEl].forEach(function (el) {
      if (el) el.addEventListener('input', applyForces);
    });
    if (arrowsEl) {
      arrowsEl.addEventListener('change', function () {
        if (typeof renderer.setDisplay === 'function') {
          renderer.setDisplay({ showArrows: !!arrowsEl.checked });
        }
      });
    }
    if (resetEl) {
      resetEl.addEventListener('click', function () {
        if (centerEl) centerEl.value = '1.0';
        if (repelEl) repelEl.value = '1.0';
        if (linkEl) linkEl.value = '1.0';
        if (distEl) distEl.value = '100';
        if (arrowsEl) arrowsEl.checked = true;
        syncControlOutputs();
        if (typeof renderer.resetLayout === 'function') renderer.resetLayout();
      });
    }
    syncControlOutputs();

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
  var THEME_KEY = 'texel-theme';
  var FONT_KEY = 'texel-font';
  var SIDEBAR_COLLAPSE_KEY = 'texel-sidebar-collapsed';
  var SIDEBAR_WIDTH_KEY = 'texel-sidebar-width';
  var root = document.documentElement;
  function readStore(key) {
    try { return window.localStorage.getItem(key); } catch (_e) { return null; }
  }
  function writeStore(key, val) {
    try { window.localStorage.setItem(key, val); } catch (_e) { /* ignore */ }
  }
  function storedTheme() {
    var v = readStore(THEME_KEY);
    return v === 'light' || v === 'dark' ? v : null;
  }
  function storedFont() {
    var v = readStore(FONT_KEY);
    return v === 'sans' || v === 'serif' ? v : null;
  }
  var mq = window.matchMedia ? window.matchMedia('(prefers-color-scheme: dark)') : null;
  function systemTheme() { return mq && mq.matches ? 'dark' : 'light'; }
  function currentTheme() { return root.getAttribute('data-theme') === 'dark' ? 'dark' : 'light'; }
  function currentFont() { return root.getAttribute('data-font') === 'serif' ? 'serif' : 'sans'; }
  var lang = (root.lang || '').toLowerCase();
  var zh = lang.indexOf('zh') === 0;
  var ja = lang.indexOf('ja') === 0;

  function syncTheme() {
    var dark = currentTheme() === 'dark';
    var label = dark
      ? (zh ? '浅色' : (ja ? 'ライト' : 'Light'))
      : (zh ? '深色' : (ja ? 'ダーク' : 'Dark'));
    var aria = zh ? '切换明暗主题' : (ja ? 'テーマを切り替え' : 'Toggle theme');
    var btns = document.querySelectorAll('.tx-theme-toggle');
    for (var i = 0; i < btns.length; i++) {
      btns[i].textContent = label;
      btns[i].setAttribute('aria-pressed', dark ? 'true' : 'false');
      btns[i].setAttribute('aria-label', aria);
    }
  }
  function syncFont() {
    var serif = currentFont() === 'serif';
    var label = serif
      ? (zh ? '无衬线' : (ja ? 'ゴシック' : 'Sans'))
      : (zh ? '衬线' : (ja ? '明朝' : 'Serif'));
    var aria = zh ? '切换正文衬线与无衬线字体' : (ja ? '書体を切り替え' : 'Toggle sans or serif font');
    var btns = document.querySelectorAll('.tx-font-toggle');
    for (var i = 0; i < btns.length; i++) {
      btns[i].textContent = label;
      btns[i].setAttribute('aria-pressed', serif ? 'true' : 'false');
      btns[i].setAttribute('aria-label', aria);
    }
  }
  function applyTheme(theme, persist) {
    root.setAttribute('data-theme', theme);
    if (persist) writeStore(THEME_KEY, theme);
    syncTheme();
    document.dispatchEvent(new CustomEvent('tx-theme-change', { detail: { theme: theme } }));
  }
  function applyFont(font, persist) {
    root.setAttribute('data-font', font);
    if (persist) writeStore(FONT_KEY, font);
    syncFont();
    document.dispatchEvent(new CustomEvent('tx-font-change', { detail: { font: font } }));
  }

  root.setAttribute('data-theme', storedTheme() || systemTheme());
  root.setAttribute('data-font', storedFont() || 'sans');
  if (readStore(SIDEBAR_COLLAPSE_KEY) === 'true') {
    root.setAttribute('data-sidebar', 'collapsed');
  }
  var savedW = Number(readStore(SIDEBAR_WIDTH_KEY));
  if (savedW >= 210 && savedW <= 420) {
    root.style.setProperty('--tx-sidebar-w', Math.round(savedW) + 'px');
  }

  if (mq && mq.addEventListener) {
    mq.addEventListener('change', function () {
      if (!storedTheme()) applyTheme(systemTheme(), false);
    });
  }
  document.addEventListener('DOMContentLoaded', function () {
    syncTheme();
    syncFont();
    var themeBtns = document.querySelectorAll('.tx-theme-toggle');
    for (var i = 0; i < themeBtns.length; i++) {
      themeBtns[i].addEventListener('click', function () {
        applyTheme(currentTheme() === 'dark' ? 'light' : 'dark', true);
      });
    }
    var fontBtns = document.querySelectorAll('.tx-font-toggle');
    for (var j = 0; j < fontBtns.length; j++) {
      fontBtns[j].addEventListener('click', function () {
        applyFont(currentFont() === 'serif' ? 'sans' : 'serif', true);
      });
    }
  });
  window.texelTheme = { get: currentTheme, set: function (t) { applyTheme(t === 'dark' ? 'dark' : 'light', true); } };
  window.texelFont = { get: currentFont, set: function (f) { applyFont(f === 'serif' ? 'serif' : 'sans', true); } };
})();
"#;

pub fn static_assets(include_hayagriva_notice: bool) -> Vec<Artifact> {
    let mut out = Vec::with_capacity(7);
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
    out.push(Artifact {
        path: "assets/graph-canvas.js".into(),
        bytes: include_bytes!("../assets/graph-canvas.js").to_vec(),
    });
    if include_hayagriva_notice {
        out.push(Artifact {
            path: "assets/HAYAGRIVA-NOTICE".into(),
            bytes: HAYAGRIVA_NOTICE.to_vec(),
        });
    }
    out
}
