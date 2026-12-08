use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The keys of one config file, exactly as written. Every section is
/// strict: an unknown key is a load error (SR-CONFIG decision 5).
///
/// The sections owned by records whose features are not built yet
/// (`[format]`, `[graph]`, `[baseline]`) are accepted as tables and not
/// yet validated.
#[derive(Debug, Default, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RawConfig {
    #[serde(default)]
    pub extends: Vec<String>,
    pub languages: Option<Vec<String>>,
    #[serde(default)]
    pub include: Vec<String>,
    #[serde(default)]
    pub exclude: Vec<String>,
    pub rules_dir: Option<String>,
    #[serde(default)]
    pub rules: BTreeMap<String, RuleSetting>,
    /// SR-CONFIG decision 3: `[scope.<name>]`, a named group of files.
    #[serde(default)]
    pub scope: ScopeMap,
    /// Deprecated spelling of `scope` (one minor release): each entry
    /// loads as `scope.override-<n>`.
    #[serde(default)]
    pub overrides: Vec<RawOverride>,
    /// SR-CONFIG decision 10: `[profile.<name>]`, root-only.
    #[serde(default)]
    pub profile: BTreeMap<String, RawProfile>,
    /// Deprecated spelling of `profile` (one minor release).
    #[serde(default)]
    pub profiles: BTreeMap<String, RawProfile>,
    #[serde(default)]
    pub root: bool,
    pub requires: Option<String>,
    /// SR-RULE-PACKS decision 9: preview rules run only with this set.
    pub preview: Option<bool>,
    /// SR-RULE-PACKS decision 12.
    #[serde(default)]
    pub allow_pack_fixers: Vec<String>,
    #[serde(default)]
    pub files: RawFiles,
    #[serde(default)]
    pub cache: RawCache,
    #[serde(default)]
    pub fix: RawFix,
    #[serde(default)]
    pub lint: RawLint,
    #[serde(default)]
    pub markdown: RawMarkdown,
    pub format: Option<toml::Table>,
    pub graph: Option<toml::Table>,
    pub baseline: Option<toml::Table>,
    /// SR-BASELINE decision 6: the policy of a symbol marked deprecated in
    /// code that the registry does not list. Its values are checked when
    /// the project loads.
    pub deprecation: Option<RawDeprecation>,
    /// SR-BASELINE decision 9: dated exceptions. Root config only.
    pub exceptions: Option<RawExceptions>,
    /// SR-MODULE-GRAPH decision 9 (W-71): the test rules of new code —
    /// the lcov report and the rules' options; `[coverage.ignore]` is the
    /// deprecated spelling of `[snipeignore]`. Root config only.
    pub coverage: Option<RawCoverage>,
    /// SR-BASELINE decision 12 (W-158): what every `.snipeignore` line
    /// must carry, and a line's defaults. Root config only.
    pub snipeignore: Option<RawCoverageIgnore>,
    /// SR-RULE-PACKS decision 15: the dependency rules. Root config only.
    #[serde(default)]
    pub deps: RawDeps,
    /// SR-MODULE-GRAPH decision 8 (W-63): CSS Modules. Root config only.
    #[serde(default)]
    pub css: RawCss,
    /// SR-RULE-PACKS decision 16 (W-132): `data/codeowners-coverage`. Root
    /// config only.
    #[serde(default)]
    pub codeowners: RawCodeowners,
    /// SR-SPELL decision 7 (W-103): the spell pack's locale and accepted
    /// words. Root config only.
    #[serde(default)]
    pub spell: RawSpell,
    /// SR-CONFIG decision 11a (W-131): the `*/todo-marker` rules' tags, ticket
    /// and date. Root config only.
    #[serde(default)]
    pub todo: RawTodo,
    /// SR-CONFIG decision 11a (W-131): `[tests.skip]`. Root config only.
    #[serde(default)]
    pub tests: RawTests,
    /// SR-CONFIG decision 11b (W-146): `git/commit-message`. Root config only.
    #[serde(default)]
    pub commits: RawCommits,
    /// SR-CONFIG decision 11b (W-146): `git/branch-name`. Root config only.
    #[serde(default)]
    pub branches: RawBranches,
    /// SR-CONFIG decision 11b (W-146): `git/pr-size` and
    /// `git/pr-description`. Root config only.
    #[serde(default)]
    pub pr: RawPr,
    /// SR-MODULE-GRAPH decision 11 (W-130): feature-flag expiry — the
    /// accessors, the SDK presets, the inline markers' policy and the
    /// warning window. Its presence turns the flag rules on. Root config only.
    pub flags: Option<RawFlags>,
    /// SR-PACK-LOOKUP decisions 6–7 (W-155): where rule packs are found.
    /// Root config only.
    #[serde(default)]
    pub packs: crate::packs::RawPacks,
    /// SR-RULE-PACKS decision 19 (W-145): what happens when a pack's
    /// provider cannot build its table, and each provider's own settings.
    /// Root config only.
    #[serde(default)]
    pub providers: RawProviders,
    #[serde(default)]
    pub adapters: RawAdapters,
    #[serde(default)]
    pub agents: RawAgents,
    #[serde(default)]
    pub daemon: RawDaemon,
    #[serde(default)]
    pub lsp: RawLsp,
    /// SR-AGENT-SURFACES decision 10 (W-133): the thresholds and platform
    /// of the `snipe-rules-from-reviews` skill. Validated here; nothing
    /// in the engine reads it. Root config only.
    #[serde(default)]
    pub reviews: RawReviews,
    /// SR-CONFIG decision 11f (W-166): the versions the project supports,
    /// an input to target-gated fixes. The nearest config naming each key
    /// wins.
    pub targets: Option<RawTargets>,
    /// SR-CONFIG decision 11c (W-158): `[rules] require_reason`, read out
    /// of the `[rules]` table when the file loads. Root config only.
    #[serde(skip)]
    pub require_reason: Option<bool>,
}

