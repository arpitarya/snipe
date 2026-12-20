//! The merged rule set of one project: packs in `extends` order, then local
//! rules, with SR-RULE-PACKS decision 14's precedence.

use crate::LoadError;
use crate::engine_rules::engine_rule;
use crate::search::PackSearch;
use crate::pack::{ExtendsSpec, RulePack, first_party_npm, first_party_pypi, load_pack_cached, load_rules_dir};
use crate::rule::{RESERVED_NAMESPACES, RuleFile, Stability};
use snipe_cache::{Key, KeyBuilder};
use snipe_config::{Config, Layer, PresetScope, RuleConfig, RuleSetting};
use snipe_core::{FixClass, Severity};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::PathBuf;
use std::sync::Arc;

/// Where a rule came from; named in `rules --why` and the JSON output
/// (decision 5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RuleSource {
    Local,
    Pack { name: String, version: String, first_party: bool, dir: PathBuf },
}

impl RuleSource {
    pub fn label(&self) -> String {
        match self {
            RuleSource::Local => "local".into(),
            RuleSource::Pack { name, version, .. } => format!("{name}@{version}"),
        }
    }
}

/// One rule as loaded, with the settings it runs with when no config
/// layer changes them. `default: None` is loaded but not switched on.
#[derive(Clone, Debug)]
pub struct LoadedRule {
    pub rule: Arc<RuleFile>,
    pub source: RuleSource,
    pub default: Option<RuleConfig>,
    /// Which `extends` entry or `rules_dir` switched it on.
    pub enabled_by: Option<String>,
    /// The rules it shadows, lowest precedence first (`rules --why`).
    pub shadows: Vec<String>,
    /// The pack's `data/` tables.
    pub data: Arc<BTreeMap<String, Arc<serde_json::Value>>>,
    /// A preview pack rule without `preview = true` never runs.
    pub preview_blocked: bool,
    /// An `external` fixer may run (decision 12).
    pub external_allowed: bool,
}

pub struct LoadOptions<'a> {
    pub search: PackSearch,
    /// Whether the engine registers a `native:` id (SR-ARCHITECTURE
    /// decision 15b).
    pub known_native: &'a dyn Fn(&str) -> bool,
}

/// The rule set of a project.
#[derive(Debug)]
pub struct RuleSet {
    /// Sorted by id.
    pub rules: Vec<LoadedRule>,
    pub packs: Vec<(String, PathBuf)>,
    pub warnings: Vec<String>,
    /// The scopes the presets ship, in `extends` order; the project's
    /// config puts them in front of its own (SR-CONFIG decision 4).
    pub preset_scopes: Vec<PresetScope>,
    /// What each preset sets for the engine's own `git/*` rules, in
    /// `extends` order, labelled by the preset: the lowest layers of those
    /// rules' settings, below the project's `[rules]` (SR-CONFIG decision
    /// 11b, W-146). No pack holds an engine rule, so these are not in
    /// `rules`.
    pub engine_settings: Vec<(String, BTreeMap<String, RuleSetting>)>,
    /// The preview rules a preset or the config turns on that do not run
    /// because `preview = true` is not set, sorted: `snipe/preview-off`
    /// names them (SR-RULE-PACKS decision 9, W-209).
    pub preview_skipped: Vec<String>,
    pub fingerprint: Key,
}

fn to_config(rule: &RuleFile, setting: Option<&RuleSetting>) -> Option<RuleConfig> {
    let mut options = rule.default_options();
    let severity = match setting.and_then(|s| s.severity()) {
        Some("off") => return None,
        Some(s) => Severity::parse(s).unwrap_or(rule.severity),
        None => rule.severity,
    };
    if let Some(o) = setting.and_then(|s| s.options()) {
        options.extend(o.iter().map(|(k, v)| (k.clone(), v.clone())));
    }
    let fix = lowered(rule.fix, setting);
    Some(RuleConfig { severity: Some(severity), options, fix, on_edit: setting.and_then(|s| s.on_edit()) })
}

