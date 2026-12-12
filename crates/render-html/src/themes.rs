//! Built-in Typora-inspired CSS themes (`github`, `newsprint`, `night`, `pixyll`, `whitey`).
//!
//! Each theme overrides `--tx-*` color tokens (including Cytoscape `--tx-g-*` graph variables)
//! for both light and dark modes, plus typography, heading rules, math environment boxes,
//! code blocks, blockquotes, and three-line table accents.

pub fn theme_override_css(theme_name: &str) -> &'static str {
    match theme_name {
        "academic" | "default" => "", // Keep existing v2 manifests on the v1 stylesheet.
        "github" => GITHUB_CSS,
        "newsprint" => NEWSPRINT_CSS,
        "night" => NIGHT_CSS,
        "pixyll" => PIXYLL_CSS,
        "whitey" => WHITEY_CSS,
        _ => "",
    }
}

pub fn default_prefers_dark(theme_name: &str) -> bool {
    theme_name == "night"
}

const GITHUB_CSS: &str = r#"
/* Theme: github (Typora-inspired clean documentation sans-serif) */
:root {
  --tx-bg: #ffffff;
  --tx-fg: #333333;
  --tx-muted: #777777;
  --tx-border: #dfe2e5;
  --tx-surface: #f8f8f8;
  --tx-accent: #4183c4;
  --tx-accent-soft: #eef5fc;
  --tx-chip-border: #c5dcf2;
  --tx-code-bg: #f3f4f4;
  --tx-graph-bg: #ffffff;
  --tx-g-node: #4183c4;
  --tx-g-def: #1b7f5a;
  --tx-g-bib: #6f42c1;
  --tx-g-struct: #6a737d;
  --tx-g-cluster-bg: #f6f8fa;
  --tx-g-cluster-border: #d1d5da;
  --tx-g-sel: #d73a49;
  --tx-g-edge: #959da5;
  --tx-g-edge-label: #586069;
  --tx-g-dep: #d73a49;
  --tx-g-proof: #22863a;
}
:root[data-theme="dark"] {
  --tx-bg: #0d1117;
  --tx-fg: #c9d1d9;
  --tx-muted: #8b949e;
  --tx-border: #30363d;
  --tx-surface: #161b22;
  --tx-accent: #58a6ff;
  --tx-accent-soft: #13233a;
  --tx-chip-border: #264c7d;
  --tx-code-bg: #161b22;
  --tx-graph-bg: #090c10;
  --tx-g-node: #58a6ff;
  --tx-g-def: #3fb950;
  --tx-g-bib: #bc8cff;
  --tx-g-struct: #8b949e;
  --tx-g-cluster-bg: #161b22;
  --tx-g-cluster-border: #30363d;
  --tx-g-sel: #f85149;
  --tx-g-edge: #6e7681;
  --tx-g-edge-label: #8b949e;
  --tx-g-dep: #f85149;
  --tx-g-proof: #3fb950;
}
@media (prefers-color-scheme: dark) {
  :root:not([data-theme]) {
    --tx-bg: #0d1117;
    --tx-fg: #c9d1d9;
    --tx-muted: #8b949e;
    --tx-border: #30363d;
    --tx-surface: #161b22;
    --tx-accent: #58a6ff;
    --tx-accent-soft: #13233a;
    --tx-chip-border: #264c7d;
    --tx-code-bg: #161b22;
    --tx-graph-bg: #090c10;
  }
}
body {
  font-family: "Open Sans", "Clear Sans", "Segoe UI", "PingFang SC", "Hiragino Sans GB", "Microsoft YaHei", sans-serif;
  line-height: 1.65;
}
main {
  max-width: 860px;
}
h1, h2, h3, h4, h5, h6 {
  font-weight: 700;
  line-height: 1.35;
}
h1 {
  font-size: 2.15em;
  padding-bottom: 0.3em;
  border-bottom: 1px solid var(--tx-border);
}
h2 {
  font-size: 1.65em;
  padding-bottom: 0.25em;
  border-bottom: 1px solid var(--tx-border);
}
blockquote {
  margin: 1rem 0;
  padding: 0 1rem;
  border-left: 4px solid var(--tx-border);
  color: var(--tx-muted);
}
.tx-env {
  border-left: 4px solid var(--tx-env-color, var(--tx-accent));
  border-radius: 3px;
  background: var(--tx-env-tint, var(--tx-surface));
}
.tx-env-proof, .tx-env-solution, .tx-env-remark {
  border-left-color: var(--tx-border);
  background: transparent;
}
code {
  background: var(--tx-code-bg);
  border: 1px solid var(--tx-border);
  border-radius: 3px;
  padding: 0.08em 0.32em;
  font-size: 0.9em;
}
pre code {
  border: none;
  padding: 0;
  background: transparent;
}
"#;

