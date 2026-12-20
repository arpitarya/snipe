//! The project stage of `check` (SR-ARCHITECTURE decision 4.4): read
//! every file of the project root once for its graph facts (cached by
//! content, SR-MODULE-GRAPH decision 5), link the graph and run the
//! `scope: project` rules, then their suppressions. `spell/inconsistent-term`
//! (`graph: { terms: inconsistent }`) runs here too, over every file's
//! prose: its words are the spell pack's, read per file and cached by
//! content like the facts (SR-SPELL decision 5).

use crate::compile::{CompiledRule, Matcher};
use crate::timings::Phase;
use crate::lint::comment_ranges;
use crate::{EngineError, Project, suppress};
use snipe_cache::KeyBuilder;
use snipe_core::{Diagnostic, FixClass, Language, LineIndex, Severity, TextEdit};
use snipe_graph::{Graph, GraphConfig, GraphFinding, GraphInput, Manifest, Query, is_manifest};
use rayon::prelude::*;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// One file of the project as the graph sees it.
#[derive(Clone)]
pub(crate) struct Source {
    pub rel: String,
    pub abs: PathBuf,
    pub language: Option<Language>,
    pub text: String,
    /// `[files]` and `languages` let it be checked: findings in it are
    /// reported. A file they leave out still counts for its uses.
    pub reported: bool,
}

impl Project {
    /// The active project rules (`--rule` applied).
    pub(crate) fn graph_rules(&self) -> Vec<(usize, &CompiledRule)> {
        let only = self.options.rules.as_ref();
        self.compiled
            .iter()
            .enumerate()
            .filter(|(_, r)| matches!(r.matcher, Matcher::Graph(_)))
            .filter(|(_, r)| only.is_none_or(|o| o.iter().any(|id| id == r.id())))
            .filter(|(_, r)| {
                self.rules.effective(&r.loaded, &[]).is_some()
                    || self.config.named_rule_ids().iter().any(|(id, _)| id == r.id())
                    // A `[flags]` table turns the flag rules on (SR-MODULE-GRAPH decision 11).
                    || (crate::flags::is_flag_rule(r) && self.flag_rule_config(r, &[]).is_some())
            })
            .collect()
    }

    /// Whether an active project rule reads every file's prose
    /// (`graph: { terms: … }`): then the graph's sources carry the text of
    /// every file, not only of those the graph reads facts from.
    fn reads_terms(&self) -> bool {
        self.graph_rules().iter().any(|(_, r)| matches!(&r.matcher, Matcher::Graph(g) if g.query == Query::InconsistentTerms))
    }

    pub(crate) fn graph_config(&self) -> Result<GraphConfig, EngineError> {
        let table = self.config.files.first().and_then(|f| f.raw.graph.as_ref());
        let mut config =
            GraphConfig::from_table(table).map_err(|e| {
            EngineError::Config(snipe_config::ConfigError::new(
                self.config.root_file().map(Path::to_path_buf),
                e,
                "the project rules read `[graph]` to know what to follow, and an option that does not parse would make them follow the wrong things",
                "the project rules follow what `[graph]` says",
            ))
        })?;
        config.css_modules = self.config.css_module_globs();
        config.css_modules_convention = self.config.css_modules_convention();
        Ok(config)
    }

    /// Every file of the project root the graph reads, from disk.
    pub(crate) fn graph_sources(&mut self) -> Result<Vec<Source>, EngineError> {
        let reading = std::time::Instant::now();
        let out = self.graph_sources_untimed()?;
        if let Some(t) = &self.timings {
            t.add(crate::timings::Phase::GraphRead, reading);
        }
        Ok(out)
    }

