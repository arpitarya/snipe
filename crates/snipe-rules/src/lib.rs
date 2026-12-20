//! Rule files, rule packs and the rule set (SR-RULE-FORMAT, SR-RULE-PACKS).
//!
//! A rule is one Markdown file. It is parsed and checked here — the
//! template (SR-RULE-FORMAT decisions 2–5) and the L4 fix obligations —
//! before any engine sees it. Compiling its `snipe` block is the
//! engines' job.

mod calls;
mod engine_rules;
mod fix_ladder;
mod markdown;
mod pack;
mod rule;
mod ruleset;
mod search;

pub use calls::{CallItem, MODE_SUFFIX, is_replace, parse_call_items, resolve_calls};
pub use fix_ladder::{FixStats, fix_stats_text};
pub use engine_rules::{ENGINE_RULES, EngineRule, TEST_RULES, TESTS_PRESET, engine_fix_exception, engine_rule};
pub use pack::{ExtendsSpec, FIRST_PARTY_NAMESPACES, FIRST_PARTY_PACKS, FIRST_PARTY_PROVIDERS, read_manifest, FirstPartyPack, PackManifest, Preset, RulePack, first_party, first_party_npm, first_party_pypi, load_pack, keep_packs_from_first_load, load_pack_cached, load_pack_from, load_rules_dir, namespace_pack};
pub use rule::{
    Message,
    At, Block, BlockKind, Case, Example, ExampleKind, FindingTarget, FixTarget, Json, KNOWN_SKILLS, OnDemand, LanguageExamples, OptionSpec, RESERVED_NAMESPACES,
    OWASP_TOP_10_2025, RuleFile, SECURITY_NAMESPACES, Scope, Security, SecuritySeverity, Snippet, Stability, parse_cases, parse_rule,
};
pub use ruleset::{LoadOptions, LoadedRule, RuleSet, RuleSource};
pub use search::{PackEnv, PackSearch, Place, python_places};

use std::fmt;
use std::path::PathBuf;

/// A rule, pack or preset that cannot be loaded: exit 2. In three parts
/// (SR-LAW-12 decision 9): what is off, the actual issue, and what happens
/// once it is fixed. There is no constructor with fewer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadError {
    pub file: Option<PathBuf>,
    pub line: Option<usize>,
    /// What is off (the `what` part).
    pub message: String,
    pub why: String,
    pub after_fix: String,
}

impl LoadError {
    pub fn new(file: Option<PathBuf>, what: impl Into<String>, why: impl Into<String>, after_fix: impl Into<String>) -> Self {
        LoadError { file, line: None, message: what.into(), why: why.into(), after_fix: after_fix.into() }
    }

    pub fn at(file: &std::path::Path, line: usize, what: impl Into<String>, why: impl Into<String>, after_fix: impl Into<String>) -> Self {
        LoadError { file: Some(file.to_owned()), line: Some(line), message: what.into(), why: why.into(), after_fix: after_fix.into() }
    }

    /// The three parts (SR-LAW-12 decision 5).
    pub fn parts(&self) -> snipe_core::MessageParts {
        snipe_core::MessageParts::new(&self.message, &self.why, &self.after_fix)
    }
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let joined = self.parts().joined();
        match (&self.file, self.line) {
            (Some(file), Some(line)) => write!(f, "{}:{line}: {joined}", snipe_core::normalize_path(file)),
            (Some(file), None) => write!(f, "{}: {joined}", snipe_core::normalize_path(file)),
            _ => f.write_str(&joined),
        }
    }
}

impl std::error::Error for LoadError {}
