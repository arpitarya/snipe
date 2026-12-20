//! `match:` rules: an ast-grep rule (patterns, kinds and the relational
//! clauses `inside`, `has`, `precedes`, `follows`) plus snipe's semantic
//! predicates under `where:` (SR-SEMANTIC-MODEL).
//!
//! ```yaml
//! match:
//!   kind: identifier
//!   inside: { kind: variable_declarator, field: name }
//! where:
//!   $$MATCH: unused                    # the matched node itself
//!   $NAME: [reassigned, { not: shadowed }]
//!   $CALLEE: { imported-from: { module: react, name: useState } }
//!   $REF: { undeclared: { globals: [window], tables: [globals/browser] } }
//! ```

pub mod data;
mod calls;
mod explain;
mod gate;
mod order;
mod predicate;
pub mod schema;
pub mod source;
pub mod target;
mod types;

pub use explain::{ClauseResult, Explainer, NodeExplanation};
pub use gate::ParentGate;
pub use predicate::{Predicate, Subject, parse_predicates};
pub use target::{CompiledTarget, Pred, Slot, TargetFinding, compile_target};
pub use types::{TypeExpr, parse_types};

use ast_grep_config::{DeserializeEnv, RuleCore, SerializableGlobalRule, SerializableRuleCore};
use ast_grep_core::Matcher;
use ast_grep_core::matcher::MatcherExt;
use snipe_lang::{Grammar, SyntaxNode};
use snipe_rules::{BlockKind, RuleFile};
use snipe_semantic::SemanticModel;
use std::collections::BTreeMap;
use std::sync::Arc;

/// The capture key for the matched node itself.
pub const MATCH_KEY: &str = "$$MATCH";

/// A captured node, owned.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Captured {
    pub start: usize,
    pub end: usize,
    pub text: String,
    pub kind: String,
}

/// One match of a rule on one file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Match {
    pub start: usize,
    pub end: usize,
    pub kind: String,
    pub single: BTreeMap<String, Captured>,
    pub multi: BTreeMap<String, Vec<Captured>>,
    /// The rule's `auto_when:` holds on the matched node (true when it has
    /// none): an `auto` rule's finding stays `auto` (SR-LAW-4 decision 2).
    pub auto: bool,
    /// The captures `transform:` computed (ast-grep's own `replace`,
    /// `substring`, `convert`): text with no span, for templates only
    /// (SR-RULE-FORMAT decision 3b; W-162).
    pub transformed: BTreeMap<String, String>,
    /// The span of the rule's `at:` capture, when it has one and the
    /// capture is bound: the finding's range (SR-LAW-13 decision 1).
    pub at: Option<(usize, usize)>,
}

impl Match {
    /// The finding's range: the `at:` capture's span, else the match's.
    pub fn flag(&self) -> (usize, usize) {
        self.at.unwrap_or((self.start, self.end))
    }

    /// The source span a multi-capture covers, or `None` if it is empty.
    pub fn multi_span(&self, name: &str) -> Option<(usize, usize)> {
        let m = self.multi.get(name)?;
        Some((m.first()?.start, m.last()?.end))
    }
}

/// A `match:` rule compiled for one grammar.
pub struct CompiledMatch {
    core: RuleCore,
    /// `auto_when:`, compiled like `match:` with the same utils.
    auto_when: Option<RuleCore>,
    predicates: Vec<(String, Predicate)>,
    /// `type:` (SR-RULE-FORMAT decision 3f): answered after matching, by
    /// the engine's type helper.
    types: Vec<(String, TypeExpr)>,
    /// The names `transform:` defines.
    transform_vars: Vec<String>,
    /// `at:`'s capture name, without its `$` or `$$$`.
    at: Option<String>,
    /// `at:`'s `regex:`, searched within the capture's (or the match's) text.
    at_regex: Option<regex::Regex>,
    /// The parents a node may have for this rule to be asked about it.
    gate: ParentGate,
    /// Keeps the shared regexes its matchers name alive.
    _shared: SharedRegexes,
}