    fn graph_sources_untimed(&mut self) -> Result<Vec<Source>, EngineError> {
        let files = crate::discover::discover_with(self, &[], false)?.0;
        let mut out: Vec<Source> = Vec::new();
        let mut dirs: BTreeSet<PathBuf> = BTreeSet::new();
        let root = self.config.root_dir.clone();
        let terms = self.reads_terms();
        let flags = self.reads_flags();
        for f in files {
            let mut d = f.abs.parent().map(Path::to_path_buf);
            while let Some(dir) = d {
                if !dir.starts_with(&root) || !dirs.insert(dir.clone()) {
                    break;
                }
                d = dir.parent().map(Path::to_path_buf);
            }
            let name = f.abs.file_name().and_then(|n| n.to_str()).unwrap_or_default().to_owned();
            let reported = crate::discover::reported(self, &f.abs, f.language);
            let registry = flags && f.rel == snipe_graph::flags::REGISTRY_REL;
            if !terms && !registry && !snipe_graph::reads(f.language) && !is_manifest(&name) {
                // Other files only exist for resolution.
                out.push(Source { rel: f.rel, abs: f.abs, language: None, text: String::new(), reported });
                continue;
            }
            if let Ok(file) = self.read_entry(&f) {
                out.push(Source { rel: f.rel, abs: f.abs, language: Some(f.language), text: file.text, reported });
            }
        }
        // Manifests, whatever `languages` says: resolution needs them.
        let known: BTreeSet<String> = out.iter().map(|s| s.rel.clone()).collect();
        for dir in dirs {
            for name in ["package.json", "tsconfig.json", "jsconfig.json", "pyproject.toml", "setup.py", "setup.cfg"] {
                let abs = dir.join(name);
                let rel = crate::discover::rel_path(&abs, &root);
                if known.contains(&rel) || !abs.is_file() {
                    continue;
                }
                if let Ok(text) = std::fs::read_to_string(&abs) {
                    out.push(Source { rel, abs, language: None, text, reported: false });
                }
            }
        }
        out.sort_by(|a, b| a.rel.cmp(&b.rel));
        Ok(out)
    }

    /// Link the graph over a set of sources.
    pub(crate) fn build_graph(&self, sources: &[Source], config: GraphConfig) -> Graph {
        let facts = self.all_facts(sources.par_iter());
        self.link_graph(sources, facts, config)
    }