/// The rung an entry lowers a rule of class `own` to (SR-LAW-4 decision 16);
/// `None` when it names none, or names the rule's own.
fn lowered(own: FixClass, setting: Option<&RuleSetting>) -> Option<FixClass> {
    setting.and_then(|s| s.fix()).and_then(FixClass::parse).filter(|f| *f > own)
}

/// A `fix` that would raise the rule's class: exit 2, naming the rule's own
/// rung (SR-LAW-4 decision 16).
fn check_fix(id: &str, own: FixClass, setting: &RuleSetting, file: &std::path::Path, errors: &mut Vec<LoadError>) {
    if let Some(f) = setting.fix().and_then(FixClass::parse)
        && f < own
    {
        errors.push(LoadError::new(
            Some(file.to_owned()),
            format!("rule `{id}`: `fix = \"{f}\"` would raise its fix, which is `{own}`; a project may only lower a rule's fix"),
            "a rule's fix is only as safe as its author could prove, so a project can make it weaker but never claim a stronger rung (SR-LAW-4 decision 16)",
            format!("rule `{id}` keeps a fix no stronger than `{own}`"),
        ));
    }
}

fn check_options(rule: &RuleFile, setting: &RuleSetting, file: &std::path::Path, errors: &mut Vec<LoadError>) {
    let Some(options) = setting.options() else { return };
    for (name, value) in options {
        match rule.options.get(name) {
            None => {
                let near = snipe_config::did_you_mean(name, rule.options.keys().map(String::as_str))
                    .map(|n| format!("; did you mean `{n}`?"))
                    .unwrap_or_default();
                errors.push(LoadError::new(
                    Some(file.to_owned()),
                    format!("rule `{}` has no option `{name}`{near}", rule.id),
                    "an option the rule does not define would be ignored, and the rule would run with its default without a word",
                    format!("rule `{}` runs with the option you set", rule.id),
                ));
            }
            Some(spec) if !spec.accepts(value) => {
                let detail = match crate::calls::parse_call_items(value) {
                    Err(e) if spec.kind == "call[]" => format!(": {e}"),
                    _ => String::new(),
                };
                errors.push(LoadError::new(
                    Some(file.to_owned()),
                    format!("rule `{}` option `{name}` must be a `{}`{detail}", rule.id, spec.kind),
                    "the rule reads the option as that type, and a value of another type would be read as something it is not (SR-LINTER decision 5)",
                    format!("rule `{}` runs with the option as you set it", rule.id),
                ))
            }
            Some(_) => {}
        }
    }
}