/// A rule's severity, or its severity, options, lowered fix and reason.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(untagged)]
pub enum RuleSetting {
    Severity(String),
    Full {
        severity: Option<String>,
        #[serde(default)]
        options: BTreeMap<String, serde_json::Value>,
        /// A rung at or below the rule's own (SR-LAW-4 decision 16):
        /// `suggest` or `manual` lowers it; raising is a load error.
        #[serde(default)]
        fix: Option<String>,
        /// Why the rule is `"off"` (SR-CONFIG decision 11c); only an entry
        /// that sets `severity = "off"` takes one.
        #[serde(default)]
        reason: Option<String>,
        /// Whether the rule's `auto` fix runs on save and from the agent
        /// hook (SR-CONFIG decision 11e); either direction.
        #[serde(default)]
        on_edit: Option<bool>,
        /// The rule's own targets, over a scope's and `[targets]` (SR-CONFIG
        /// decision 11f).
        #[serde(default)]
        targets: Option<RawTargets>,
        /// Whether the rule's fix may edit several files, and how
        /// (SR-CONFIG decision 11g); over `[fix] multi_file`.
        #[serde(default)]
        multi_file: Option<MultiFile>,
    },
    /// Not a rule's setting: `[rules] require_reason`, which the loader
    /// takes out of `[rules]`. Anywhere else it is a load error.
    Flag(bool),
}

impl RuleSetting {
    pub fn severity(&self) -> Option<&str> {
        match self {
            RuleSetting::Severity(s) => Some(s),
            RuleSetting::Full { severity, .. } => severity.as_deref(),
            RuleSetting::Flag(_) => None,
        }
    }

    pub fn options(&self) -> Option<&BTreeMap<String, serde_json::Value>> {
        match self {
            RuleSetting::Severity(_) | RuleSetting::Flag(_) => None,
            RuleSetting::Full { options, .. } => Some(options),
        }
    }

    /// The fix rung this entry lowers the rule to, as written.
    pub fn fix(&self) -> Option<&str> {
        match self {
            RuleSetting::Severity(_) | RuleSetting::Flag(_) => None,
            RuleSetting::Full { fix, .. } => fix.as_deref(),
        }
    }

    /// Whether the rule's `auto` fix runs on save and from the agent hook,
    /// as written (SR-CONFIG decision 11e).
    pub fn on_edit(&self) -> Option<bool> {
        match self {
            RuleSetting::Full { on_edit, .. } => *on_edit,
            _ => None,
        }
    }

    /// The rule entry's `multi_file`, as written (SR-CONFIG decision 11g).
    pub fn multi_file(&self) -> Option<MultiFile> {
        match self {
            RuleSetting::Full { multi_file, .. } => *multi_file,
            _ => None,
        }
    }

    /// The rule entry's `targets`, as written (SR-CONFIG decision 11f).
    pub fn targets(&self) -> Option<&RawTargets> {
        match self {
            RuleSetting::Full { targets, .. } => targets.as_ref(),
            _ => None,
        }
    }

    /// Why the rule is `"off"`, as written; an empty reason is none.
    pub fn reason(&self) -> Option<&str> {
        match self {
            RuleSetting::Full { reason, .. } => reason.as_deref().map(str::trim).filter(|r| !r.is_empty()),
            _ => None,
        }
    }
}