    /// The graph facts of each source, in parallel (`graph-facts`).
    pub(crate) fn all_facts<'a>(&self, sources: impl IndexedParallelIterator<Item = &'a Source> + Send) -> Vec<Option<snipe_graph::FileFacts>> {
        let started = std::time::Instant::now();
        let facts = self.pool.install(|| sources.map(|s| self.source_facts(s)).collect());
        if let Some(t) = &self.timings {
            t.add(Phase::GraphFacts, started);
        }
        facts
    }

    /// One source's graph facts, from the cache when it has them.
    pub(crate) fn source_facts(&self, s: &Source) -> Option<snipe_graph::FileFacts> {
        let language = s.language.filter(|l| snipe_graph::reads(*l))?;
        let key = KeyBuilder::new("graph-facts").part(snipe_graph::FACTS_VERSION).part(language.name()).part(&s.text).part(snipe_lang::GRAMMARS_FINGERPRINT).key();
        let cached = {
            let _timed = self.timings.as_ref().map(|t| t.guard(Phase::GraphCacheRead));
            self.cache.get(&key)
        };
        if let Some(f) = cached {
            return Some(f);
        }
        let f = {
            let _timed = self.timings.as_ref().map(|t| t.guard(Phase::GraphExtract));
            std::panic::catch_unwind(|| snipe_graph::extract(language, &s.text)).ok().flatten()?
        };
        let _timed = self.timings.as_ref().map(|t| t.guard(Phase::GraphCacheWrite));
        self.cache.put(&key, &f);
        Some(f)
    }

    /// Link the graph over sources whose facts are known, one per source.
    pub(crate) fn link_graph(&self, sources: &[Source], facts: Vec<Option<snipe_graph::FileFacts>>, config: GraphConfig) -> Graph {
        let mut inputs = Vec::new();
        let mut manifests = Vec::new();
        for (s, f) in sources.iter().zip(facts) {
            let name = s.rel.rsplit('/').next().unwrap_or_default();
            if is_manifest(name) {
                manifests.push(Manifest { path: s.rel.clone(), text: s.text.clone() });
            }
            inputs.push(GraphInput { path: s.rel.clone(), facts: f });
        }
        let Some(t) = &self.timings else { return Graph::build(inputs, &manifests, config) };
        let (graph, times) = Graph::build_timed(inputs, &manifests, config);
        t.add_nanos(Phase::GraphIndex, times.index_nanos, 1);
        t.add_nanos(Phase::GraphResolve, times.resolve_nanos, times.resolve_calls);
        t.add_nanos(Phase::GraphLink, times.link_nanos, 1);
        graph
    }

    /// The project graph of the whole root (`snipe graph …`).
    pub fn graph(&mut self) -> Result<Graph, EngineError> {
        let config = self.graph_config()?;
        let sources = self.graph_sources()?;
        Ok(self.build_graph(&sources, config))
    }

    /// Run every active project rule over the sources.
    pub(crate) fn run_graph_rules(&self, sources: &[Source], config: GraphConfig) -> Vec<Diagnostic> {
        if self.graph_rules().is_empty() {
            return Vec::new();
        }
        let graph = self.build_graph(sources, config);
        self.run_graph_rules_on(&graph, sources)
    }

    /// Run every active project rule over a linked graph of the sources.
    pub(crate) fn run_graph_rules_on(&self, graph: &Graph, sources: &[Source]) -> Vec<Diagnostic> {
        let rules = self.graph_rules();
        if rules.is_empty() {
            return Vec::new();
        }
        let _timed = self.timings.as_ref().map(|t| t.guard(Phase::GraphRules));
        let by_rel: BTreeMap<&str, &Source> = sources.iter().map(|s| (s.rel.as_str(), s)).collect();
        let mut per_file: BTreeMap<String, Vec<Diagnostic>> = BTreeMap::new();
        // The flag analysis runs once per set of options, for every flag rule.
        let mut flag_reports = BTreeMap::new();
        for (_, rule) in rules {
            let Matcher::Graph(g) = &rule.matcher else { continue };
            let languages = &rule.loaded.rule.languages;
            let template = rule.loaded.rule.block.message.clone().expect("the loader requires a message (L12)");
            let found: Vec<(GraphFinding, Option<Severity>)> = match g.query {
                Query::InconsistentTerms => self.term_findings(rule, sources).into_iter().map(|f| (f, None)).collect(),
                Query::Flags(check) => self.flag_findings(rule, check, graph, sources, &mut flag_reports),
                _ => snipe_graph::run(g, graph, languages).into_iter().map(|f| (f, None)).collect(),
            };
            for (f, graded) in found {
                if !rule.applies_to_path(&f.file) {
                    continue;
                }
                let Some(src) = by_rel.get(f.file.as_str()).filter(|s| s.reported) else { continue };
                let layers = self.config.layers_for(&src.abs);
                let cfg = if crate::flags::is_flag_rule(rule) { self.flag_rule_config(rule, &layers) } else { self.rules.effective(&rule.loaded, &layers) };
                let Some(cfg) = cfg else { continue };
                let Some(mut severity) = cfg.severity else { continue };
                // A graded finding's own severity (the flag rules').
                if let Some(g) = graded {
                    severity = g;
                }
                let index = LineIndex::new(&src.text);
                // A finding that brings its own text (a native's) is plain.
                let (mut message, mut parts) = if f.message.is_some() { (f.render(""), None) } else { template.render(|t| f.render(t)) };
                let mut note = None;
                if let Some(why) = &f.uncertain {
                    severity = Severity::Info;
                    match &mut parts {
                        Some(p) => {
                            p.why = format!("{} (uncertain: {why})", p.why);
                            message = p.joined();
                        }
                        None => message = format!("{message} (uncertain: {why})"),
                    }
                    note = Some("certainty: uncertain".to_owned());
                }
                let (what, why, after_fix) = snipe_core::MessageParts::into_fields(parts);
                let declared = rule.loaded.rule.fix;
                let mut choices = Vec::new();
                let (mut class, edits) = if declared == FixClass::Manual {
                    (FixClass::Manual, Vec::new())
                } else if f.edits.is_empty() {
                    // A fix read from other files (SR-MULTI-FILE-FIXES).
                    match crate::graph_fixes::fix(g, &f, graph, &by_rel, self.root()) {
                        Some(crate::graph_fixes::Fix::Edits(e)) => (declared.max(FixClass::Suggest), e),
                        Some(crate::graph_fixes::Fix::Choices(c)) => {
                            choices = c;
                            (declared.max(FixClass::Suggest), Vec::new())
                        }
                        None => {
                            note.get_or_insert_with(|| "fix-unavailable".into());
                            (FixClass::Manual, Vec::new())
                        }
                    }
                } else {
                    (declared, f.edits.clone())
                };
                // A choice editing another file obeys `multi_file` (decision 3).
                let mut fix_exception = None;
                let mut off_step = None;
                if choices.iter().any(|c| c.files.iter().any(|x| x.path != f.file)) {
                    match self.multi_file_of(rule.id(), &layers).0 {
                        snipe_config::MultiFile::Off => {
                            let each: Vec<String> = choices
                                .iter()
                                .map(|c| format!("{}: {}", c.label, c.files.iter().map(|x| format!("in `{}`, {}", x.path, x.edits.iter().map(|e| format!("insert `{}`", e.text)).collect::<Vec<_>>().join("; "))).collect::<Vec<_>>().join(" · ")))
                                .collect();
                            off_step = Some(format!("`multi_file = \"off\"` turns off fixes that edit several files; make one of these edits by hand — {}.", each.join(" | ")));
                            choices.clear();
                            class = FixClass::Manual;
                            fix_exception = Some(snipe_core::FixException::Restructure);
                        }
                        snipe_config::MultiFile::Suggest | snipe_config::MultiFile::Auto => {}
                    }
                }
                let steps = if let Some(s) = off_step {
                    vec![s]
                } else if class == FixClass::Manual {
                    if rule.loaded.rule.steps.is_empty() {
                        vec![format!("Make the change by hand; `snipe explain {}` shows what the rule requires.", rule.id())]
                    } else {
                        rule.loaded.rule.steps.clone()
                    }
                } else {
                    Vec::new()
                };
                per_file.entry(f.file.clone()).or_default().push(Diagnostic {
                    rule: rule.id().to_owned(),
                    severity,
                    file: f.file.clone(),
                    start_byte: f.span.0,
                    end_byte: f.span.1,
                    start: index.position(f.span.0),
                    end: index.position(f.span.1),
                    message,
                    what,
                    why,
                    after_fix,
                    fix: class,
                    edits,
                    steps,
                    source: rule.loaded.source.label(),
                    note,
                    data: None,
                    choices,
                    fix_exception: fix_exception.or_else(|| (class == FixClass::Manual).then(|| crate::lint::manual_exception(&rule.loaded.rule))),
                    files: Vec::new(),
                });
            }
        }
        let mut out = Vec::new();
        for (file, mut diags) in per_file {
            let sups = self.live(suppressions(by_rel[file.as_str()]));
            diags.retain(|d| !suppressed(&sups, d));
            out.extend(diags);
        }
        out
    }

    /// `spell/inconsistent-term` over the sources in the rule's languages
    /// and paths: each file's words of the spell pack's pairs, then the
    /// verdict over all of them (`snipe_native::spell`). A file `[files]`
    /// leaves out counts, as it does for the graph; findings are reported
    /// only in checked files.
    fn term_findings(&self, rule: &CompiledRule, sources: &[Source]) -> Vec<GraphFinding> {
        use snipe_native::spell;
        let data = &rule.loaded.data;
        let Some(pairs) = spell::TermPairs::from_data(data) else { return Vec::new() };
        let mut options = self.config.section_options("spell");
        if let Some(cfg) = self.rules.effective(&rule.loaded, &[]) {
            options.extend(cfg.options);
        }
        let languages = &rule.loaded.rule.languages;
        let read: Vec<&Source> = sources.iter().filter(|s| s.language.is_some_and(|l| languages.contains(&l)) && rule.applies_to_path(&s.rel)).collect();
        let uses: Vec<Vec<(usize, usize, String)>> = self.pool.install(|| read.par_iter().map(|s| self.source_terms(s, data, &pairs)).collect());
        spell::inconsistent_terms(&uses, &pairs, &options)
            .into_iter()
            .map(|f| GraphFinding {
                file: read[f.file].rel.clone(),
                span: (f.start, f.end),
                captures: Vec::new(),
                edits: f.fix.map(|t| vec![TextEdit::new(f.start, f.end, t)]).unwrap_or_default(),
                uncertain: None,
                message: Some(f.message),
            })
            .collect()
    }

    /// One source's words for `spell/inconsistent-term`, from the cache
    /// when it has them: keyed by the text and the rule set, whose
    /// fingerprint covers every pack's data tables.
    fn source_terms(&self, s: &Source, data: &BTreeMap<String, std::sync::Arc<serde_json::Value>>, pairs: &snipe_native::spell::TermPairs) -> Vec<(usize, usize, String)> {
        let Some(language) = s.language else { return Vec::new() };
        let key = KeyBuilder::new("spell-terms")
            .part(snipe_native::spell::TERMS_VERSION)
            .part(language.name())
            .part(&s.text)
            .part(snipe_lang::GRAMMARS_FINGERPRINT)
            .part(self.rules.fingerprint.0)
            .key();
        if let Some(t) = self.cache.get(&key) {
            return t;
        }
        let Ok(t) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| snipe_native::spell::term_uses(language, &s.text, data, pairs))) else { return Vec::new() };
        self.cache.put(&key, &t);
        t
    }

    /// Apply project-rule edits (auto, and suggest with `unsafe_fixes`)
    /// to the sources, at most `passes` times; the changed texts by path.
    pub(crate) fn fix_graph(&self, sources: &mut [Source], config: &GraphConfig, unsafe_fixes: bool, passes: usize) -> BTreeMap<String, BTreeMap<String, usize>> {
        let mut applied: BTreeMap<String, BTreeMap<String, usize>> = BTreeMap::new();
        for _ in 0..passes {
            let diags = self.run_graph_rules(sources, config.clone());
            let mut edits: BTreeMap<String, Vec<(String, Vec<TextEdit>)>> = BTreeMap::new();
            for d in diags {
                if d.edits.is_empty() || !(d.fix == FixClass::Auto || (unsafe_fixes && d.fix == FixClass::Suggest)) {
                    continue;
                }
                edits.entry(d.file.clone()).or_default().push((d.rule.clone(), d.edits));
            }
            if edits.is_empty() {
                break;
            }
            let mut changed = false;
            for s in sources.iter_mut() {
                let Some(list) = edits.remove(&s.rel) else { continue };
                let mut flat: Vec<(TextEdit, String)> = list.into_iter().flat_map(|(r, es)| es.into_iter().map(move |e| (e, r.clone()))).collect();
                flat.sort_by(|a, b| a.0.start.cmp(&b.0.start).then(a.0.end.cmp(&b.0.end)));
                let mut text = String::with_capacity(s.text.len());
                let mut at = 0;
                let mut count: BTreeMap<String, usize> = BTreeMap::new();
                for (e, rule) in flat {
                    if e.start < at || e.end > s.text.len() {
                        continue;
                    }
                    text.push_str(&s.text[at..e.start]);
                    text.push_str(&e.text);
                    at = e.end;
                    *count.entry(rule).or_default() += 1;
                }
                text.push_str(&s.text[at..]);
                // The verifier's first check: no new syntax error.
                if let Some(l) = s.language {
                    let before = snipe_lang::syntax_error_count(&snipe_lang::parse(l, &s.text));
                    let after = snipe_lang::syntax_error_count(&snipe_lang::parse(l, &text));
                    if after > before {
                        continue;
                    }
                }
                if text != s.text {
                    s.text = text;
                    changed = true;
                    let a = applied.entry(s.rel.clone()).or_default();
                    for (r, n) in count {
                        *a.entry(r).or_default() += n;
                    }
                }
            }
            if !changed {
                break;
            }
        }
        applied
    }

    /// Check an in-memory set of files as one project: file rules on each,
    /// then project rules over all of them (the rule tester's virtual
    /// repo, SR-MODULE-GRAPH decision 6).
    pub fn check_files(&self, files: &[(String, Language, String)]) -> Vec<Diagnostic> {
        self.check_files_executable(files, &Default::default())
    }

    /// [`Project::check_files`], with the executable bit on the files named
    /// in `executable` (a snippet header `# run.py +x`, W-184): the rule
    /// tester's way to say a file's mode, which a text has none of.
    pub fn check_files_executable(&self, files: &[(String, Language, String)], executable: &std::collections::BTreeSet<String>) -> Vec<Diagnostic> {
        let mut out = Vec::new();
        for (rel, language, text) in files {
            out.extend(self.check_source_in(rel, *language, text, crate::files::Tree::Memory(files, executable)).into_iter().filter(|d| d.rule != "snipe/no-rules" && d.rule != "snipe/preview-off"));
        }
        let sources = self.virtual_sources(files);
        out.extend(self.run_graph_rules(&sources, self.graph_config().unwrap_or_default()));
        out.sort_by(|a, b| a.sort_key().cmp(&b.sort_key()));
        out
    }

    /// Fix an in-memory set of files; nothing is written.
    pub fn fix_files(&self, files: &[(String, Language, String)], unsafe_fixes: bool) -> Vec<(String, String)> {
        self.fix_files_choice(files, unsafe_fixes, None)
    }

    /// `fix_files`, applying the choice labelled `choice` where a finding
    /// has choices (SR-LAW-4 decisions 4 and 11).
    pub fn fix_files_choice(&self, files: &[(String, Language, String)], unsafe_fixes: bool, choice: Option<&str>) -> Vec<(String, String)> {
        let mut texts: Vec<(String, Language, String)> = files
            .iter()
            .map(|(rel, l, t)| (rel.clone(), *l, self.fix_source_in(rel, *l, t, unsafe_fixes, choice, crate::files::Tree::Memory(files, &crate::files::NO_MODES)).fixed))
            .collect();
        // Multi-file fixes after every file's own (SR-MULTI-FILE-FIXES).
        let start: std::collections::BTreeSet<String> =
            self.check_files(&texts).into_iter().filter(|d| crate::multi_file::wanted(d, unsafe_fixes, choice)).map(|d| d.file).collect();
        if !start.is_empty() {
            let snapshot = texts.clone();
            let mut pass = crate::multi_file::MultiFix::new(self, crate::multi_file::Base::Memory(&snapshot), self.virtual_sources(&snapshot), unsafe_fixes, choice);
            pass.run(&start);
            for (rel, _, text) in texts.iter_mut() {
                if pass.applied.contains_key(rel.as_str()) {
                    *text = pass.texts[rel.as_str()].clone();
                }
            }
        }
        let mut sources = self.virtual_sources(&texts);
        self.fix_graph(&mut sources, &self.graph_config().unwrap_or_default(), unsafe_fixes, 10);
        for (rel, _, text) in texts.iter_mut() {
            if let Some(s) = sources.iter().find(|s| &s.rel == rel) {
                *text = s.text.clone();
            }
        }
        texts.into_iter().map(|(r, _, t)| (r, t)).collect()
    }

    pub(crate) fn virtual_sources(&self, files: &[(String, Language, String)]) -> Vec<Source> {
        let mut v: Vec<Source> = files
            .iter()
            .map(|(rel, language, text)| Source { rel: rel.clone(), abs: self.config.root_dir.join(rel), language: Some(*language), text: text.clone(), reported: true })
            .collect();
        v.sort_by(|a, b| a.rel.cmp(&b.rel));
        v
    }
}

