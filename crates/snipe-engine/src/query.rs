//! What a rule set says about itself: every rule, the rules that apply to
//! one file, and why one rule is or isn't active (SR-CLI-MCP decision 5).
//! `snipe rules`, `explain` and the MCP tools `list_rules`,
//! `rules_for_path`, `explain_rule` and `trace_rule` all call these, so
//! both surfaces stay thin (decision 6).

use crate::{EngineError, Project};
use snipe_config::RuleConfig;
use snipe_core::{Diagnostic, FixClass, Language};
use snipe_rules::{LoadedRule, Security};
use std::path::{Path, PathBuf};

/// A severity as config spells it; `off` when a rule does not run.
pub fn severity_name(cfg: &Option<RuleConfig>) -> String {
    cfg.as_ref().and_then(|c| c.severity).map(|s| s.name().to_owned()).unwrap_or_else(|| "off".into())
}

/// One rule in a listing: the card `rules_for_path` returns (SR-CLI-MCP
/// decision 7, about 60 tokens).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuleRow {
    pub id: String,
    pub title: String,
    /// The default severity in a listing; the effective one for a file.
    pub severity: String,
    pub fix: FixClass,
    pub source: String,
    pub preview: bool,
    /// The rule's frontmatter `tags:`.
    pub tags: Vec<String>,
    /// CWE, OWASP and severity, for a security rule (SR-RULE-FORMAT
    /// decision 2a).
    pub security: Option<Security>,
    /// The source rules this one reimplements, `<tool>/<rule>`
    /// (SR-RULE-FORMAT decision 2; the `snipe-port-rule` skill's lookup).
    pub ported_from: Vec<String>,
}

impl RuleRow {
    /// `rules --tag`: `security`, `cwe:<n>`, `owasp:<category>`, or one of
    /// the rule's `tags:`.
    pub fn has_tag(&self, tag: &str) -> bool {
        self.tags.iter().any(|t| t == tag) || self.security.as_ref().is_some_and(|s| s.matches_tag(tag))
    }
}

/// Why a rule is or isn't active (`rules --why`, MCP `trace_rule`).
#[derive(Clone, Debug)]
pub struct RuleWhy {
    pub id: String,
    pub title: String,
    pub source: String,
    pub path: String,
    /// The folder the rule's pack was loaded from (SR-PACK-LOOKUP
    /// decision 8); `None` for a local rule.
    pub pack_dir: Option<String>,
    pub shadows: Vec<String>,
    pub enabled_by: Option<String>,
    pub default: String,
    pub preview: bool,
    /// The rule's own fix rung.
    pub fix: String,
    /// The rung a config entry lowered it to, and the entry that did
    /// (SR-LAW-4 decision 16): for `--for`'s file, else the project root.
    pub fix_lowered: Option<(String, String)>,
    /// Whether its `auto` fix runs on save and from the agent hook, and
    /// what set it (SR-CONFIG decision 11e): for `--for`'s file, else the
    /// project root.
    pub on_edit: (bool, String),
    /// Whether its fix may edit several files, and what set it
    /// (SR-CONFIG decision 11g): for `--for`'s file, else the project root.
    pub multi_file: (snipe_config::MultiFile, String),
    /// The rule's `fix_target:` and the target it meets or misses, with
    /// its source (SR-RULE-FORMAT decision 2c), for `--for`'s file, else
    /// the project root.
    pub fix_target: Option<(String, String)>,
    /// The rule's `finding_target:` and the target it meets or misses, with
    /// its source (SR-RULE-FORMAT decision 2d), as `fix_target` is.
    pub finding_target: Option<(String, String)>,
    pub for_file: Option<WhyForFile>,
}

/// The file half of [`RuleWhy`].
#[derive(Clone, Debug)]
pub struct WhyForFile {
    /// Relative to the project root.
    pub file: String,
    /// Each config layer that sets the rule, and the value it sets.
    pub set_by: Vec<(String, String)>,
    /// The rule's language and `files` globs admit the file.
    pub applies: bool,
    /// The effective severity there; `off` when it does not apply.
    pub severity: String,
    /// What the rule reports in the file, when the file exists.
    pub diagnostics: Vec<Diagnostic>,
    /// For a `match:` rule that applies to an existing file: which clause
    /// held or failed on each candidate node (`match --explain`).
    pub matches: Option<crate::MatchReport>,
}