/// `[scope.<name>]`: SR-CONFIG decision 3. A preset may ship one, and a
/// project's of the same name extends it, so `files` may be omitted there.
#[derive(Debug, Default, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RawScope {
    pub files: Option<Vec<String>>,
    pub exclude: Option<Vec<String>>,
    #[serde(default)]
    pub rules: BTreeMap<String, RuleSetting>,
    /// SR-CONFIG decision 11.
    pub remap: Option<BTreeMap<String, String>>,
    /// SR-CONFIG decision 11f: the scope's targets, over `[targets]`.
    pub targets: Option<RawTargets>,
}

/// `[targets]`, a scope's `targets` and a rule entry's (SR-CONFIG decision
/// 11f): the oldest Python and the oldest browsers the project supports.
#[derive(Debug, Default, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RawTargets {
    /// `"3.10"`: major and minor.
    pub python: Option<String>,
    /// `["chrome >= 111", "safari >= 16.4"]`, names from [`TARGET_BROWSERS`].
    pub browsers: Option<Vec<String>>,
}

/// The browsers `[targets] browsers` may name (SR-CONFIG decision 11f).
pub const TARGET_BROWSERS: &[&str] = &["chrome", "edge", "firefox", "safari", "ios_saf", "samsung"];

/// `"3.10"` as `[3, 10]`: two or three dot-separated numbers.
pub fn parse_python_target(s: &str) -> Option<Vec<u64>> {
    let parts: Vec<u64> = s.trim().split('.').map(|p| p.parse().ok()).collect::<Option<_>>()?;
    (2..=3).contains(&parts.len()).then_some(parts)
}

/// `"chrome >= 111"` as `("chrome", [111])`; `None` for any other query.
pub fn parse_browser_target(s: &str) -> Option<(String, Vec<u64>)> {
    let (name, version) = s.split_once(">=")?;
    let name = name.trim().to_ascii_lowercase();
    let version: Vec<u64> = version.trim().split('.').map(|p| p.parse().ok()).collect::<Option<_>>()?;
    (TARGET_BROWSERS.contains(&name.as_str()) && !version.is_empty()).then_some((name, version))
}

/// The `scope` table in the order the file wrote it: a later scope wins
/// (SR-CONFIG decision 4). A TOML file keeps its order; a `pyproject.toml`
/// is read sorted by name.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct ScopeMap(pub Vec<(String, RawScope)>);

impl<'de> Deserialize<'de> for ScopeMap {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct V;
        impl<'de> serde::de::Visitor<'de> for V {
            type Value = ScopeMap;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("a table of named scopes")
            }
            fn visit_map<A: serde::de::MapAccess<'de>>(self, mut m: A) -> Result<ScopeMap, A::Error> {
                let mut out: Vec<(String, RawScope)> = Vec::new();
                while let Some((k, v)) = m.next_entry::<String, RawScope>()? {
                    if out.iter().any(|(n, _)| *n == k) {
                        return Err(serde::de::Error::custom(format!("duplicate scope `{k}`")));
                    }
                    out.push((k, v));
                }
                Ok(ScopeMap(out))
            }
        }
        d.deserialize_map(V)
    }
}

#[derive(Debug, Default, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RawOverride {
    pub files: Vec<String>,
    #[serde(default)]
    pub exclude: Vec<String>,
    #[serde(default)]
    pub rules: BTreeMap<String, RuleSetting>,
    /// SR-CONFIG decision 11: each severity of a finding in these files
    /// mapped to another, or to `off`.
    pub remap: Option<BTreeMap<String, String>>,
}

/// `[profile.<name>]`: SR-CONFIG decision 10. The same shapes as the top
/// level's `[rules]` and `[scope.<name>]`.
#[derive(Debug, Default, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RawProfile {
    #[serde(default)]
    pub rules: BTreeMap<String, RuleSetting>,
    #[serde(default)]
    pub scope: ScopeMap,
    /// Deprecated spelling of `scope`.
    #[serde(default)]
    pub overrides: Vec<RawOverride>,
}

/// `[files]`: SR-ARCHITECTURE decisions 7 and 10.
#[derive(Debug, Default, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RawFiles {
    pub follow_symlinks: Option<bool>,
    pub generated_markers: Option<Vec<String>>,
    pub lint_generated: Option<bool>,
    pub max_file_size: Option<Size>,
}

/// `[cache]`: SR-CACHE decisions 3, 6 and 9.
#[derive(Debug, Default, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RawCache {
    pub enabled: Option<bool>,
    pub dir: Option<String>,
    pub max_size: Option<Size>,
}