const NEWSPRINT_CSS: &str = r#"
/* Theme: newsprint (Typora-inspired warm cream editorial serif) */
:root {
  --tx-bg: #f3f2ee;
  --tx-fg: #1f0909;
  --tx-muted: #656565;
  --tx-border: #c5c5c5;
  --tx-surface: #eae7df;
  --tx-accent: #065588;
  --tx-accent-soft: #e2ebf1;
  --tx-chip-border: #b3c8d6;
  --tx-code-bg: #e8e5dc;
  --tx-graph-bg: #f7f6f2;
  --tx-g-node: #065588;
  --tx-g-def: #2b6a4f;
  --tx-g-bib: #6b426c;
  --tx-g-struct: #656565;
  --tx-g-cluster-bg: #eae7df;
  --tx-g-cluster-border: #bababa;
  --tx-g-sel: #9e2a2b;
  --tx-g-edge: #8d8880;
  --tx-g-edge-label: #5c564e;
  --tx-g-dep: #9e2a2b;
  --tx-g-proof: #2b6a4f;
}
:root[data-theme="dark"] {
  --tx-bg: #1c1917;
  --tx-fg: #e7e2d9;
  --tx-muted: #a69f95;
  --tx-border: #3d3833;
  --tx-surface: #26221f;
  --tx-accent: #7ab8e8;
  --tx-accent-soft: #1f2e3a;
  --tx-chip-border: #35546d;
  --tx-code-bg: #231f1c;
  --tx-graph-bg: #151311;
  --tx-g-node: #7ab8e8;
  --tx-g-def: #6bc49c;
  --tx-g-bib: #c89fd1;
  --tx-g-struct: #a69f95;
  --tx-g-cluster-bg: #26221f;
  --tx-g-cluster-border: #4a443e;
  --tx-g-sel: #e07a7a;
  --tx-g-edge: #7c746c;
  --tx-g-edge-label: #a69f95;
  --tx-g-dep: #e07a7a;
  --tx-g-proof: #6bc49c;
}
@media (prefers-color-scheme: dark) {
  :root:not([data-theme]) {
    --tx-bg: #1c1917;
    --tx-fg: #e7e2d9;
    --tx-muted: #a69f95;
    --tx-border: #3d3833;
    --tx-surface: #26221f;
    --tx-accent: #7ab8e8;
    --tx-accent-soft: #1f2e3a;
    --tx-chip-border: #35546d;
    --tx-code-bg: #231f1c;
    --tx-graph-bg: #151311;
  }
}
body {
  font-family: "PT Serif", "Noto Serif SC", "Source Han Serif SC", "Songti SC", Georgia, "Times New Roman", serif;
  line-height: 1.72;
}
main {
  max-width: 44rem;
}
h1 {
  font-size: 1.95em;
  font-weight: 400;
  line-height: 1.35;
  padding-bottom: 0.55em;
  border-bottom: 1px solid var(--tx-border);
}
h2 {
  font-size: 1.38em;
  font-weight: 700;
  line-height: 1.25;
}
h3 {
  font-size: 1.15em;
  font-weight: 700;
}
blockquote {
  font-style: italic;
  border-left: 5px solid var(--tx-border);
  margin: 1.15rem 0 1.15rem 1.25rem;
  padding-left: 1rem;
  color: var(--tx-muted);
}
.tx-env {
  border-left: 4px solid var(--tx-env-color, var(--tx-accent));
  border-radius: 0;
  background: var(--tx-env-tint, var(--tx-surface));
}
.tx-env-proof, .tx-env-solution, .tx-env-remark {
  border-left: 3px solid var(--tx-border);
  background: transparent;
}
a {
  text-decoration: none;
}
a:hover {
  text-decoration: underline;
}
"#;