fn row(r: &LoadedRule, severity: String) -> RuleRow {
    RuleRow {
        id: r.rule.id.clone(),
        title: r.rule.title.clone(),
        severity,
        fix: r.rule.fix,
        source: r.source.label(),
        preview: r.preview_blocked,
        tags: r.rule.tags.clone(),
        security: r.rule.security.clone(),
        ported_from: r.rule.ported_from.clone(),
    }
}

impl Project {
    /// Every rule, with its default severity, in id order.
    pub fn list_rules(&self) -> Vec<RuleRow> {
        self.compiled.iter().map(|c| row(&c.loaded, severity_name(&c.loaded.default))).collect()
    }

    /// A path as the engine sees it: absolute, and relative to the root.
    /// It need not exist (`config --print --for`, MCP `check_snippet`).
    pub(crate) fn locate_path(&self, file: &Path) -> (PathBuf, String) {
        let abs = std::fs::canonicalize(file).unwrap_or_else(|_| {
            if file.is_absolute() { file.to_path_buf() } else { std::env::current_dir().map(|d| d.join(file)).unwrap_or_else(|_| file.to_path_buf()) }
        });
        let rel = snipe_core::normalize_path(abs.strip_prefix(self.root()).unwrap_or(&abs));
        (abs, rel)
    }

    /// [`Project::locate_path`], and the file's language.
    pub(crate) fn locate(&self, file: &Path) -> Result<(PathBuf, String, Language), EngineError> {
        let (abs, rel) = self.locate_path(file);
        let Some(language) = Language::from_path(&abs) else {
            return Err(EngineError::Usage(format!("`{}` is not a file snipe checks (no known extension)", snipe_core::normalize_path(file))));
        };
        Ok((abs, rel, language))
    }

    /// The rules that run on `file`, with their effective severity; rules
    /// that are off there are left out.
    pub fn rules_for(&self, file: &Path) -> Result<Vec<RuleRow>, EngineError> {
        let (abs, rel, language) = self.locate(file)?;
        let layers = self.config.layers_for(&abs);
        Ok(self
            .compiled
            .iter()
            .filter(|c| c.applies_to_language(language) && c.applies_to_path(&rel))
            .map(|c| row(&c.loaded, severity_name(&self.rules.effective(&c.loaded, &layers))))
            .filter(|r| r.severity != "off")
            .collect())
    }

    /// A rule of this project by id, or an error naming the nearest id.
    /// Whether `r`'s `auto` fix runs on save and from the agent hook under
    /// `layers`, and what set it (SR-CONFIG decision 11e). Lowest first:
    /// the rule's own default, `[fix] on_edit`, then the rule entries in
    /// layer order, the last naming it winning.
    pub fn on_edit(&self, r: &LoadedRule, layers: &[snipe_config::Layer]) -> (bool, String) {
        if let Some((v, source)) = layers.iter().rev().find_map(|l| l.rules.get(&r.rule.id).and_then(|s| s.on_edit()).map(|v| (v, l.source.clone()))) {
            return (v, source);
        }
        if let Some(set) = self.config.fix_on_edit_source() {
            return set;
        }
        let own = if r.rule.on_edit { "the rule's default" } else { "the rule's default (`on_edit: false`)" };
        (r.rule.on_edit, own.to_owned())
    }

    /// Whether `r`'s fix may edit several files under `layers`, and what
    /// set it (SR-CONFIG decision 11g): the rule entries in layer order,
    /// the last naming it winning, then `[fix] multi_file`, then `auto`.
    pub fn multi_file(&self, r: &LoadedRule, layers: &[snipe_config::Layer]) -> (snipe_config::MultiFile, String) {
        self.multi_file_of(&r.rule.id, layers)
    }

    pub(crate) fn multi_file_of(&self, id: &str, layers: &[snipe_config::Layer]) -> (snipe_config::MultiFile, String) {
        if let Some(set) = layers.iter().rev().find_map(|l| l.rules.get(id).and_then(|s| s.multi_file()).map(|v| (v, l.source.clone()))) {
            return set;
        }
        self.config.fix_multi_file_source().unwrap_or((snipe_config::MultiFile::Auto, "default".to_owned()))
    }

    /// `rules --why`'s `fix target:` line: the rule's requirement, and the
    /// target `abs` resolves to with its source.
    fn fix_target_why(&self, r: &LoadedRule, abs: &Path) -> Option<(String, String)> {
        let t = r.rule.fix_target.as_ref()?;
        let id = Some(r.rule.id.as_str());
        let got = match t {
            snipe_rules::FixTarget::Python(_) => {
                let p = self.python_target(abs, id);
                match p.value {
                    Some(v) => format!("python {} ({})", crate::targets::dotted(&v), p.source),
                    None => p.source,
                }
            }
            snipe_rules::FixTarget::Browsers(_) => {
                let b = self.browsers_target(abs, id);
                match b.value {
                    Some(v) => format!("{} ({})", v.iter().map(|(n, x)| format!("{n} >= {}", crate::targets::dotted(x))).collect::<Vec<_>>().join(", "), b.source),
                    None => b.source,
                }
            }
        };
        Some((t.label(), got))
    }