/// `[fix]`: SR-ARCHITECTURE decision 18.
#[derive(Debug, Default, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RawFix {
    pub external_timeout: Option<Duration>,
    /// SR-CONFIG decision 11e (W-166): whether every rule's `auto` fix runs
    /// on save and from the agent hook, below the per-rule entries.
    pub on_edit: Option<bool>,
    /// SR-MULTI-FILE-FIXES decision 3 (SR-CONFIG decision 11g): whether a
    /// fix may edit several files, below the per-rule entries.
    pub multi_file: Option<MultiFile>,
}

/// `[fix] multi_file` and a rule entry's `multi_file`: SR-MULTI-FILE-FIXES
/// decision 3.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MultiFile {
    Auto,
    Suggest,
    Off,
}

impl MultiFile {
    pub fn name(self) -> &'static str {
        match self {
            MultiFile::Auto => "auto",
            MultiFile::Suggest => "suggest",
            MultiFile::Off => "off",
        }
    }
}

/// `[adapters]`: SR-LINTER decision 2.
#[derive(Debug, Default, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RawAdapters {
    pub enabled: Option<Vec<String>>,
    pub timeout: Option<Duration>,
}

/// `[deprecation]`: SR-BASELINE decision 6.
#[derive(Debug, Default, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RawDeprecation {
    pub until: Option<String>,
    pub expires: Option<String>,
    pub warn_from: Option<String>,
    pub warn_days: Option<i64>,
    pub on_touch: Option<String>,
}

/// `[exceptions]`: SR-BASELINE decision 9.
#[derive(Debug, Default, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RawExceptions {
    pub require_expiry: Option<bool>,
    pub warn_days: Option<i64>,
}

/// `[coverage]`: SR-MODULE-GRAPH decision 9. Values are checked when the
/// project loads.
#[derive(Debug, Default, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RawCoverage {
    /// The lcov report, relative to the config file; `--coverage` wins.
    pub report: Option<String>,
    /// `all` (default) or `public`.
    pub scope: Option<String>,
    /// Least line coverage per function, 0–100 (default 60).
    pub min: Option<i64>,
    /// `function` (default) or `patch`.
    pub mode: Option<String>,
    /// No report is an error, not a skip.
    pub require_report: Option<bool>,
    /// `skip` (default) or `all`.
    pub on_no_change_set: Option<String>,
    /// A regex: function names that are never judged.
    pub ignore_names: Option<String>,
    /// `[coverage.ignore]`: the deprecated spelling of `[snipeignore]`,
    /// read for one minor release.
    pub ignore: Option<RawCoverageIgnore>,
}

/// `[snipeignore]` (and its old spelling `[coverage.ignore]`):
/// SR-BASELINE decision 12.
#[derive(Debug, Default, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RawCoverageIgnore {
    pub require_expiry: Option<bool>,
    pub require_on_touch: Option<bool>,
    pub on_touch: Option<String>,
    pub on_touch_scope: Option<String>,
}

/// `[codeowners]`: where CODEOWNERS is and what it may leave out. The
/// `data/codeowners-coverage` rule reads it as its options, so it
/// serialises to the JSON the rule reads.
#[derive(Debug, Default, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RawCodeowners {
    /// The CODEOWNERS file, from the project root; by default the first of
    /// `.github/CODEOWNERS`, `CODEOWNERS`, `docs/CODEOWNERS` and
    /// `.gitlab/CODEOWNERS` that exists.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// A pattern that names no owner is meant (default `false`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_unowned: Option<bool>,
    /// Gitignore-style patterns of paths that need no owner.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ignore: Option<Vec<String>>,
}

/// `[css]`: which stylesheets are CSS Modules, and how the bundler maps class
/// names to `styles.x`. The `css-modules/*` rules and the graph read it; it
/// serialises to the JSON the native rules read as options.
#[derive(Debug, Default, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RawCss {
    /// Globs of module stylesheets, besides `*.module.css` and `*.module.scss`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub modules: Option<Vec<String>>,
    /// css-loader's `localsConvention`: `asIs` (default), `camelCase`,
    /// `camelCaseOnly`, `dashes` or `dashesOnly`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub modules_convention: Option<String>,
}

/// `[spell]`: the spell pack's options (SR-SPELL decision 7). The `spell/*`
/// rules read it as their options, so it serialises to the JSON they read.
#[derive(Debug, Default, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RawSpell {
    /// `en-US` or `en-GB`: `spell/locale-variant` reports the other
    /// locale's spellings. Unset, both are accepted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locale: Option<String>,
    /// Words the project accepts: never a known typo, an unknown word or a
    /// locale variant; `spell/suspicious-word` checks each one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub words: Option<Vec<String>>,
    /// More accepted words, one per line, `#` comments, merged with
    /// `words`; by default [`SPELL_WORDS_FILE`], relative to the config's
    /// folder (W-112). Not a rule option: the loader reads the file.
    #[serde(skip_serializing)]
    pub words_file: Option<String>,
}

