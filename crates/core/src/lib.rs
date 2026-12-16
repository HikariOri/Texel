//! UI-independent document model, diagnostics and configuration contracts.
//!
//! [`SourceFile`] provides positions for parser diagnostics. [`ParseResult`] holds
//! the source tree, while [`ResolvedBook`] supplies numbering and links to
//! an [`OutputBackend`]. The crate root re-exports both modules.

/// Configuration loading, validation and per-work settings.
pub mod config;
/// Pure-data IR v3 and engine configuration contracts for Texel v2.
pub mod ir_v3;
mod locale;
/// Source syntax, diagnostics, semantic data and output contracts.
pub mod model;
pub use config::*;
pub use locale::DiagnosticLanguage;
pub use model::*;