    /// `rules --why`'s `finding target:` line.
    fn finding_target_why(&self, r: &LoadedRule, abs: &Path) -> Option<(String, String)> {
        let t = r.rule.finding_target.as_ref()?;
        let p = self.python_target(abs, Some(r.rule.id.as_str()));
        let got = match p.value {
            Some(v) if t.admits(&v) => format!("python {} ({}): the rule runs", crate::targets::dotted(&v), p.source),
            Some(v) => format!("python {} ({}): the rule is quiet", crate::targets::dotted(&v), p.source),
            None => format!("{}: the rule is quiet until the target is known; `[targets] python` in snipe.toml, or `requires-python`, turns it on where the range holds", p.source),
        };
        Some((t.label(), got))
    }

    /// The rules whose `auto` fix waits for `snipe fix` in `abs`: save
    /// and the agent hook leave them (SR-LAW-4 decision 12).
    pub(crate) fn on_edit_held(&self, abs: &Path) -> std::collections::BTreeSet<String> {
        let layers = self.config.layers_for(abs);
        self.compiled.iter().filter(|c| !self.on_edit(&c.loaded, &layers).0).map(|c| c.id().to_owned()).collect()
    }

    pub fn find_rule(&self, id: &str) -> Result<&LoadedRule, EngineError> {
        self.rules.get(id).ok_or_else(|| {
            let near = snipe_config::did_you_mean(id, self.rules.rules.iter().map(|r| r.rule.id.as_str()))
                .map(|n| format!("; did you mean `{n}`?"))
                .unwrap_or_default();
            EngineError::Usage(format!("unknown rule `{id}`{near}"))
        })
    }

    /// Why `id` is active, from which source, and — with a file — what
    /// config sets it there and what it reports.
    pub fn rule_why(&mut self, id: &str, file: Option<&Path>) -> Result<RuleWhy, EngineError> {
        let r = self.find_rule(id)?.clone();
        let mut why = RuleWhy {
            id: id.to_owned(),
            title: r.rule.title.clone(),
            source: r.source.label(),
            path: snipe_core::normalize_path(&r.rule.path),
            pack_dir: match &r.source {
                snipe_rules::RuleSource::Pack { dir, .. } => Some(snipe_core::normalize_path(dir)),
                snipe_rules::RuleSource::Local => None,
            },
            shadows: r.shadows.clone(),
            enabled_by: r.enabled_by.clone(),
            default: severity_name(&r.default),
            preview: r.preview_blocked,
            fix: r.rule.fix.name().to_owned(),
            fix_lowered: None,
            on_edit: self.on_edit(&r, &self.config.layers_for(self.root())),
            multi_file: self.multi_file(&r, &self.config.layers_for(self.root())),
            fix_target: self.fix_target_why(&r, &self.root().join("_")),
            finding_target: self.finding_target_why(&r, &self.root().join("_")),
            for_file: None,
        };
        let lowered = |layers: &[snipe_config::Layer]| -> Option<(String, String)> {
            let cfg = self.rules.effective(&r, layers)?;
            let f = cfg.fix?;
            let source = layers.iter().rev().find(|l| l.rules.get(id).and_then(|s| s.fix()).is_some()).map(|l| l.source.clone()).unwrap_or_default();
            Some((f.name().to_owned(), source))
        };
        let Some(file) = file else {
            why.fix_lowered = lowered(&self.config.layers_for(self.root()));
            return Ok(why);
        };
        let (abs, rel, language) = self.locate(file)?;
        let layers = self.config.layers_for(&abs);
        why.fix_lowered = lowered(&layers);
        why.on_edit = self.on_edit(&r, &layers);
        why.multi_file = self.multi_file(&r, &layers);
        why.fix_target = self.fix_target_why(&r, &abs);
        why.finding_target = self.finding_target_why(&r, &abs);
        let set_by = layers
            .iter()
            .filter(|l| l.rules.contains_key(id))
            .map(|l| {
                let s = &l.rules[id];
                let mut v = s.severity().unwrap_or("(options)").to_owned();
                if let Some(f) = s.fix() {
                    v.push_str(&format!(", fix = {f}"));
                }
                if let Some(o) = s.on_edit() {
                    v.push_str(&format!(", on_edit = {o}"));
                }
                if let Some(m) = s.multi_file() {
                    v.push_str(&format!(", multi_file = {}", m.name()));
                }
                (l.source.clone(), v)
            })
            .collect();
        let applies = self.compiled.iter().find(|c| c.id() == id).is_some_and(|c| c.applies_to_language(language) && c.applies_to_path(&rel));
        let severity = if applies { severity_name(&self.rules.effective(&r, &layers)) } else { "off".into() };
        let is_match = self.compiled.iter().any(|c| c.id() == id && matches!(c.matcher, crate::Matcher::Match(_)));
        let matches = if applies && is_match && abs.is_file() { self.explain_match(id, &abs).ok() } else { None };
        let diagnostics = if applies && abs.is_file() { self.check(&[abs])?.diagnostics.into_iter().filter(|d| d.rule == id).collect() } else { Vec::new() };
        why.for_file = Some(WhyForFile { file: rel, set_by, applies, severity, diagnostics, matches });
        Ok(why)
    }