impl RuleSet {
    pub fn load(config: &Config, options: &LoadOptions) -> Result<RuleSet, Vec<LoadError>> {
        let mut errors = Vec::new();
        let mut warnings = Vec::new();
        let config_file = config.root_file().map(|p| p.to_owned());
        let mut merged: BTreeMap<String, LoadedRule> = BTreeMap::new();
        let mut loaded_packs: Vec<(PathBuf, Arc<RulePack>)> = Vec::new();
        let mut key = KeyBuilder::new("ruleset");
        let mut preset_scopes: Vec<PresetScope> = Vec::new();
        let mut engine_settings: Vec<(String, BTreeMap<String, RuleSetting>)> = Vec::new();

        // Each entry, with the presets that extended it (outermost first):
        // a preset's own `extends` are resolved before its `[rules]`, so
        // the preset's settings win (SR-RULE-PACKS decision 3).
        let mut queue: VecDeque<(String, Vec<String>, bool)> = config.extends().iter().map(|s| (s.to_string(), Vec::new(), false)).collect();
        while let Some((spec_owned, via, expanded)) = queue.pop_front() {
            let spec_text = &spec_owned;
            let label = match via.last() {
                Some(v) => format!("{spec_text} (extended by {v})"),
                None => spec_text.clone(),
            };
            // The engine's own preset: the engine reads it, no pack does.
            if spec_text == crate::TESTS_PRESET && via.is_empty() {
                continue;
            }
            let spec = match ExtendsSpec::parse(spec_text) {
                Ok(s) => s,
                Err(e) => {
                    errors.push(LoadError::new(
                        config_file.clone(),
                        e,
                        "`extends` names a preset or a pack in one of four forms, and snipe cannot tell which one this is",
                        "the entry loads the preset or pack it names",
                    ));
                    continue;
                }
            };
            let dir = match &spec {
                ExtendsSpec::FirstParty { pack, .. } => options.search.find_first_party(pack),
                ExtendsSpec::Npm(name) => options.search.find_npm(name),
                ExtendsSpec::Pypi(name) => options.search.find_pypi(name),
                ExtendsSpec::Path(p) => Some(config.config_dir().join(p)).filter(|d| d.join("snipe-pack.toml").is_file()),
            };
            let Some(dir) = dir else {
                let msg = match &spec {
                    ExtendsSpec::FirstParty { pack, .. } => options.search.missing_first_party_in(&label, pack),
                    ExtendsSpec::Npm(n) => format!("`{spec_text}`: no `{n}` with a snipe-pack.toml in node_modules{}", options.search.searched(true, false)),
                    ExtendsSpec::Pypi(n) => format!("`{spec_text}`: `{n}` is not installed in the Python environment{}", options.search.searched(false, true)),
                    ExtendsSpec::Path(p) => format!("`{spec_text}`: no snipe-pack.toml in `{p}`"),
                };
                errors.push(LoadError::new(
                    config_file.clone(),
                    msg,
                    "the config extends a pack that is not installed where snipe looked, so its rules and presets are missing",
                    "the pack loads and its presets apply",
                ));
                continue;
            };
            let first_party_origin = match &spec {
                ExtendsSpec::FirstParty { .. } => true,
                ExtendsSpec::Npm(name) => first_party_npm(name).is_some(),
                ExtendsSpec::Pypi(name) => first_party_pypi(name).is_some(),
                ExtendsSpec::Path(_) => false,
            };
            let pack = match loaded_packs.iter().find(|(d, _)| *d == dir) {
                Some((_, p)) => p.clone(),
                None => match load_pack_cached(&dir, first_party_origin) {
                    Ok(p) => {
                        key.push(p.label());
                        key.push(p.data_hash.0);
                        loaded_packs.push((dir.clone(), p.clone()));
                        p
                    }
                    Err(e) => {
                        errors.extend(e);
                        continue;
                    }
                },
            };
            if let ExtendsSpec::FirstParty { pack: short, .. } = &spec
                && !pack.first_party
            {
                errors.push(LoadError::new(
                    Some(dir.clone()),
                    format!("`{spec_text}` resolved to {}, which is not the first-party pack `{short}`", pack.label()),
                    "the `snipe:` prefix is reserved for the packs snipe ships, and a pack that merely carries the name is another author's",
                    "`snipe:` names snipe's own pack, and a third-party pack is extended by its own name",
                ));
                continue;
            }
            let source = RuleSource::Pack {
                name: pack.manifest.name.clone(),
                version: pack.manifest.version.clone(),
                first_party: pack.first_party,
                dir: pack.dir.clone(),
            };
            let external_allowed = config.allow_pack_fixers().iter().any(|n| *n == pack.manifest.name);
            // Every rule of the pack is loaded; a later pack shadows an
            // earlier one for the same id (decision 14).
            for rule in &pack.rules {
                let entry = merged.get(&rule.id);
                let same_pack = entry.is_some_and(|e| e.source == source);
                if same_pack {
                    continue;
                }
                let mut shadows = entry.map(|e| e.shadows.clone()).unwrap_or_default();
                if let Some(e) = entry {
                    shadows.push(e.source.label());
                }
                let preview_blocked = rule.stability == Stability::Preview && !config.preview();
                // A `graph/` rule two first-party packs ship is one rule over
                // both packs' languages (SR-RULE-PACKS decision 2).
                // Shared with the pack, not copied (W-172), unless merged.
                let mut rule = rule.clone();
                if let Some(e) = entry
                    && rule.namespace() == "graph"
                    && pack.first_party
                    && matches!(&e.source, RuleSource::Pack { first_party: true, .. })
                {
                    let rule = Arc::make_mut(&mut rule);
                    let mut languages = e.rule.languages.clone();
                    languages.extend(rule.languages.iter().filter(|l| !e.rule.languages.contains(l)));
                    let mut examples = e.rule.examples.clone();
                    examples.extend(rule.examples.iter().filter(|x| !e.rule.examples.iter().any(|y| y.language == x.language)).cloned());
                    let mut cases = e.rule.cases.clone();
                    cases.extend(rule.cases.iter().cloned());
                    rule.languages = languages;
                    rule.examples = examples;
                    rule.cases = cases;
                }
                merged.insert(
                    rule.id.clone(),
                    LoadedRule {
                        rule,
                        source: source.clone(),
                        default: None,
                        enabled_by: None,
                        shadows,
                        data: pack.data.clone(),
                        preview_blocked,
                        external_allowed,
                    },
                );
            }
            if let ExtendsSpec::FirstParty { preset, .. } = &spec
                && !expanded
                && let Some(p) = pack.presets.get(preset)
                && !p.extends.is_empty()
            {
                let mut chain = via.clone();
                chain.push(spec_text.clone());
                queue.push_front((spec_text.clone(), via.clone(), true));
                for parent in p.extends.iter().rev() {
                    if chain.contains(parent) {
                        errors.push(LoadError::new(
                            Some(pack.dir.clone()),
                            format!("presets extend each other in a cycle: {} → {parent}", chain.join(" → ")),
                            "a preset that extends itself, through others, has no first rule to start from",
                            "the presets form a chain that ends, and each loads once",
                        ));
                        continue;
                    }
                    queue.push_front((parent.clone(), chain.clone(), false));
                }
                continue;
            }
            let enabled: Vec<(String, Option<RuleSetting>)> = match &spec {
                ExtendsSpec::FirstParty { preset, .. } => match pack.presets.get(preset) {
                    Some(p) => {
                        for (name, scope) in &p.scope {
                            preset_scopes.push(PresetScope { preset: spec_text.clone(), name: name.clone(), scope: scope.clone() });
                        }
                        p.rules.iter().map(|(k, v)| (k.clone(), Some(v.clone()))).collect()
                    }
                    None => {
                        let near = snipe_config::did_you_mean(preset, pack.presets.keys().map(String::as_str))
                            .map(|n| format!("; did you mean `snipe:{n}`?"))
                            .unwrap_or_default();
                        let by = via.last().map(|v| format!(" (extended by {v})")).unwrap_or_default();
                        errors.push(LoadError::new(
                            config_file.clone(),
                            format!("{} has no preset `{preset}`{near}{by}", pack.label()),
                            "the pack defines the presets it lists and no other, so extending one it lacks would turn on no rules",
                            "the preset's rules are on",
                        ));
                        continue;
                    }
                },
                _ => pack.rules.iter().map(|r| (r.id.clone(), None)).collect(),
            };
            let git: BTreeMap<String, RuleSetting> =
                enabled.iter().filter(|(id, _)| id.starts_with("git/") && engine_rule(id).is_some()).filter_map(|(id, s)| Some((id.clone(), s.clone()?))).collect();
            if !git.is_empty() {
                engine_settings.push((label.clone(), git));
            }
            for (id, setting) in enabled {
                let Some(entry) = merged.get_mut(&id) else { continue };
                if entry.source != source {
                    continue;
                }
                if let Some(s) = &setting {
                    check_options(&entry.rule, s, &pack.dir, &mut errors);
                }
                entry.default = to_config(&entry.rule, setting.as_ref());
                entry.enabled_by = Some(label.clone());
            }
        }

        // Local rules: highest precedence; an ejected copy shadows the
        // pack rule of the same id (decision 10).
        let rules_dir = config.rules_dir();
        if rules_dir.is_dir() {
            match load_rules_dir(&rules_dir) {
                Ok(local) => {
                    for rule in local {
                        let shadowed = merged.get(&rule.id);
                        let ns = rule.namespace().to_owned();
                        let shadows_first_party = shadowed.is_some_and(|s| matches!(&s.source, RuleSource::Pack { first_party: true, .. }));
                        if RESERVED_NAMESPACES.contains(&ns.as_str()) && !shadows_first_party {
                            errors.push(LoadError::new(
                                Some(rule.path.clone()),
                                format!("namespace `{ns}` is reserved for the first-party packs; a local rule may use it only as an ejected copy of a pack rule (`snipe rules eject`)"),
                                "a rule id that looks first-party would be trusted as one, and a local rule cannot claim that trust",
                                "the rule keeps its own namespace, or is ejected from the pack rule it replaces",
                            ));
                            continue;
                        }
                        if let Some(native) = rule.native_id() {
                            let ok = shadows_first_party && shadowed.is_some_and(|s| s.rule.native_id() == Some(native));
                            if !ok {
                                errors.push(LoadError::new(
                                    Some(rule.path.clone()),
                                    "`native:` is accepted only in first-party packs and in an ejected copy of one of their rules",
                                    "`native:` hands a rule to code inside the engine, and only snipe's own packs may name that code (SR-RULE-PACKS decision 10)",
                                    "the rule is a `match:` or `target:` rule written in the rule file",
                                ));
                                continue;
                            }
                        }
                        let mut shadows = shadowed.map(|s| s.shadows.clone()).unwrap_or_default();
                        if let Some(s) = shadowed {
                            shadows.push(s.source.label());
                        }
                        let data = shadowed.map(|s| s.data.clone()).unwrap_or_default();
                        let default = to_config(&rule, None);
                        merged.insert(
                            rule.id.clone(),
                            LoadedRule {
                                rule: Arc::new(rule),
                                source: RuleSource::Local,
                                default,
                                enabled_by: Some(snipe_core::normalize_path(rules_dir.strip_prefix(&config.root_dir).unwrap_or(&rules_dir))),
                                shadows,
                                data,
                                preview_blocked: false,
                                external_allowed: true,
                            },
                        );
                    }
                }
                Err(e) => errors.extend(e),
            }
        }

        // An unknown `native:` id refuses the rule at load, naming the
        // pack's `min_snipe` (SR-ARCHITECTURE decision 15b).
        for r in merged.values() {
            if let Some(native) = r.rule.native_id()
                && !(options.known_native)(native)
            {
                let min = loaded_packs
                    .iter()
                    .find(|(_, p)| r.source == RuleSource::Pack { name: p.manifest.name.clone(), version: p.manifest.version.clone(), first_party: p.first_party, dir: p.dir.clone() })
                    .map(|(_, p)| format!("; its pack needs snipe {} or newer, so upgrade snipe", p.manifest.min_snipe))
                    .unwrap_or_default();
                errors.push(LoadError::new(
                    Some(r.rule.path.clone()),
                    format!("`native: {native}` is not an engine rule in snipe {}{min}", snipe_core::VERSION),
                    "the pack names a rule built into a newer snipe, so this one has no code to run for it",
                    "the rule runs with the engine's own code",
                ));
            }
        }

        // Every rule id the config names exists (SR-CONFIG decision 5).
        let mut named_on: BTreeSet<String> = BTreeSet::new();
        for f in &config.files {
            let mut check = |id: &str, setting: &RuleSetting| {
                if setting.severity() != Some("off") {
                    named_on.insert(id.to_owned());
                }
                if let Some(e) = engine_rule(id) {
                    check_fix(id, e.fix, setting, &f.path, &mut errors);
                    return;
                }
                match merged.get(id) {
                    Some(r) => {
                        check_options(&r.rule, setting, &f.path, &mut errors);
                        check_fix(id, r.rule.fix, setting, &f.path, &mut errors);
                        let w = format!("`{id}` is a preview rule and runs only with `preview = true`");
                        // Once, however many places (profiles included) name it.
                        if r.preview_blocked && setting.severity() != Some("off") && !warnings.contains(&w) {
                            warnings.push(w);
                        }
                    }
                    None => {
                        let near = snipe_config::did_you_mean(id, merged.keys().map(String::as_str))
                            .map(|n| format!("; did you mean `{n}`?"))
                            .unwrap_or_default();
                        errors.push(LoadError::new(
                            Some(f.path.clone()),
                            format!("unknown rule `{id}`{near}"),
                            "no pack in `extends` and no local rule has this id, so the setting would apply to nothing and a typo would go unseen",
                            "the setting applies to the rule it names",
                        ));
                    }
                }
            };
            for (id, s) in &f.raw.rules {
                check(id, s);
            }
            // Every scope's and every profile's, not only the one in use: a
            // typo fails on a laptop as it would in CI (SR-CONFIG decision 10).
            for t in f.scope_rule_tables() {
                for (id, s) in t {
                    check(id, s);
                }
            }
        }

        if !errors.is_empty() {
            return Err(errors);
        }
        let preview_skipped: Vec<String> =
            merged.values().filter(|r| r.preview_blocked && (r.default.is_some() || named_on.contains(&r.rule.id))).map(|r| r.rule.id.clone()).collect();
        for r in merged.values() {
            key.push(&r.rule.id);
            key.push(r.rule.hash.0);
            key.push(r.source.label());
            key.push(format!("{:?}{}", r.default, r.preview_blocked));
        }
        for p in &preset_scopes {
            key.push(format!("scope {} {} {:?}", p.preset, p.name, p.scope));
        }
        for (label, settings) in &engine_settings {
            key.push(format!("engine {label} {settings:?}"));
        }
        Ok(RuleSet {
            rules: merged.into_values().collect(),
            preset_scopes,
            engine_settings,
            packs: loaded_packs.iter().map(|(d, p)| (p.label(), d.clone())).collect(),
            warnings,
            preview_skipped,
            fingerprint: key.key(),
        })
    }