const NIGHT_CSS: &str = r#"
/* Theme: night (Typora-inspired deep slate dark theme; defaults to dark) */
:root,
:root[data-theme="dark"] {
  color-scheme: dark;
  --tx-bg: #363b40;
  --tx-fg: #b8bfc6;
  --tx-muted: #9da2a6;
  --tx-border: #474d54;
  --tx-surface: #2e3033;
  --tx-accent: #6dc1e7;
  --tx-accent-soft: #263844;
  --tx-error-bg: #462426;
  --tx-error-fg: #ffb3b3;
  --tx-error-border: #8a3a3e;
  --tx-chip-border: #3d6378;
  --tx-code-bg: #292d31;
  --tx-graph-bg: #26292d;
  --tx-g-node: #6dc1e7;
  --tx-g-def: #68d391;
  --tx-g-bib: #b794f4;
  --tx-g-struct: #9da2a6;
  --tx-g-cluster-bg: #2e3033;
  --tx-g-cluster-border: #555c64;
  --tx-g-sel: #fc8181;
  --tx-g-edge: #707880;
  --tx-g-edge-label: #b8bfc6;
  --tx-g-dep: #fc8181;
  --tx-g-proof: #68d391;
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
  --tx-env-result: #6dc1e7;
  --tx-env-result-bg: rgba(109, 193, 231, 0.09);
  --tx-env-example: #68d391;
  --tx-env-example-bg: rgba(104, 211, 145, 0.09);
  --tx-env-algorithm: #b794f4;
  --tx-env-algorithm-bg: rgba(183, 148, 244, 0.1);
  --tx-env-exercise: #fbbf24;
  --tx-env-exercise-bg: rgba(251, 191, 36, 0.09);
  --tx-env-alert: #fc8181;
  --tx-env-alert-bg: rgba(252, 129, 129, 0.1);
  --tx-rel-depends: #fc8181;
  --tx-rel-depends-bg: rgba(252, 129, 129, 0.16);
  --tx-rel-proves: #68d391;
  --tx-rel-proves-bg: rgba(104, 211, 145, 0.16);
  --tx-rel-illustrates: #2dd4bf;
  --tx-rel-illustrates-bg: rgba(45, 212, 191, 0.16);
  --tx-rel-derives: #b794f4;
  --tx-rel-derives-bg: rgba(183, 148, 244, 0.16);
  --tx-rel-contradicts: #fb7185;
  --tx-rel-contradicts-bg: rgba(251, 113, 133, 0.18);
  --tx-rel-references: #6dc1e7;
  --tx-rel-references-bg: rgba(109, 193, 231, 0.16);
  --tx-rel-related: #9da2a6;
  --tx-rel-related-bg: rgba(157, 162, 166, 0.16);
}
:root[data-theme="light"] {
  color-scheme: light;
  --tx-bg: #f4f6f8;
  --tx-fg: #2b3036;
  --tx-muted: #5c6570;
  --tx-border: #d0d7de;
  --tx-surface: #e9edf1;
  --tx-accent: #1d7ca8;
  --tx-accent-soft: #e1f0f7;
  --tx-error-bg: #fef2f2;
  --tx-error-fg: #991b1b;
  --tx-error-border: #fca5a5;
  --tx-chip-border: #9fd0e8;
  --tx-code-bg: #ebeff3;
  --tx-graph-bg: #ffffff;
  --tx-g-node: #1d7ca8;
  --tx-g-def: #1e7e56;
  --tx-g-bib: #6b46c1;
  --tx-g-struct: #5c6570;
  --tx-g-cluster-bg: #e9edf1;
  --tx-g-cluster-border: #b8c2cc;
  --tx-g-sel: #c53030;
  --tx-g-edge: #8c96a0;
  --tx-g-edge-label: #4a5568;
  --tx-g-dep: #c53030;
  --tx-g-proof: #1e7e56;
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
body {
  font-family: "Helvetica Neue", Helvetica, "PingFang SC", "Microsoft YaHei", Arial, sans-serif;
  line-height: 1.7;
}
main {
  max-width: 914px;
}
h1, h2, h3, h4, h5, h6 {
  font-family: "Lucida Grande", "Corbel", "Segoe UI", "PingFang SC", "Microsoft YaHei", sans-serif;
  color: #dedede;
}
:root[data-theme="light"] h1,
:root[data-theme="light"] h2,
:root[data-theme="light"] h3,
:root[data-theme="light"] h4,
:root[data-theme="light"] h5,
:root[data-theme="light"] h6 {
  color: #1f2429;
}
h1 {
  font-size: 2.35rem;
  line-height: 1.2;
  letter-spacing: -0.03em;
}
h2 {
  font-size: 1.63rem;
  line-height: 1.25;
  letter-spacing: -0.02em;
}
blockquote {
  border-left: 2px solid var(--tx-border);
  margin: 1.25rem 0 1.25rem 1.25rem;
  padding-left: 1.35rem;
  color: var(--tx-muted);
}
.tx-env {
  border-left: 3px solid var(--tx-env-color, var(--tx-accent));
  background: var(--tx-env-tint, var(--tx-surface));
  border-radius: 4px;
}
.tx-env-proof, .tx-env-solution, .tx-env-remark {
  border-left-color: var(--tx-border);
  background: transparent;
}
code {
  background: var(--tx-code-bg);
  border-radius: 3px;
  padding: 0.1em 0.35em;
}
pre code {
  background: transparent;
  padding: 0;
}
"#;

const PIXYLL_CSS: &str = r#"
/* Theme: pixyll (Typora-inspired Merriweather serif + Lato sans headings) */
:root {
  --tx-bg: #ffffff;
  --tx-fg: #333333;
  --tx-muted: #6e6e6e;
  --tx-border: #dfdfdf;
  --tx-surface: #f5f3f8;
  --tx-accent: #463f5c;
  --tx-accent-soft: #efecf5;
  --tx-chip-border: #cbc3dc;
  --tx-code-bg: #f3f2f5;
  --tx-graph-bg: #ffffff;
  --tx-g-node: #463f5c;
  --tx-g-def: #2b7a78;
  --tx-g-bib: #7b4b94;
  --tx-g-struct: #6e6e6e;
  --tx-g-cluster-bg: #f5f3f8;
  --tx-g-cluster-border: #c5bdd6;
  --tx-g-sel: #c0392b;
  --tx-g-edge: #9a94a6;
  --tx-g-edge-label: #585266;
  --tx-g-dep: #c0392b;
  --tx-g-proof: #2b7a78;
}
:root[data-theme="dark"] {
  --tx-bg: #191722;
  --tx-fg: #e5e2ee;
  --tx-muted: #a49eb8;
  --tx-border: #322e42;
  --tx-surface: #232030;
  --tx-accent: #b8a9e8;
  --tx-accent-soft: #2c2640;
  --tx-chip-border: #4d436e;
  --tx-code-bg: #201d2b;
  --tx-graph-bg: #13111a;
  --tx-g-node: #b8a9e8;
  --tx-g-def: #64d2c7;
  --tx-g-bib: #d6a4f0;
  --tx-g-struct: #a49eb8;
  --tx-g-cluster-bg: #232030;
  --tx-g-cluster-border: #47405e;
  --tx-g-sel: #f28b82;
  --tx-g-edge: #77708f;
  --tx-g-edge-label: #b4aec9;
  --tx-g-dep: #f28b82;
  --tx-g-proof: #64d2c7;
}
@media (prefers-color-scheme: dark) {
  :root:not([data-theme]) {
    --tx-bg: #191722;
    --tx-fg: #e5e2ee;
    --tx-muted: #a49eb8;
    --tx-border: #322e42;
    --tx-surface: #232030;
    --tx-accent: #b8a9e8;
    --tx-accent-soft: #2c2640;
    --tx-chip-border: #4d436e;
    --tx-code-bg: #201d2b;
    --tx-graph-bg: #13111a;
  }
}
body {
  font-family: "Merriweather", "PT Serif", "Noto Serif SC", "Source Han Serif SC", Georgia, "Times New Roman", serif;
  font-size: 1.05rem;
  line-height: 1.75;
}
main {
  max-width: 914px;
}
h1, h2, h3, h4, h5, h6 {
  font-family: "Lato", "Segoe UI", "PingFang SC", "Microsoft YaHei", "Helvetica Neue", sans-serif;
  font-weight: 800;
  line-height: 1.25;
}
h1 { font-size: 2rem; }
h2 { font-size: 1.5rem; }
h3 { font-size: 1.25rem; }
blockquote {
  padding: 0.9rem 1.25rem;
  margin: 1.25rem 0;
  font-style: italic;
  border-left: 5px solid #7a7a7a;
  color: var(--tx-muted);
}
.tx-env {
  border-left: 4px solid var(--tx-env-color, var(--tx-accent));
  background: var(--tx-env-tint, var(--tx-surface));
  border-radius: 3px;
}
.tx-env-proof, .tx-env-solution, .tx-env-remark {
  border-left-color: #7a7a7a;
  background: transparent;
}
"#;

const WHITEY_CSS: &str = r#"
/* Theme: whitey (Typora-inspired airy minimalist editorial serif) */
:root {
  --tx-bg: #fefefe;
  --tx-fg: #333333;
  --tx-muted: #6e6e6e;
  --tx-border: #dddddd;
  --tx-surface: #f7f7f7;
  --tx-accent: #2484c1;
  --tx-accent-soft: #edf6fc;
  --tx-chip-border: #badbf0;
  --tx-code-bg: #ffffff;
  --tx-graph-bg: #fefefe;
  --tx-g-node: #2484c1;
  --tx-g-def: #2c7a7b;
  --tx-g-bib: #6b46c1;
  --tx-g-struct: #718096;
  --tx-g-cluster-bg: #f7f7f7;
  --tx-g-cluster-border: #cccccc;
  --tx-g-sel: #c53030;
  --tx-g-edge: #a0aec0;
  --tx-g-edge-label: #4a5568;
  --tx-g-dep: #c53030;
  --tx-g-proof: #2f855a;
}
:root[data-theme="dark"] {
  --tx-bg: #181818;
  --tx-fg: #e2e2e2;
  --tx-muted: #9a9a9a;
  --tx-border: #333333;
  --tx-surface: #212121;
  --tx-accent: #5bb0e5;
  --tx-accent-soft: #1b2d38;
  --tx-chip-border: #2f556e;
  --tx-code-bg: #202020;
  --tx-graph-bg: #121212;
  --tx-g-node: #5bb0e5;
  --tx-g-def: #4fd1c5;
  --tx-g-bib: #b794f4;
  --tx-g-struct: #9a9a9a;
  --tx-g-cluster-bg: #212121;
  --tx-g-cluster-border: #444444;
  --tx-g-sel: #fc8181;
  --tx-g-edge: #666666;
  --tx-g-edge-label: #b0b0b0;
  --tx-g-dep: #fc8181;
  --tx-g-proof: #68d391;
}
@media (prefers-color-scheme: dark) {
  :root:not([data-theme]) {
    --tx-bg: #181818;
    --tx-fg: #e2e2e2;
    --tx-muted: #9a9a9a;
    --tx-border: #333333;
    --tx-surface: #212121;
    --tx-accent: #5bb0e5;
    --tx-accent-soft: #1b2d38;
    --tx-chip-border: #2f556e;
    --tx-code-bg: #202020;
    --tx-graph-bg: #121212;
  }
}
body {
  font-family: "Vollkorn", Palatino, "Palatino Linotype", "Noto Serif SC", "Source Han Serif SC", Georgia, serif;
  font-size: 1.08rem;
  line-height: 1.65;
}
main {
  max-width: 960px;
}
h1 {
  font-size: 2.45em;
  font-weight: 400;
  line-height: 1.25;
}
h2 {
  font-size: 1.65em;
  font-weight: 400;
  padding-bottom: 0.25em;
  border-bottom: 1px solid #2f2f2f;
}
:root[data-theme="dark"] h2 {
  border-bottom-color: #555555;
}
h3, h4 {
  font-weight: 400;
}
blockquote {
  margin: 1rem 0 1rem 1rem;
  padding-left: 1rem;
  border-left: 1px solid var(--tx-border);
  color: var(--tx-muted);
}
.tx-env {
  border: 1px solid var(--tx-border);
  border-left: 3px solid var(--tx-env-color, var(--tx-accent));
  background: var(--tx-env-tint, var(--tx-surface));
  border-radius: 2px;
}
.tx-env-proof, .tx-env-solution, .tx-env-remark {
  border: none;
  border-left: 1px solid var(--tx-border);
  background: transparent;
}
code {
  border: 1px solid var(--tx-border);
  background: var(--tx-code-bg);
  border-radius: 2px;
  padding: 0.05em 0.3em;
  font-size: 0.88em;
}
pre {
  border: 1px solid var(--tx-border);
  background: var(--tx-code-bg);
}
pre code {
  border: none;
  padding: 0;
}
"#;
