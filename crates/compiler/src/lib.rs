//! Pure-data Texel v2 compilation library (`ADR 0050`).
//!
//! Contains zero HTML, CSS, frontend JS, or UI i18n rendering logic.
//! Entry point: [`engine_v2::run_engine`], which discovers Markdown + YAML Frontmatter
//! books, blogs, and about pages, validates structure and headings, assigns deterministic
//! numbers, resolves cross-work references and Hayagriva CSL bibliographies, sanitizes
//! Jupyter notebook outputs, builds knowledge graphs, and atomically emits JSON IR v3.

mod assets;
mod bib;
/// Pure-data Texel v2 compilation engine (`ADR 0050`).
pub mod engine_v2;
mod format;
/// Safe project-root path resolution and symlink/traversal guards.
pub mod fs_safe;
mod graph;
mod history;
mod lower;
mod math_macros;
mod notebook;
mod notebook_proc;
mod notebook_trust;
mod number;
mod resolve;

pub use format::format_markdown;
pub use graph::{all_backlinks_by_target, query_backlinks, query_local_graph};
pub use notebook::trust_notebook;