    pub fn get(&self, id: &str) -> Option<&LoadedRule> {
        self.rules.binary_search_by(|r| r.rule.id.as_str().cmp(id)).ok().map(|i| &self.rules[i])
    }

    /// Whether any rule could run: the `snipe/no-rules` condition.
    pub fn has_rules(&self) -> bool {
        self.rules.iter().any(|r| !r.preview_blocked)
    }

    /// The settings `rule` runs with for one file, or `None` when it is off
    /// there.
    pub fn effective(&self, rule: &LoadedRule, layers: &[Layer]) -> Option<RuleConfig> {
        if rule.preview_blocked {
            return None;
        }
        let mut current = rule.default.clone();
        for layer in layers {
            let Some(setting) = layer.rules.get(&rule.rule.id) else { continue };
            match setting.severity() {
                Some("off") => current = None,
                Some(s) => {
                    let sev = Severity::parse(s).unwrap_or(rule.rule.severity);
                    let mut cfg = current.take().unwrap_or_else(|| RuleConfig { severity: None, options: rule.rule.default_options(), fix: None, on_edit: None });
                    cfg.severity = Some(sev);
                    current = Some(cfg);
                }
                None => {}
            }
            if let (Some(cfg), Some(opts)) = (current.as_mut(), setting.options()) {
                cfg.options.extend(opts.iter().map(|(k, v)| (k.clone(), v.clone())));
            }
            // A later layer may lower further, or set the rule's own rung
            // back; it never rises above the rule's (SR-LAW-4 decision 16).
            if let (Some(cfg), Some(f)) = (current.as_mut(), setting.fix().and_then(FixClass::parse)) {
                cfg.fix = (f > rule.rule.fix).then_some(f);
            }
            // Either direction, the last entry naming it winning (SR-CONFIG
            // decision 11e).
            if let (Some(cfg), Some(o)) = (current.as_mut(), setting.on_edit()) {
                cfg.on_edit = Some(o);
            }
        }
        current
    }
}