/// Each distinct `regex:` of a batch of rules, compiled once and named by
/// every rule and grammar that uses it, as an ast-grep global util. Inline,
/// ast-grep compiles a rule's regex again for each of its grammars and each
/// rule apart — about 16 KB a time, most of a project's rule memory (W-172).
/// Built in full before any rule is compiled against it, and read-only after.
#[derive(Clone, Default)]
pub struct SharedRegexes {
    globals: ast_grep_config::GlobalRules,
    ids: Arc<std::collections::HashMap<String, String>>,
}

impl SharedRegexes {
    /// The regexes the `match:` blocks of `rules` name. A pattern that does
    /// not compile is left inline, so its rule reports it as before.
    pub fn of<'a>(rules: impl IntoIterator<Item = &'a RuleFile>) -> SharedRegexes {
        fn walk(v: &serde_json::Value, out: &mut std::collections::BTreeSet<String>) {
            match v {
                serde_json::Value::Object(o) => {
                    for (k, x) in o {
                        match (k.as_str(), x) {
                            ("regex", serde_json::Value::String(s)) => {
                                out.insert(s.clone());
                            }
                            _ => walk(x, out),
                        }
                    }
                }
                serde_json::Value::Array(a) => a.iter().for_each(|x| walk(x, out)),
                _ => {}
            }
        }
        let mut found = std::collections::BTreeSet::new();
        for rule in rules {
            if let BlockKind::Match { rule: m, constraints, utils, auto_when, .. } = &rule.block.kind {
                walk(&m.value(), &mut found);
                constraints.iter().chain(utils.iter()).for_each(|v| walk(&v.value(), &mut found));
                if let Some(a) = auto_when {
                    walk(a, &mut found);
                }
            }
        }
        // Only regexes that compile are shared; one that does not is left
        // inline, where its rule reports it. ast-grep-config 0.51.4 builds a
        // registry only through `parse_global_utils` (`GlobalRules::insert` is
        // private since), so the checked ones are registered in one call.
        let mut ids = std::collections::HashMap::new();
        let mut utils = Vec::new();
        for re in found {
            let id = format!("__snipe_regex_{}", ids.len());
            let core = serde_json::from_value::<SerializableRuleCore>(serde_json::json!({ "rule": { "regex": re } })).ok();
            if let Some(core) = core
                && core.get_matcher(DeserializeEnv::new(Grammar::JavaScript)).is_ok()
            {
                utils.push(SerializableGlobalRule { core, id: id.clone(), arguments: None, language: Grammar::JavaScript });
                ids.insert(re, id);
            }
        }
        let globals = DeserializeEnv::parse_global_utils(utils).unwrap_or_else(|_| {
            ids.clear();
            ast_grep_config::GlobalRules::default()
        });
        SharedRegexes { globals, ids: Arc::new(ids) }
    }
}

/// Name each shared regex instead of writing it out. A rule object's
/// `regex:` is checked before its relational and composite keys; the shared
/// one is a `matches:`, checked last, so the object becomes `all:` [the
/// regex, the rest] and keeps that order.
fn share_regexes(v: &mut serde_json::Value, ids: &std::collections::HashMap<String, String>) {
    const LATER: [&str; 8] = ["inside", "has", "precedes", "follows", "all", "any", "not", "matches"];
    match v {
        serde_json::Value::Array(a) => a.iter_mut().for_each(|x| share_regexes(x, ids)),
        serde_json::Value::Object(o) => {
            for (_, x) in o.iter_mut() {
                share_regexes(x, ids);
            }
            let Some(id) = o.get("regex").and_then(|r| r.as_str()).and_then(|r| ids.get(r)).cloned() else { return };
            o.remove("regex");
            let mut rest = serde_json::Map::new();
            for k in LATER {
                if let Some(x) = o.remove(k) {
                    rest.insert(k.to_owned(), x);
                }
            }
            let mut all = vec![serde_json::json!({ "matches": id })];
            if !rest.is_empty() {
                all.push(serde_json::Value::Object(rest));
            }
            o.insert("all".into(), serde_json::Value::Array(all));
        }
        _ => {}
    }
}