/// `on_missing`: what a run does when a provider cannot build its table
/// (SR-RULE-PACKS decision 19).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OnMissing {
    /// Leave out the rules and the sorting that need the table, with one note.
    Skip,
    /// Stop the run, as a missing pack does.
    Error,
}

/// `[providers]` (W-145, SR-RULE-PACKS decision 19).
#[derive(Debug, Default, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RawProviders {
    /// Every provider's; default `skip`.
    pub on_missing: Option<OnMissing>,
    /// `[providers.tailwind]`: `@snipelint/provider-tailwind`.
    pub tailwind: Option<RawProviderTailwind>,
}

/// `[providers.tailwind]`.
#[derive(Debug, Default, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RawProviderTailwind {
    /// Overrides `[providers] on_missing` for this provider.
    pub on_missing: Option<OnMissing>,
    /// The project's Tailwind stylesheet, relative to the root config's
    /// folder. Unset: the first `.css` file that imports "tailwindcss", else
    /// Tailwind's own theme.
    pub stylesheet: Option<String>,
}

/// `[todo]`: what a TODO-style comment must carry (SR-CONFIG decision 11a,
/// W-131). The `*/todo-marker` rules read it as their options, so it
/// serialises to the JSON they read.
#[derive(Debug, Default, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RawTodo {
    /// The words that open a marker; `["TODO", "FIXME", "HACK"]` by default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// A ticket is required; `true` by default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub require_ticket: Option<bool>,
    /// A date is required; `false` by default. A date that is written is
    /// enforced either way.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub require_date: Option<bool>,
    /// A regular expression a whole ticket must match.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ticket_pattern: Option<String>,
    /// How many days before its date a marker is warned about; 14 by default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warn_days: Option<u32>,
}

/// `[tests]`: the tables about tests (SR-CONFIG decision 11a, W-131).
#[derive(Debug, Default, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RawTests {
    #[serde(default)]
    pub skip: RawTestsSkip,
}

/// `[tests.skip]`: what a skipped test must carry. The `*/skipped-test`
/// rules read it as their options.
#[derive(Debug, Default, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RawTestsSkip {
    /// A reason is required; `true` by default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub require_reason: Option<bool>,
    /// A `SKIP(…, date)` expiry is required; `true` by default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub require_expiry: Option<bool>,
    /// A ticket is required; `false` by default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub require_ticket: Option<bool>,
    /// A regular expression a whole ticket must match.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ticket_pattern: Option<String>,
    /// How many days before its expiry a skip is warned about; 14 by default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warn_days: Option<u32>,
}

/// `[commits]`: what a commit message must look like (SR-CONFIG decision
/// 11b, W-146). `git/commit-message` reads it as its options (the rule's
/// own options win), so it serialises to the JSON the rule reads.
#[derive(Debug, Default, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RawCommits {
    /// `conventional` (the default), `angular`, `gitmoji`, `custom` or `off`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preset: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub types: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scopes: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub require_scope: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject_max: Option<u32>,
    /// `lower`, `sentence` or `any`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject_case: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub require_body: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub breaking: Option<Vec<String>>,
    /// The regular expression a subject line must match, `preset = "custom"` only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pattern: Option<String>,
    #[serde(default, skip_serializing_if = "is_default")]
    pub ticket: RawGitTicket,
    #[serde(default, skip_serializing_if = "is_default")]
    pub skip: RawCommitsSkip,
}

/// `[commits.ticket]` and `[branches.ticket]`.
#[derive(Debug, Default, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RawGitTicket {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pattern: Option<String>,
    /// `[commits.ticket]` only: `subject`, `footer` or `either`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub place: Option<String>,
    /// `[branches.ticket]` only: every commit names the branch's ticket.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub match_commits: Option<bool>,
}

/// `[commits.skip]`: the commits `git/commit-message` passes over.
#[derive(Debug, Default, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RawCommitsSkip {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub merges: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reverts: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fixups: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub authors: Option<Vec<String>>,
}

/// `[branches]`: `git/branch-name` (SR-CONFIG decision 11b).
#[derive(Debug, Default, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RawBranches {
    /// A regular expression the whole name must match; empty or unset, the
    /// name is not checked (unless a ticket is required).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pattern: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_length: Option<u32>,
    /// Globs of the branches never checked.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub protected: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skip_authors: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "is_default")]
    pub ticket: RawGitTicket,
}