/// The `snipe-ignore` comments of a source: `snipe-ignore graph/…:
/// reason` works for project rules as for file rules.
pub(crate) fn suppressions(src: &Source) -> Vec<suppress::Suppression> {
    let Some(language) = src.language else { return Vec::new() };
    let root = snipe_lang::parse(language, &src.text);
    let comments = comment_ranges(&root, &src.text);
    let index = LineIndex::new(&src.text);
    suppress::find(&src.text, &comments, &index)
}

pub(crate) fn suppressed(sups: &[suppress::Suppression], d: &Diagnostic) -> bool {
    sups.iter().any(|s| s.reason.is_some() && s.target_line == d.start.line && s.rules.contains(&d.rule))
}

/// Whether a project-relative path is inside one of the checked paths.
pub(crate) fn within(rel: &str, scopes: &[String]) -> bool {
    scopes.is_empty() || scopes.iter().any(|s| s.is_empty() || s == "." || rel == s || rel.starts_with(&format!("{s}/")))
}

/// The checked paths, relative to the project root.
pub(crate) fn scopes(root: &Path, paths: &[PathBuf]) -> Vec<String> {
    paths
        .iter()
        .map(|p| {
            let abs = std::fs::canonicalize(p).unwrap_or_else(|_| p.clone());
            crate::discover::rel_path(&abs, root)
        })
        .collect()
}