pub(crate) fn captured(n: &SyntaxNode<'_>) -> Captured {
    let r = n.range();
    Captured { start: r.start, end: r.end, text: n.text().to_string(), kind: n.kind().to_string() }
}

/// Every node kind a `match:` block names, in its rule, constraints and
/// utils.
pub fn kinds_named(rule: &RuleFile) -> Vec<String> {
    fn walk(v: &serde_json::Value, out: &mut Vec<String>) {
        match v {
            serde_json::Value::Object(o) => {
                for (k, x) in o {
                    match (k.as_str(), x) {
                        ("kind", serde_json::Value::String(s)) => out.push(s.clone()),
                        _ => walk(x, out),
                    }
                }
            }
            serde_json::Value::Array(a) => a.iter().for_each(|x| walk(x, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    if let BlockKind::Match { rule: m, constraints, utils, .. } = &rule.block.kind {
        walk(&m.value(), &mut out);
        constraints.iter().chain(utils.iter()).for_each(|v| walk(&v.value(), &mut out));
    }
    out.sort();
    out.dedup();
    out
}

/// Whether a grammar has a named node kind.
pub fn grammar_has_kind(grammar: Grammar, kind: &str) -> bool {
    use snipe_lang::AgLanguage;
    grammar.kind_to_id(kind) != 0
}

/// A rule object naming a kind the grammar doesn't have can never match
/// there: it becomes a rule that matches nothing, so one rule can span
/// languages whose grammars differ (TypeScript's `ambient_declaration` in a
/// rule that also runs on JavaScript).
fn prune_unknown_kinds(v: &mut serde_json::Value, grammar: Grammar, never: &serde_json::Value) {
    match v {
        serde_json::Value::Object(o) => {
            if let Some(serde_json::Value::String(k)) = o.get("kind")
                && !grammar_has_kind(grammar, k)
            {
                *v = never.clone();
                return;
            }
            for x in o.values_mut() {
                prune_unknown_kinds(x, grammar, never);
            }
        }
        serde_json::Value::Array(a) => a.iter_mut().for_each(|x| prune_unknown_kinds(x, grammar, never)),
        _ => {}
    }
}

/// Whether a string in the `match:` block captures `$$$name`.
fn mentions_multi(v: &serde_json::Value, name: &str) -> bool {
    match v {
        serde_json::Value::String(s) => {
            let needle = format!("$$${name}");
            s.match_indices(&needle).any(|(i, _)| {
                !s[i + needle.len()..].starts_with(|c: char| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
            })
        }
        serde_json::Value::Array(a) => a.iter().any(|x| mentions_multi(x, name)),
        serde_json::Value::Object(o) => o.values().any(|x| mentions_multi(x, name)),
        _ => false,
    }
}

/// An ast-grep rule core from a `match:` object, its constraints and utils,
/// with kinds the grammar lacks pruned.
pub(crate) fn rule_core(
    matcher: &serde_json::Value,
    constraints: Option<&serde_json::Value>,
    utils: Option<&serde_json::Value>,
    grammar: Grammar,
) -> Result<RuleCore, String> {
    rule_core_with(matcher, constraints, utils, None, grammar, &SharedRegexes::default())
}

/// [`rule_core`] with ast-grep's `transform:` (SR-RULE-FORMAT decision 3b).
pub(crate) fn rule_core_with(
    matcher: &serde_json::Value,
    constraints: Option<&serde_json::Value>,
    utils: Option<&serde_json::Value>,
    transform: Option<&serde_json::Value>,
    grammar: Grammar,
    shared: &SharedRegexes,
) -> Result<RuleCore, String> {
    use ast_grep_core::tree_sitter::LanguageExt;
    let root_kind = grammar.ast_grep("").root().kind().to_string();
    let never = serde_json::json!({ "all": [{ "kind": root_kind }, { "not": { "kind": root_kind } }] });
    let pruned = |v: &serde_json::Value| {
        let mut v = v.clone();
        prune_unknown_kinds(&mut v, grammar, &never);
        order::cheap_first(&mut v, utils.and_then(serde_json::Value::as_object));
        if !shared.ids.is_empty() {
            share_regexes(&mut v, &shared.ids);
        }
        v
    };
    let mut core = serde_json::Map::new();
    core.insert("rule".into(), pruned(matcher));
    if let Some(c) = constraints {
        core.insert("constraints".into(), pruned(c));
    }
    if let Some(u) = utils {
        core.insert("utils".into(), pruned(u));
    }
    if let Some(t) = transform {
        core.insert("transform".into(), t.clone());
    }
    let serial: SerializableRuleCore =
        serde_json::from_value(serde_json::Value::Object(core)).map_err(|e| format!("invalid `match:`: {e}"))?;
    let env = if shared.ids.is_empty() { DeserializeEnv::new(grammar) } else { DeserializeEnv::new(grammar).with_globals(&shared.globals) };
    serial.get_matcher(env).map_err(|e| format!("invalid `match:` for {grammar:?}: {e}"))
}

/// Compile a rule's `match:` block for one grammar. `data` is the rule's
/// pack's tables, for predicates that name one.
pub fn compile(rule: &RuleFile, grammar: Grammar, data: &BTreeMap<String, Arc<serde_json::Value>>) -> Result<CompiledMatch, String> {
    compile_shared(rule, grammar, data, &SharedRegexes::default())
}

/// [`compile`], naming the regexes `shared` holds instead of compiling them
/// again.
pub fn compile_shared(rule: &RuleFile, grammar: Grammar, data: &BTreeMap<String, Arc<serde_json::Value>>, shared: &SharedRegexes) -> Result<CompiledMatch, String> {
    let BlockKind::Match { rule: matcher, constraints, utils, predicates, types, auto_when, transform, at } = &rule.block.kind else {
        return Err("not a `match:` rule".into());
    };
    let (matcher, constraints, utils) = (&matcher.value(), constraints.as_ref().map(snipe_rules::Json::value), utils.as_ref().map(snipe_rules::Json::value));
    let transform_vars: Vec<String> = match transform.as_deref() {
        None => Vec::new(),
        Some(serde_json::Value::Object(o)) => o.keys().cloned().collect(),
        Some(_) => return Err("`transform:` maps a new capture's name to an ast-grep transformation".into()),
    };
    let core = rule_core_with(matcher, constraints.as_ref(), utils.as_ref(), transform.as_deref(), grammar, shared)
        .map_err(|e| if transform.is_some() && e.contains("transform") { e.replace("`match:`", "`transform:`") } else { e })?;
    let auto_when = match auto_when {
        Some(a) => Some(rule_core_with(a, None, utils.as_ref(), None, grammar, shared).map_err(|e| e.replace("`match:`", "`auto_when:`"))?),
        None => None,
    };
    let types = match types {
        Some(t) => parse_types(t)?,
        None => Vec::new(),
    };
    for (var, _) in &types {
        let name = var.trim_start_matches('$');
        if var != MATCH_KEY && !core.defined_vars().contains(name) {
            return Err(format!("`type:` names `{var}`, which `match:` does not capture"));
        }
        if var != MATCH_KEY && (var.starts_with("$$$") || mentions_multi(matcher, name)) {
            return Err(format!("`type:` names `{var}`, but `$$${name}` captures a list of nodes; a type question is about one node (`$NAME`)"));
        }
    }
    let predicates = match predicates {
        Some(p) => parse_predicates(p, data, &rule.options)?,
        None => Vec::new(),
    };
    if !predicates.is_empty() && !matches!(grammar, Grammar::JavaScript | Grammar::TypeScript | Grammar::Tsx | Grammar::Python) {
        // Only these have a semantic model; a predicate elsewhere could
        // never hold, so the rule would silently match nothing.
        return Err(format!("`where:` needs a semantic model, which only JavaScript, TypeScript and Python have, not {grammar:?}"));
    }
    for (var, _) in &predicates {
        let name = var.trim_start_matches('$');
        if var != MATCH_KEY && !core.defined_vars().contains(name) {
            return Err(format!("`where:` names `{var}`, which `match:` does not capture"));
        }
        // A predicate is about one node; `$$$NAME` captures a list of them.
        if var != MATCH_KEY && (var.starts_with("$$$") || mentions_multi(matcher, name)) {
            return Err(format!("`where:` names `{var}`, but `$$${name}` captures a list of nodes; a predicate applies to one node (`$NAME`)"));
        }
    }
    let at_regex = match at.as_ref().and_then(|a| a.regex.as_deref()) {
        Some(r) => Some(regex::Regex::new(r).map_err(|e| format!("`at:`'s `regex:` is not a regex: {e}"))?),
        None => None,
    };
    let at = match at.as_ref().and_then(|a| a.capture.as_deref()) {
        Some(a) => {
            let name = a.trim_start_matches('$');
            if !core.defined_vars().contains(name) || transform_vars.iter().any(|t| t == name) {
                return Err(format!("`at:` names `{a}`, which `match:` does not capture"));
            }
            Some(name.to_owned())
        }
        None => None,
    };
    let gate = ParentGate::of(matcher, utils.as_ref(), grammar);
    Ok(CompiledMatch { core, auto_when, predicates, types, transform_vars, at, at_regex, gate, _shared: shared.clone() })
}

impl CompiledMatch {
    /// The parent kinds a node may have for this rule to match it (W-172):
    /// the engine does not ask about a node the gate turns down.
    pub fn parent_gate(&self) -> &ParentGate {
        &self.gate
    }

    /// The node kinds this rule can match, or `None` for any (decision 15:
    /// rules are dispatched by kind).
    pub fn kinds(&self) -> Option<Vec<u16>> {
        self.core.potential_kinds().map(|b| b.iter().map(|k| k as u16).collect())
    }

    pub fn needs_semantic(&self) -> bool {
        !self.predicates.is_empty()
    }

    /// Whether the rule asks type questions: its matches hold only once
    /// they are answered ([`CompiledMatch::type_questions`]).
    pub fn has_types(&self) -> bool {
        !self.types.is_empty()
    }

    /// The type questions a match asks: `(start, end, question)`.
    pub fn type_questions(&self, m: &Match) -> Vec<(usize, usize, &'static str)> {
        types::questions_of(&self.types, m)
    }

    /// Whether a match's type clauses hold, given the answers.
    pub fn types_hold(&self, m: &Match, answer: &dyn Fn(usize, usize, &'static str) -> Option<bool>) -> bool {
        types::types_hold(&self.types, m, answer)
    }

    /// Match one node.
    pub fn try_match(&self, node: SyntaxNode<'_>, semantic: Option<&SemanticModel>) -> Option<Match> {
        self.try_match_with(node, semantic, &BTreeMap::new())
    }

    /// Match one node under the rule's resolved options (`calls:` reads
    /// them; an option missing from `options` is the rule's default).
    pub fn try_match_with(&self, node: SyntaxNode<'_>, semantic: Option<&SemanticModel>, options: &BTreeMap<String, serde_json::Value>) -> Option<Match> {
        // The cheap questions first (W-172): a node the match, its `where:`
        // or its `auto_when:` turns down costs no captures, and a node the
        // match turns down is not asked `auto_when:`.
        let m = self.core.match_node(node.clone())?;
        let env = m.get_env();
        let range = m.range();
        let source: &str = {
            use ast_grep_core::Doc;
            m.get_doc().get_source()
        };
        for (var, predicate) in &self.predicates {
            let target = if var == MATCH_KEY { Some(m.get_inner_node()) } else { env.get_match(var.trim_start_matches('$')).map(|n| n.get_inner_node()) };
            let holds = match (target, semantic) {
                (Some(t), Some(model)) => predicate.holds(model, &Subject { start: t.start_byte(), node: Some(t), source, options }),
                (None, _) if var != MATCH_KEY && predicate.skips_unbound() => true,
                _ => false,
            };
            if !holds {
                return None;
            }
        }
        let auto = self.auto_when.as_ref().is_none_or(|a| a.match_node(node).is_some());
        let mut single = BTreeMap::new();
        let mut multi = BTreeMap::new();
        let mut transformed = BTreeMap::new();
        for var in &self.transform_vars {
            if let Some(t) = env.get_transformed(var) {
                transformed.insert(var.clone(), String::from_utf8_lossy(t).into_owned());
            }
        }
        for var in self.core.defined_vars() {
            if self.transform_vars.iter().any(|t| t == var) {
                continue;
            }
            if let Some(n) = env.get_match(var) {
                single.insert(var.to_owned(), captured(n));
            } else {
                // An empty `$$$NAME` is still a capture: it interpolates as "".
                let nodes = env.get_multiple_matches(var);
                multi.insert(var.to_owned(), nodes.iter().map(captured).collect());
            }
        }
        // `at:` (decision 3g): an unbound or empty capture flags the match.
        let mut at = self.at.as_ref().and_then(|a| match single.get(a) {
            Some(c) => Some((c.start, c.end)),
            None => multi.get(a).and_then(|v: &Vec<Captured>| Some((v.first()?.start, v.last()?.end))),
        });
        // `at:`'s `regex:` narrows within that span (or the match's): its
        // first match, or that match's first group; no match leaves it.
        if let Some(re) = &self.at_regex {
            let (s, e) = at.unwrap_or((range.start, range.end));
            if let Some(narrow) = regex_span(re, source, s, e) {
                at = Some(narrow);
            }
        }
        Some(Match { start: range.start, end: range.end, kind: m.kind().to_string(), single, multi, auto, transformed, at })
    }
}

/// The first match of `re` in `source[start..end]`, or its first group
/// when the regex has one and it took part, as source offsets. An empty
/// match is no narrowing.
fn regex_span(re: &regex::Regex, source: &str, start: usize, end: usize) -> Option<(usize, usize)> {
    let caps = re.captures(source.get(start..end)?)?;
    let m = caps.get(1).or_else(|| caps.get(0))?;
    (!m.is_empty()).then(|| (start + m.start(), start + m.end()))
}

/// Replace `$OPTION.<name>` in a message with the option as the project
/// resolved it (SR-RULE-FORMAT decision 3b): a list is joined with `, `, and
/// a `call[]` shows the names of its resolved items. An option the rule
/// does not declare is left as written.
pub fn expand_options(template: &str, specs: &BTreeMap<String, snipe_rules::OptionSpec>, options: &BTreeMap<String, serde_json::Value>) -> String {
    const KEY: &str = "$OPTION.";
    if !template.contains(KEY) {
        return template.to_owned();
    }
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(at) = rest.find(KEY) {
        out.push_str(&rest[..at]);
        let after = &rest[at + KEY.len()..];
        let len = after.bytes().take_while(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'_').count();
        let name = &after[..len];
        let shown = specs.get(name).map(|spec| {
            let value = options.get(name).cloned().or_else(|| spec.default.clone()).unwrap_or(serde_json::Value::Null);
            if spec.kind == "call[]" {
                let default = spec.default.as_ref().and_then(|d| snipe_rules::parse_call_items(d).ok()).unwrap_or_default();
                let mut names: Vec<String> = snipe_rules::resolve_calls(&default, options, name).into_iter().map(|c| c.name).collect();
                names.dedup();
                return names.join(", ");
            }
            match value {
                serde_json::Value::Array(a) => a.iter().map(|v| v.as_str().map(str::to_owned).unwrap_or_else(|| v.to_string())).collect::<Vec<_>>().join(", "),
                serde_json::Value::String(s) => s,
                other => other.to_string(),
            }
        });
        match shown {
            Some(v) if len > 0 => {
                out.push_str(&v);
                rest = &after[len..];
            }
            _ => {
                out.push_str(KEY);
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

mod filters;
pub use filters::apply_filter;

/// Replace `$NAME`, `$$$NAME` and `$$MATCH` (the whole matched text) in a
/// message with what the match captured. An unknown name is left as
/// written; a filter that can't produce a value leaves the capture as it
/// was (a message still reads; [`try_interpolate`] is the strict form a
/// fix uses).
pub fn interpolate(template: &str, m: &Match, source: &str) -> String {
    interpolate_with(template, m, source, false).unwrap_or_else(|_| template.to_owned())
}

/// [`interpolate`] for a fix template: a filter that can't produce a value
/// (`|map` with no entry for the text, `|number` on a non-number) is an
/// error, so the fix is not offered rather than half-written
/// (SR-RULE-FORMAT decision 3b; W-162).
pub fn try_interpolate(template: &str, m: &Match, source: &str) -> Result<String, String> {
    interpolate_with(template, m, source, true)
}

/// The text filters a capture may carry, written right after it
/// (SR-RULE-FORMAT decision 3b). Returns the filtered text (or the first
/// filter's refusal) and the bytes of filter consumed.
fn text_filter(rest: &str, value: String) -> (Result<String, String>, usize) {
    let mut v = Ok(value);
    let mut used = 0;
    while let Some((name, arg, len)) = filters::next_filter(&rest[used..]) {
        v = v.and_then(|x| apply_filter(name, arg, &x));
        used += len;
    }
    (v, used)
}

fn interpolate_with(template: &str, m: &Match, source: &str, strict: bool) -> Result<String, String> {
    let mut out = String::with_capacity(template.len());
    let bytes = template.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'$' {
            let dollars = bytes[i..].iter().take_while(|b| **b == b'$').count();
            let name_start = i + dollars;
            let name_len = bytes[name_start..].iter().take_while(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || **b == b'_').count();
            let name = &template[name_start..name_start + name_len];
            let value = if dollars == 2 && name == "MATCH" {
                Some(source[m.start..m.end].to_owned())
            } else if dollars == 2 && name == "LINE" {
                // L12: the spot, for a rule whose match must not be printed (a secret).
                Some((source[..m.start].bytes().filter(|b| *b == b'\n').count() + 1).to_string())
            } else if name_len > 0 && dollars == 3 {
                m.multi_span(name).map(|(s, e)| source[s..e].to_owned()).or_else(|| m.single.get(name).map(|c| c.text.clone()))
            } else if name_len > 0 && dollars == 1 {
                m.single.get(name).map(|c| c.text.clone()).or_else(|| m.transformed.get(name).cloned())
            } else {
                None
            };
            if let Some(v) = value {
                i = name_start + name_len;
                let (filtered, used) = text_filter(&template[i..], v.clone());
                match filtered {
                    Ok(f) => out.push_str(&f),
                    Err(e) if strict => return Err(format!("`${name}`: {e}")),
                    Err(_) => out.push_str(&v),
                }
                i += used;
                continue;
            }
            if name_len > 0 && dollars == 3 && m.multi.contains_key(name) {
                i = name_start + name_len;
                continue;
            }
            out.push_str(&template[i..name_start]);
            i = name_start;
            continue;
        }
        let ch = template[i..].chars().next().expect("in bounds");
        out.push(ch);
        i += ch.len_utf8();
    }
    Ok(out)
}

#[cfg(test)]
mod tests;