/// `[pr]`: `git/pr-size` and `git/pr-description` (SR-CONFIG decision 11b).
#[derive(Debug, Default, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RawPr {
    /// Warn above this many changed lines; 0 is off; 400 by default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_lines: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclude: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title_pattern: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub require_ticket: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_sections: Option<Vec<String>>,
}

fn is_default<T: Default + PartialEq>(v: &T) -> bool {
    *v == T::default()
}

/// `[commits] preset`'s values.
pub const COMMIT_PRESETS: &[&str] = &["conventional", "angular", "gitmoji", "custom", "off"];

/// The ticket pattern when `ticket_pattern` is not set (`ABC-123`).
pub const DEFAULT_TICKET_PATTERN: &str = "[A-Z][A-Z0-9]+-\\d+";
/// `[flags]`: SR-MODULE-GRAPH decision 11. The flag rules read it as their
/// options, so it serialises to the JSON they read.
#[derive(Debug, Default, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RawFlags {
    /// SDK presets: the accessor patterns snipe ships for each.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub presets: Option<Vec<String>>,
    /// Accessor patterns: a call with one `$NAME` slot.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accessors: Option<Vec<String>>,
    /// `allow` (default) or `registry-only`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inline: Option<String>,
    /// Days before a flag's `expires` that its reads warn.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warn_days: Option<Days>,
}

/// The values of `[flags] presets` (`snipe_graph::flags::PRESETS`).
pub const FLAG_PRESETS: &[&str] = &["launchdarkly", "unleash", "split", "openfeature", "growthbook", "flagsmith"];

/// The values of `[flags] inline`.
pub const FLAG_INLINE: &[&str] = &["allow", "registry-only"];

/// Where `[spell] words_file` points when it is not set: beside the rules
/// folder. A missing file there is no error; a missing file the config
/// names is.
pub const SPELL_WORDS_FILE: &str = ".snipe/spell/words.txt";

/// The values of `[spell] locale`.
pub const SPELL_LOCALES: &[&str] = &["en-US", "en-GB"];

/// The values of `[css] modules_convention`.
pub const CSS_MODULES_CONVENTIONS: &[&str] = &["asIs", "camelCase", "camelCaseOnly", "dashes", "dashesOnly"];

/// `[deps]`: SR-RULE-PACKS decision 15. The dependency rules read it as
/// their options, so it serialises to the JSON they read.
#[derive(Debug, Default, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RawDeps {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub severity: Option<RawDepsSeverity>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_release_age: Option<Days>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prerelease: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ignore: Option<Vec<RawDepsIgnore>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_snapshot_age: Option<Days>,
    /// The advisory sources `deps refresh` reads and merges, each on or
    /// off (W-128); unset, `registry` then `osv`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub advisory_sources: Option<Vec<RawAdvisorySource>>,
    /// What an agent's hook does with a vulnerable dependency, per
    /// advisory severity: `inform` (the default) or `block`. Never changes
    /// a CI verdict.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent: Option<RawDepsAgent>,
    /// `[deps.licence]`: `deps/licence` (W-129).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub licence: Option<RawDepsLicence>,
    /// `[deps.drift]`: `deps/version-drift` (W-129).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drift: Option<RawDepsDrift>,
    /// `[deps.runtime]`: `deps/runtime-agreement` (W-129).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub runtime: Option<RawDepsRuntime>,
}

/// `[deps.licence]`: globs over SPDX ids, checked before the defaults (a
/// configured `allow` lifts a default denial), the severity of an unknown
/// licence, and dated exceptions shaped as `[deps] ignore`'s.
#[derive(Debug, Default, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RawDepsLicence {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deny: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unknown: Option<GradeSeverity>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ignore: Option<Vec<RawDepsIgnore>>,
}

/// `[deps.drift]`: which range a monorepo's workspaces align to, and the
/// packages never compared.
#[derive(Debug, Default, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RawDepsDrift {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub policy: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ignore: Option<Vec<String>>,
}

/// The values of `[deps.drift] policy`.
pub const DRIFT_POLICIES: &[&str] = &["highest", "root"];

/// `[deps.runtime]`: the source that is the truth, per runtime.
#[derive(Debug, Default, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RawDepsRuntime {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<RawRuntimeSource>,
}

#[derive(Debug, Default, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RawRuntimeSource {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub node: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub python: Option<String>,
}

