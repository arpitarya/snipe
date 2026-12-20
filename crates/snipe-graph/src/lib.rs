//! The project graph (SR-MODULE-GRAPH): per-file facts read once and
//! cached by content, a resolver over the project's own file set, the
//! linked graph of modules, exports, imports and uses, and the `graph:`
//! queries `scope: project` rules run on it.
//!
//! The graph is a pure function of the files and `[graph]` config (L5):
//! nothing here reads the disk, the clock or the network — but for the
//! counters of `Graph::build_timed`, which never change the graph.

pub mod config;
pub mod dangling;
pub mod deprecated;
pub mod facts;
pub mod flags;
pub mod link;
pub mod modules;
pub mod names;
pub mod pynames;
pub mod query;
pub mod resolve;
pub mod sheets;

pub use config::GraphConfig;
pub use dangling::{dangling, defined_classes, introduced};
pub use deprecated::{DeprecatedUse, Marked};
pub use facts::{Decl, DeclKind, FactLang, FileFacts, PyClass, PyMethod, PyParam, PyParamKind, Span, SpecForm, Specifier, extract};
pub use link::{BuildTimes, Graph, GraphInput, Manifest, Module, Use, is_manifest, is_test_file};
pub use query::{GraphFinding, GraphRule, Query, compile, refs, run, why_unused};

/// Bumped whenever extraction changes: part of the facts cache key.
pub const FACTS_VERSION: &str = "graph-facts-11";

/// Whether the graph reads facts from a language.
pub fn reads(language: snipe_core::Language) -> bool {
    language.is_js_family() || matches!(language, snipe_core::Language::Python | snipe_core::Language::Css | snipe_core::Language::Scss | snipe_core::Language::Html)
}

#[cfg(test)]
mod names_tests;
#[cfg(test)]
mod pynames_tests;
#[cfg(test)]
mod sheets_tests;
#[cfg(test)]
mod tests;