    /// The project that governs the first path (its folder for a file), or
    /// the current folder when there is none — what every command loads.
    pub fn load_for(paths: &[PathBuf], options: crate::EngineOptions) -> Result<Project, EngineError> {
        let start = paths.first().cloned().unwrap_or_else(|| PathBuf::from("."));
        let start = if start.is_file() { start.parent().map(Path::to_path_buf).unwrap_or_else(|| PathBuf::from(".")) } else { start };
        let start = if start.as_os_str().is_empty() { PathBuf::from(".") } else { start };
        Project::load(&start, options)
    }

    /// Check `code` as if it were the text of `file`, which need not exist
    /// (MCP `check_snippet`): the `check` report of that one file.
    pub fn check_snippet(&self, file: &Path, code: &str) -> Result<crate::CheckReport, EngineError> {
        let (abs, rel, language) = self.locate(file)?;
        let mut diagnostics = self.check_source(&rel, language, code);
        // `check` reports an unformatted file too (SR-FORMATTER decision 1).
        diagnostics.extend(crate::format::check_diagnostic(self, &crate::FileEntry { abs, rel: rel.clone(), language }, code));
        let mut report = crate::CheckReport { diagnostics, skipped: Vec::new(), files_checked: 1, warnings: self.warnings.clone(), as_of: None, profile: None, new_code: None, types: self.types.report() };
        // The file's own rules ran, on this text: the baseline applies to
        // them as `check` applies it (SR-BASELINE).
        self.apply_ignore_file(&mut report.diagnostics);
        let ran = crate::baseline::Ran { files: [rel.clone()].into(), scopes: vec![rel], project: false };
        self.apply_baselines(&mut report, Vec::new(), &ran);
        self.finish(&mut report);
        report.diagnostics.sort_by(|a, b| a.sort_key().cmp(&b.sort_key()));
        Ok(report)
    }

    /// Fix `code` as if it were the text of `file`, applying `auto` fixes
    /// and then the format step, as `fix` does; nothing is written.
    pub fn fix_snippet(&self, file: &Path, code: &str) -> Result<crate::FileFix, EngineError> {
        let (abs, rel, language) = self.locate(file)?;
        let entry = crate::FileEntry { abs, rel, language };
        let options = crate::FixOptions { unsafe_fixes: false, dry_run: true, trace: false, ..Default::default() };
        Ok(crate::fix::fix_text(self, &entry, code, &options, self.formats(&entry), false, crate::files::Tree::Disk))
    }
}

impl crate::EngineOptions {
    /// The environment's options narrowed by `--lang` and `--rule`.
    pub fn with_filters(languages: &[String], rules: &[String]) -> Result<crate::EngineOptions, String> {
        let mut o = crate::EngineOptions::from_env();
        if !languages.is_empty() {
            let mut set = std::collections::BTreeSet::new();
            for l in languages {
                match Language::from_name(l) {
                    Some(lang) => {
                        set.insert(lang);
                    }
                    None => {
                        let near = snipe_config::did_you_mean(l, Language::ALL.iter().map(|x| x.name()))
                            .map(|n| format!("; did you mean `{n}`?"))
                            .unwrap_or_default();
                        return Err(format!("unknown language `{l}` in --lang{near}"));
                    }
                }
            }
            o.languages = Some(set);
        }
        if !rules.is_empty() {
            o.rules = Some(rules.to_vec());
        }
        Ok(o)
    }
}