/// The names `[deps.runtime] source` takes (`deps/runtime-agreement`).
pub const RUNTIME_SOURCES_NODE: &[&str] = &["engines.node", "volta.node", ".nvmrc", ".node-version", ".tool-versions", "mise.toml"];
pub const RUNTIME_SOURCES_PYTHON: &[&str] = &["requires-python", ".python-version", ".tool-versions", "mise.toml"];

/// The kinds of advisory source: the wire shape a source speaks.
pub const ADVISORY_KINDS: &[&str] = &["registry", "osv"];

/// The advisory sources when `[deps] advisory_sources` is not set.
pub const DEFAULT_OSV_URL: &str = "https://api.osv.dev";

/// One `[deps] advisory_sources` entry.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RawAdvisorySource {
    pub name: String,
    pub kind: String,
    /// `osv`: the API's base URL (`https://api.osv.dev` when unset).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// `registry`: the npm registry to ask instead of the one `.npmrc` names.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub npm_url: Option<String>,
    /// `registry`: the Python index to ask instead of the one the project resolves.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pypi_url: Option<String>,
    #[serde(default = "yes")]
    pub enabled: bool,
}

fn yes() -> bool {
    true
}

/// `[deps] agent`: `inform` or `block`, per advisory severity.
#[derive(Debug, Default, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RawDepsAgent {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub critical: Option<AgentAction>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub high: Option<AgentAction>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub moderate: Option<AgentAction>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub low: Option<AgentAction>,
}

/// `inform` or `block`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AgentAction(pub String);

impl<'de> Deserialize<'de> for AgentAction {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        if matches!(s.as_str(), "inform" | "block") {
            return Ok(AgentAction(s));
        }
        Err(serde::de::Error::custom(format!("invalid agent action `{s}` (one of inform, block)")))
    }
}

/// `[deps] severity`: a severity, or `off`, per kind of finding.
#[derive(Debug, Default, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RawDepsSeverity {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub major: Option<GradeSeverity>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minor: Option<GradeSeverity>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub patch: Option<GradeSeverity>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deprecated: Option<GradeSeverity>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub yanked: Option<GradeSeverity>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lockfile: Option<GradeSeverity>,
    /// `deps/vulnerable`, by the advisory's severity (W-128).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub critical: Option<GradeSeverity>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub high: Option<GradeSeverity>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub moderate: Option<GradeSeverity>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub low: Option<GradeSeverity>,
}

/// `error`, `warn`, `info` or `off`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GradeSeverity(pub String);

impl<'de> Deserialize<'de> for GradeSeverity {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        if matches!(s.as_str(), "error" | "warn" | "info" | "off") {
            return Ok(GradeSeverity(s));
        }
        Err(serde::de::Error::custom(format!("invalid severity `{s}` (one of error, warn, info, off)")))
    }
}

/// One `[deps] ignore` entry: `"npm:typescript"`, or a dated one.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(untagged)]
pub enum RawDepsIgnore {
    Package(String),
    Dated(RawDatedIgnore),
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RawDatedIgnore {
    pub package: String,
    /// Only this advisory (an id or an alias) of the package (W-128).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub advisory: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub added_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

impl RawDepsIgnore {
    pub fn package(&self) -> &str {
        match self {
            RawDepsIgnore::Package(p) => p,
            RawDepsIgnore::Dated(d) => &d.package,
        }
    }
}

/// A number of days: an integer, or a string like `"7d"` or `"2w"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Days(pub u64);

impl<'de> Deserialize<'de> for Days {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Either {
            N(u64),
            S(String),
        }
        let parsed = match Either::deserialize(d)? {
            Either::N(n) => Some(n),
            Either::S(s) => {
                let s = s.trim();
                if let Some(n) = s.strip_suffix('d') {
                    n.trim().parse().ok()
                } else if let Some(n) = s.strip_suffix('w') {
                    n.trim().parse::<u64>().ok().map(|n| n * 7)
                } else {
                    None
                }
            }
        };
        parsed.map(Days).ok_or_else(|| serde::de::Error::custom("invalid number of days; write e.g. 7, \"7d\" or \"2w\""))
    }
}

/// `[daemon]`: SR-ARCHITECTURE decision 22.
#[derive(Debug, Default, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RawDaemon {
    pub idle_timeout: Option<Duration>,
}

/// `[lsp]`: SR-ARCHITECTURE decision 24.
#[derive(Debug, Default, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RawLsp {
    pub tree_cache: Option<usize>,
}

