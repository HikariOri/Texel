//! Embedded first-party graph renderer, Hayagriva notice, and Vite/React-compiled UI assets
//! (math loads from pinned CDN unless precompiled in static mode).

use texel_core::Artifact;

pub const KATEX_CDN_CSS: &str = "https://cdn.jsdelivr.net/npm/katex@0.19.1/dist/katex.min.css";
pub const KATEX_CDN_JS: &str = "https://cdn.jsdelivr.net/npm/katex@0.19.1/dist/katex.min.js";
pub const KATEX_CDN_COPY_TEX_JS: &str =
    "https://cdn.jsdelivr.net/npm/katex@0.19.1/dist/contrib/copy-tex.min.js";

const HAYAGRIVA_NOTICE: &[u8] = include_bytes!("../assets/HAYAGRIVA-NOTICE");
const THEME_CSS: &[u8] = include_bytes!("../assets/built/theme.css");
const THEME_JS: &[u8] = include_bytes!("../assets/built/theme.js");
const TEXEL_JS: &[u8] = include_bytes!("../assets/built/texel.js");
const GRAPH_JS: &[u8] = include_bytes!("../assets/built/graph.js");

pub fn static_assets(include_hayagriva_notice: bool) -> Vec<Artifact> {
    let mut out = Vec::with_capacity(7);
    out.push(Artifact {
        path: "assets/texel.js".into(),
        bytes: TEXEL_JS.to_vec(),
    });
    out.push(Artifact {
        path: "assets/graph.js".into(),
        bytes: GRAPH_JS.to_vec(),
    });
    out.push(Artifact {
        path: "assets/favicon.svg".into(),
        bytes: include_bytes!("../assets/favicon.svg").to_vec(),
    });
    out.push(Artifact {
        path: "assets/theme.js".into(),
        bytes: THEME_JS.to_vec(),
    });
    out.push(Artifact {
        path: "assets/theme.css".into(),
        bytes: THEME_CSS.to_vec(),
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