/// `[lint]`: SR-LINTER decision 3.
#[derive(Debug, Default, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RawLint {
    pub tagged_templates: Option<bool>,
    /// Lint the code of `@example` tags in JavaScript and TypeScript doc
    /// comments (SR-LINTER decision 3; W-178).
    pub jsdoc_examples: Option<bool>,
    /// Other tools' line suppressions read as `snipe-ignore` (SR-LINTER
    /// decision 6; W-94): `eslint`, `ruff`, `biome`.
    pub ignore_aliases: Option<Vec<String>>,
}

/// The values `[lint] ignore_aliases` takes.
pub const IGNORE_ALIASES: &[&str] = &["eslint", "ruff", "biome"];

/// `[agents]`: SR-AGENT-SURFACES decision 6. The names are checked
/// against the agents of the matrix by `snipe-agents`, which knows them.
#[derive(Debug, Default, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RawAgents {
    pub targets: Option<Vec<String>>,
    pub command: Option<String>,
}

/// `[reviews]`: SR-AGENT-SURFACES decision 10 (W-133). The skill
/// `snipe-rules-from-reviews` reads it; the engine only validates it,
/// so a typo fails the load (SR-CONFIG decision 5) and nothing fetches
/// (L5).
#[derive(Debug, Default, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RawReviews {
    pub platform: Option<String>,
    pub url: Option<String>,
    pub min_repeats: Option<u32>,
    pub min_reviewers: Option<u32>,
    pub window: Option<String>,
}

/// The values of `[reviews] platform`.
pub const REVIEW_PLATFORMS: &[&str] = &["github", "gitlab", "bitbucket", "bitbucket-datacenter", "azure"];

/// `[reviews] window`: a whole number and a unit, `d`, `w`, `m` (months)
/// or `y` — `"6m"`, `"90d"`.
pub fn is_review_window(s: &str) -> bool {
    let Some(unit) = s.chars().last() else { return false };
    let n = &s[..s.len() - unit.len_utf8()];
    matches!(unit, 'd' | 'w' | 'm' | 'y') && !n.is_empty() && !n.starts_with('0') && n.chars().all(|c| c.is_ascii_digit())
}

/// `[markdown]`: L3 decision 8.
#[derive(Debug, Default, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RawMarkdown {
    pub lint_code_blocks: Option<bool>,
}

/// A byte size: an integer, or a string like `"1 MiB"` or `"512MB"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Size(pub u64);

impl<'de> Deserialize<'de> for Size {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Either {
            N(u64),
            S(String),
        }
        match Either::deserialize(d)? {
            Either::N(n) => Ok(Size(n)),
            Either::S(s) => parse_size(&s).map(Size).ok_or_else(|| {
                serde::de::Error::custom(format!("invalid size `{s}`; write e.g. 1048576, \"1 MiB\" or \"512MB\""))
            }),
        }
    }
}

fn parse_size(s: &str) -> Option<u64> {
    let s = s.trim();
    let split = s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len());
    let n: u64 = s[..split].parse().ok()?;
    let mult = match s[split..].trim().to_ascii_lowercase().as_str() {
        "" | "b" => 1,
        "kb" => 1_000,
        "kib" => 1 << 10,
        "mb" => 1_000_000,
        "mib" => 1 << 20,
        "gb" => 1_000_000_000,
        "gib" => 1 << 30,
        _ => return None,
    };
    n.checked_mul(mult)
}

/// A duration: integer seconds, or a string like `"5s"` or `"500ms"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Duration(pub std::time::Duration);

impl<'de> Deserialize<'de> for Duration {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Either {
            N(u64),
            S(String),
        }
        let parsed = match Either::deserialize(d)? {
            Either::N(n) => Some(std::time::Duration::from_secs(n)),
            Either::S(s) => {
                let s = s.trim();
                if let Some(ms) = s.strip_suffix("ms") {
                    ms.trim().parse().ok().map(std::time::Duration::from_millis)
                } else if let Some(sec) = s.strip_suffix('s') {
                    sec.trim().parse().ok().map(std::time::Duration::from_secs)
                } else {
                    None
                }
            }
        };
        parsed.map(Duration).ok_or_else(|| serde::de::Error::custom("invalid duration; write e.g. 5, \"5s\" or \"500ms\""))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes() {
        assert_eq!(parse_size("1 MiB"), Some(1 << 20));
        assert_eq!(parse_size("512MB"), Some(512_000_000));
        assert_eq!(parse_size("12"), Some(12));
        assert_eq!(parse_size("1 parsec"), None);
    }

    #[test]
    fn review_windows() {
        for ok in ["6m", "90d", "2w", "1y", "12m"] {
            assert!(is_review_window(ok), "{ok}");
        }
        for bad in ["", "m", "0m", "06m", "6", "6 months", "6h", "-6m"] {
            assert!(!is_review_window(bad), "{bad}");
        }
    }
}
