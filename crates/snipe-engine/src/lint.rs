//! One file through the check pipeline (SR-ARCHITECTURE decision 4.3):
//! read once, parse once, split embedded regions, build the semantic model
//! if a rule needs it, walk once dispatching each node to the rules whose
//! kinds match, then suppressions.

use crate::compile::{CompiledRule, Matcher};
use crate::discover::{FileEntry, language_enabled};
use crate::files::{Asked, ProjectFile, Tree};
use crate::timings::Phase;
use crate::{Project, suppress};
use snipe_baseline::exception::{Expiry, expiry};
use snipe_baseline::{AUTHOR_RULE, EXPIRED_RULE, EXPIRING_RULE, WITHOUT_EXPIRY_RULE};
use snipe_cache::KeyBuilder;
use snipe_config::{Layer, RuleConfig};
use snipe_core::MessageParts;
use snipe_core::{Diagnostic, FileEdit, FixChoice, FixClass, FixException, Language, LineIndex, Severity, Skipped, TextEdit};
use snipe_fix::{Candidate, DataFixContext, ExternalCall, FixContext, FixSpec, choice_edits, data_edits, edits_for, group_edits, run_external};
use snipe_lang::{Grammar, Region, RegionOptions, Root};
use snipe_match::{Match, interpolate};
use snipe_native::{Elsewhere, FileContext, NativeContext, NativeFinding};
use std::collections::BTreeSet;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::time::Instant;

/// The diagnostics of one file, or why it was skipped.
#[derive(Clone, Debug, Default)]
pub struct FileResult {
    pub diagnostics: Vec<Diagnostic>,
    pub skipped: Option<Skipped>,
}

/// How a lint pass is run.
pub(crate) struct RunMode<'a> {
    /// Run external fixers to compute their edits (fix mode only).
    pub external_fixers: bool,
    /// Fix candidates the fix loop refused: reported as `manual`.
    pub refused: Option<&'a BTreeSet<String>>,
    /// The file on disk starts with a byte-order mark, which the text does
    /// not hold (native rules see it in the bytes, decision 15b).
    pub bom: bool,
    /// Where native rules see the files around this one.
    pub tree: Tree<'a>,
    /// The label of the choice `fix` applies where a finding has choices;
    /// `None` applies each finding's `default` one (L4 decision 4).
    pub choice: Option<&'a str>,
}

impl RunMode<'static> {
    pub fn check() -> Self {
        RunMode { external_fixers: false, refused: None, bom: false, tree: Tree::Disk, choice: None }
    }
}

impl RunMode<'_> {
    /// The same pass for a file with a byte-order mark, or without.
    pub fn with_bom(self, bom: bool) -> Self {
        RunMode { bom, ..self }
    }
}

/// What lint_text hands the fix loop besides diagnostics.
pub(crate) struct LintOutput {
    pub diagnostics: Vec<Diagnostic>,
    /// Fixable diagnostics as candidates, in diagnostic order.
    pub candidates: Vec<(Candidate, FixClass)>,
    /// What native rules asked about other files: a cached result holds
    /// only while every answer does.
    pub asked: Vec<Asked>,
}

/// One file's cached lint result.
#[derive(serde::Serialize, serde::Deserialize)]
struct CachedFile {
    diagnostics: Vec<Diagnostic>,
    asked: Vec<Asked>,
}

/// A raw finding in host coordinates, before it becomes a diagnostic.
struct Finding {
    rule: usize,
    start: usize,
    end: usize,
    message: String,
    /// The message's three parts (L12) when the rule has them; `message` is
    /// then their joined line.
    parts: Option<snipe_core::MessageParts>,
    edits: Option<Vec<TextEdit>>,
    note: Option<String>,
    /// Structured facts a native rule attaches (`NativeRule::data_of`).
    data: Option<serde_json::Value>,
    /// A graded finding's own severity (a native rule's `severity_of`).
    severity: Option<Severity>,
    /// The text config files it is shown in too (a native rule's
    /// `elsewhere`, decision 15d).
    also: Vec<Elsewhere>,
    /// The highest rung this finding's own edit reaches, below its rule's
    /// (SR-LAW-4 decision 2); `None` keeps the rule's.
    rung: Option<FixClass>,
    /// Labelled alternatives instead of one edit (SR-LAW-4 decision 4).
    choices: Vec<FixChoice>,
    /// A multi-file fix's edits in other files (SR-MULTI-FILE-FIXES
    /// decision 1), in their own offsets: a region's mapping leaves them.
    files: Vec<FileEdit>,
}

/// The exception a `manual` finding reports (L4 decision 5): its rule's,
/// or `value` for a finding that dropped from a rule with none.
pub(crate) fn manual_exception(rule: &snipe_rules::RuleFile) -> FixException {
    rule.fix_exception.unwrap_or(FixException::Value)
}

/// The step a finding lowered to `manual` shows (L4 decision 16): the edit
/// the rule would have made, for a person or an agent to make by hand.
fn lowered_step(edits: &[TextEdit], choices: &[FixChoice], text: &str) -> String {
    let show = |e: &[TextEdit]| -> String {
        e.iter()
            .map(|x| {
                let was = text.get(x.start..x.end).unwrap_or_default();
                if was.is_empty() { format!("insert `{}`", x.text) } else if x.text.is_empty() { format!("delete `{was}`") } else { format!("replace `{was}` with `{}`", x.text) }
            })
            .collect::<Vec<_>>()
            .join("; ")
    };
    if !choices.is_empty() {
        let each: Vec<String> = choices.iter().map(|c| format!("{}: {}", c.label, show(&c.edits))).collect();
        return format!("This project lowered the rule's fix to `manual`; make one of these edits by hand — {}.", each.join(" · "));
    }
    if edits.is_empty() {
        return "This project lowered the rule's fix to `manual`; `snipe explain` shows what the rule requires.".into();
    }
    format!("This project lowered the rule's fix to `manual`; make this edit by hand: {}.", show(edits))
}

/// The step of a finding whose multi-file fix `multi_file = "off"` turned
/// off (SR-MULTI-FILE-FIXES decision 3): the edits the fix would have made,
/// file by file. Another file's edits name their bytes, as its text is not
/// at hand.
fn multi_file_off_step(edits: &[TextEdit], files: &[FileEdit], choices: &[FixChoice], rel: &str, text: &str) -> String {
    let show = |own: &[TextEdit], other: &[FileEdit]| -> String {
        let mut parts = Vec::new();
        if !own.is_empty() {
            parts.push(format!("in `{rel}`: {}", lowered_step(own, &[], text).trim_start_matches("This project lowered the rule's fix to `manual`; make this edit by hand: ").trim_end_matches('.')));
        }
        for f in other {
            let mut each: Vec<String> = f.edits.iter().map(|e| format!("bytes {}..{} → `{}`", e.start, e.end, e.text)).collect();
            if f.strip_bom {
                each.push("remove the byte-order mark".into());
            }
            parts.push(format!("in `{}`: {}", f.path, each.join("; ")));
        }
        parts.join(" · ")
    };
    let lead = "`multi_file = \"off\"` turns off fixes that edit several files; make these edits by hand";
    if !choices.is_empty() {
        let each: Vec<String> = choices.iter().map(|c| format!("{}: {}", c.label, show(&c.edits, &c.files))).collect();
        return format!("{lead}, one of — {}.", each.join(" | "));
    }
    format!("{lead}: {}.", show(edits, files))
}

/// The note that marks a finding as a whole-file range (SR-LAW-13 decision 4).
const WHOLE_FILE: &str = "whole-file-range";

/// Whether a finding's range is the whole of a file of two lines or more
/// (SR-LAW-13 decision 4): from the first byte to the end, bar the last
/// line break. A one-line file has no smaller span to point at.
pub(crate) fn covers_whole_file(text: &str, start: usize, end: usize) -> bool {
    let body = text.trim_end_matches(['\n', '\r']);
    start == 0 && end >= body.len() && body.contains('\n')
}

/// `snipe/internal-error`'s message (L12): `detail` is what the rule or
/// the engine said; a rule's own failure text already starts "rule `x` failed".
pub(crate) fn internal_error_parts(rule: &str, detail: &str) -> MessageParts {
    let detail = detail.strip_prefix(&format!("rule `{rule}` failed on this file: ")).unwrap_or(detail);
    MessageParts::new(
        format!("Rule `{rule}` failed on this file: {detail}"),
        "the rule crashed or could not finish, so its findings for this file are missing; the other rules ran normally",
        "Reporting the rule and the file to the rule's maintainer gets it fixed; nothing in your file changes",
    )
}

const FALLBACK_STEP: &str = "Make the change by hand; `snipe explain <rule>` shows what the rule requires.";

/// An engine diagnostic's severity for one file: its default, then the
/// config layers; `off` is `None`.
pub(crate) fn meta_severity(layers: &[Layer], id: &str) -> Option<Severity> {
    let rule = snipe_rules::engine_rule(id)?;
    let mut severity = Some(rule.severity);
    for l in layers {
        if let Some(s) = l.rules.get(id).and_then(|s| s.severity()) {
            severity = Severity::parse(s);
        }
    }
    severity
}

pub(crate) fn meta_diagnostic(entry_rel: &str, layers: &[Layer], id: &str, parts: snipe_core::MessageParts) -> Option<Diagnostic> {
    let rule = snipe_rules::engine_rule(id)?;
    let severity = meta_severity(layers, id)?;
    let pos = snipe_core::Position { line: 1, column: 1 };
    Some(Diagnostic {
        rule: id.to_owned(),
        severity,
        file: entry_rel.to_owned(),
        start_byte: 0,
        end_byte: 0,
        start: pos,
        end: pos,
        message: parts.joined(),
        what: Some(parts.what),
        why: Some(parts.why),
        after_fix: Some(parts.after_fix),
        fix: rule.fix,
        edits: Vec::new(),
        steps: rule.steps.iter().map(|s| s.to_string()).collect(),
        source: "engine".into(),
        note: None,
        data: None,
        choices: Vec::new(),
        fix_exception: if rule.fix == FixClass::Manual { snipe_rules::engine_fix_exception(id) } else { None },
        files: Vec::new(),
    })
}

/// The run's one note about the rules themselves, if it needs one:
/// `snipe/preview-off` when preview rules the config turns on were skipped
/// (W-209), else `snipe/no-rules` when no rule could run at all
/// (SR-RULE-PACKS decisions 6 and 9).
pub(crate) fn rules_notice(project: &Project) -> Option<Diagnostic> {
    if !preview_skipped(project).is_empty() {
        Some(preview_off(project))
    } else if !project.rules.has_rules() {
        Some(no_rules(project))
    } else {
        None
    }
}

/// `snipe/preview-off`, once per run: how many of the rules the config
/// turns on were skipped as preview, and the line that runs them.
/// The skipped preview rules this run is about: under `--rule`, only the
/// ones it names.
fn preview_skipped(project: &Project) -> Vec<&String> {
    let only = project.options.rules.as_ref();
    project.rules.preview_skipped.iter().filter(|id| only.is_none_or(|o| o.contains(id))).collect()
}

fn preview_off(project: &Project) -> Diagnostic {
    let file = project.config.root_file().map(|f| crate::discover::rel_path(f, project.root())).unwrap_or_else(|| ".".into());
    let skipped = preview_skipped(project);
    let n = skipped.len();
    let named = |k: usize| skipped.iter().take(k).map(|id| format!("`{id}`")).collect::<Vec<_>>().join(", ");
    let examples = if n <= 3 { named(n) } else { format!("{} and {} more", named(3), n - 3) };
    let runs = if project.rules.has_rules() { "the files were checked against the other rules only" } else { "no rule ran, so every file passed without being linted" };
    let rules = if n == 1 { "rule" } else { "rules" };
    meta_diagnostic(
        &file,
        &[],
        "snipe/preview-off",
        MessageParts::new(
            format!("{n} {rules} your config turns on {} preview and did not run ({examples}); add `preview = true` to run them", if n == 1 { "is" } else { "are" }),
            format!("a preview rule runs only when `preview = true` is set, and {runs}"),
            "with `preview = true` at the top of `snipe.toml`, the next run checks your files against those rules too; none of your files change",
        ),
    )
        .expect("an engine rule")
}

/// `snipe/no-rules`, once per run (SR-RULE-PACKS decision 6).
pub(crate) fn no_rules(project: &Project) -> Diagnostic {
    let file = project.config.root_file().map(|f| crate::discover::rel_path(f, project.root())).unwrap_or_else(|| ".".into());
    meta_diagnostic(
        &file,
        &[],
        "snipe/no-rules",
        MessageParts::new(
            "No rule pack and no local rule is configured",
            "snipe has no rules to check files against, so every file passed without being linted",
            "`snipe init` installs the packs for the languages in this repo; none of your files change, and the next run lints them",
        ),
    )
        .expect("an engine rule")
}

/// A file as read: its text without a BOM, and the raw bytes.
pub(crate) struct ReadFile {
    pub text: String,
    pub bom: bool,
    pub bytes: Vec<u8>,
}

impl Project {
    /// Read a file, or say why it is skipped (SR-ARCHITECTURE decisions 8
    /// and 10).
    pub(crate) fn read_entry(&self, entry: &FileEntry) -> Result<ReadFile, FileResult> {
        let _timed = self.timings.as_ref().map(|t| t.guard(Phase::Read));
        let layers = self.config.layers_for(&entry.abs);
        let skip = |id: &str, reason: String, parts: MessageParts| FileResult {
            diagnostics: meta_diagnostic(&entry.rel, &layers, id, parts).into_iter().collect(),
            skipped: Some(Skipped { file: entry.rel.clone(), reason }),
        };
        let unreadable = |e: std::io::Error| FileResult { diagnostics: vec![], skipped: Some(Skipped { file: entry.rel.clone(), reason: format!("unreadable: {e}") }) };
        let meta = std::fs::metadata(&entry.abs).map_err(unreadable)?;
        let max = self.config.max_file_size();
        if meta.len() > max {
            return Err(skip("snipe/file-too-large", format!("larger than `[files] max_file_size` ({} > {max} bytes)", meta.len()), Self::too_large(meta.len(), max)));
        }
        let bytes = std::fs::read(&entry.abs).map_err(unreadable)?;
        let Ok(text) = std::str::from_utf8(&bytes) else {
            return Err(skip("snipe/not-utf8", "not valid UTF-8".into(), Self::not_utf8()));
        };
        let (text, bom) = match text.strip_prefix('\u{feff}') {
            Some(t) => (t.to_owned(), true),
            None => (text.to_owned(), false),
        };
        if let Some((reason, parts)) = self.generated(&text) {
            return Err(skip("snipe/generated", reason, parts));
        }
        Ok(ReadFile { text, bom, bytes })
    }

    /// `snipe/file-too-large`'s message (L12).
fn too_large(len: u64, max: u64) -> MessageParts {
    MessageParts::new(
        format!("This file is {len} bytes, over the `[files] max_file_size` of {max}"),
        "snipe skips files this large so that one huge file cannot slow the run; none of its lines were checked",
        "Raising `[files] max_file_size` (or splitting the file) lets it be checked; the file itself is not touched",
    )
}

/// `snipe/not-utf8`'s message (L12).
fn not_utf8() -> MessageParts {
    MessageParts::new(
        "This file is not valid UTF-8",
        "snipe reads source as UTF-8 and cannot place a finding in any other encoding; none of its lines were checked",
        "Re-encoding it as UTF-8 lets it be checked; the text reads the same, only its bytes change",
    )
}

/// Why a file's text is skipped as generated, if it is (decision 10).
    fn generated(&self, text: &str) -> Option<(String, MessageParts)> {
        if self.config.lint_generated() {
            return None;
        }
        let mut end = text.len().min(1024);
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        let head = &text[..end];
        let marker = self.config.generated_markers().into_iter().find(|m| head.contains(m.as_str()))?;
        let reason = format!("marked generated (`{marker}`); set `[files] lint_generated = true` to check it");
        let parts = MessageParts::new(
            format!("This file is marked generated (`{marker}`) in its first lines"),
            "snipe skips generated files, because the generator overwrites any edit made to them; none of its lines were checked",
            "Setting `[files] lint_generated = true` makes snipe check it; no file changes. Fixing the generator instead is the lasting fix",
        );
        Some((reason, parts))
    }

    /// An editor's text of a file, through the same skips `check_file_asked`
    /// makes on the file on disk (SR-EDITOR decision 3).
    /// The as-of date as `YYYY-MM-DD`, for a native rule that asks
    /// (SR-ARCHITECTURE decision 15b).
    pub(crate) fn as_of_text(&self) -> Option<String> {
        self.as_of().date.map(|d| d.to_string())
    }

    pub(crate) fn check_unsaved(&self, entry: &FileEntry, text: &str, host: Option<&Root>) -> FileResult {
        let layers = self.config.layers_for(&entry.abs);
        let skip = |id: &str, reason: String, parts: MessageParts| FileResult {
            diagnostics: meta_diagnostic(&entry.rel, &layers, id, parts).into_iter().collect(),
            skipped: Some(Skipped { file: entry.rel.clone(), reason }),
        };
        let (len, max) = (text.len() as u64, self.config.max_file_size());
        if len > max {
            return skip("snipe/file-too-large", format!("larger than `[files] max_file_size` ({len} > {max} bytes)"), Self::too_large(len, max));
        }
        if let Some((reason, parts)) = self.generated(text) {
            return skip("snipe/generated", reason, parts);
        }
        let mut diagnostics = lint_text_with(self, entry, text, &RunMode::check(), host).diagnostics;
        diagnostics.extend(crate::format::check_diagnostics(self, entry, text));
        FileResult { diagnostics, skipped: None }
    }

    /// One file of a run, with the questions its rules asked about other
    /// files: a watch re-checks a file whose answers no longer hold (W-44).
    pub(crate) fn check_file_asked(&self, entry: &FileEntry) -> (FileResult, Vec<Asked>) {
        let file = match self.read_entry(entry) {
            Ok(f) => f,
            Err(skipped) => return (skipped, Vec::new()),
        };
        // A file a type rule checks depends on files outside its key (its
        // imports, the `tsconfig.json` chain): while a type program answers,
        // it is not cached; when none can, the reason is in the key
        // (SR-TYPES decision 12).
        let types = self.typed_rule_applies(entry).then(|| self.types_available(entry));
        let key = KeyBuilder::new("file+asked")
            .part(&entry.rel)
            .part(if file.bom { "bom" } else { "" })
            .part(entry.language.name())
            .part(&file.text)
            .part(self.rules.fingerprint.0)
            .part(self.config.fingerprint().0)
            .part(snipe_lang::GRAMMARS_FINGERPRINT)
            .part(snipe_format::ENGINES_FINGERPRINT)
            // The file's format options: `.editorconfig` is not in the
            // config fingerprint.
            .part(format!("{:?}", self.formatting.options_for(&entry.abs)))
            .part(format!("{:?}{:?}", self.options.languages, self.options.rules))
            // The providers' tables the rules read (SR-RULE-PACKS decision 19).
            .part(self.providers.key())
            // The file's targets from `pyproject.toml` and `browserslist`,
            // and the browser table's version (SR-CONFIG decision 11f).
            .part(self.targets_key(entry))
            // A dated `snipe-ignore` is judged on the as-of date.
            .part(self.exception_key(&file.text))
            .part(match &types {
                Some(Err(why)) => why.as_str(),
                _ => "",
            })
            .key();
        let cacheable = !matches!(types, Some(Ok(_)));
        // A result that read other files holds only while their answers do.
        let cached = if cacheable { self.cache.get::<CachedFile>(&key) } else { None };
        let cached = cached.filter(|c| crate::files::still_holds(self.root(), &c.asked, &|| self.as_of_text()));
        if let Some(t) = &self.timings {
            t.cache(cached.is_some());
        }
        let (mut diagnostics, asked) = match cached {
            Some(c) => (c.diagnostics, c.asked),
            None => {
                let mut out = lint_text(self, entry, &file.text, &RunMode::check().with_bom(file.bom));
                out.diagnostics.extend(crate::format::check_diagnostics(self, entry, &file.text));
                if cacheable && !out.diagnostics.iter().any(|d| d.rule == "snipe/internal-error") {
                    self.cache.put(&key, &CachedFile { diagnostics: out.diagnostics.clone(), asked: out.asked.clone() });
                }
                (out.diagnostics, out.asked)
            }
        };
        if file.bom {
            shift_for_bom(&mut diagnostics);
        }
        (FileResult { diagnostics, skipped: None }, asked)
    }
}

impl Project {
    /// Whether a rule that asks the project's TypeScript runs on `entry`.
    pub(crate) fn typed_rule_applies(&self, entry: &FileEntry) -> bool {
        if !matches!(entry.language, Language::Typescript | Language::Tsx) || !self.compiled.iter().any(|r| r.typed) {
            return false;
        }
        let layers = self.config.layers_for(&entry.abs);
        let only = self.options.rules.as_ref();
        self.compiled.iter().any(|r| {
            r.typed
                && r.applies_to_language(entry.language)
                && r.applies_to_path(&entry.rel)
                && only.is_none_or(|o| o.iter().any(|id| id == r.id()))
                && self.rules.effective(&r.loaded, &layers).is_some_and(|c| c.severity.is_some())
        })
    }
}

/// Rules see the text without its BOM; reported byte offsets are into the
/// file as it is on disk, so they move past the BOM's three bytes. A
/// whole-file engine diagnostic (no range, no edit) stays at 0.
pub(crate) fn shift_for_bom(diagnostics: &mut [Diagnostic]) {
    const BOM: usize = '\u{feff}'.len_utf8();
    for d in diagnostics {
        if d.start_byte == 0 && d.end_byte == 0 && d.edits.is_empty() && d.source == "engine" {
            continue;
        }
        d.start_byte += BOM;
        d.end_byte += BOM;
        for e in &mut d.edits {
            e.start += BOM;
            e.end += BOM;
        }
    }
}

/// One unit of a file: the host or an embedded region, with its rules.
struct Unit<'p> {
    language: Language,
    grammar: Grammar,
    root: Root,
    text: String,
    region: Option<Region>,
    rules: Vec<(usize, &'p CompiledRule, RuleConfig)>,
}

fn dominant_crlf(text: &str) -> bool {
    let crlf = text.matches("\r\n").count();
    crlf > 0 && crlf * 2 >= text.matches('\n').count()
}

/// Edits keep the file's line ending (SR-ARCHITECTURE decision 9).
fn with_line_endings(mut edits: Vec<TextEdit>, crlf: bool) -> Vec<TextEdit> {
    if crlf {
        for e in &mut edits {
            if e.text.contains('\n') {
                e.text = e.text.replace("\r\n", "\n").replace('\n', "\r\n");
            }
        }
    }
    edits
}

/// What a project extracts as embedded regions (SR-LINTER decision 3).
pub(crate) fn region_options(project: &Project) -> RegionOptions {
    RegionOptions { lint_code_blocks: project.config.lint_code_blocks(), tagged_templates: project.config.tagged_templates(), jsdoc_examples: project.config.jsdoc_examples() }
}

/// Whether a host language can hold regions under these options.
pub(crate) fn has_regions(language: Language, opts: RegionOptions) -> bool {
    match language {
        Language::Html | Language::Markdown => true,
        Language::Javascript | Language::Jsx | Language::Typescript | Language::Tsx => opts.tagged_templates || opts.jsdoc_examples,
        _ => false,
    }
}

pub(crate) fn comment_ranges(root: &Root, text: &str) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    for n in root.root().dfs() {
        let kind = n.kind();
        let r = n.range();
        if kind.contains("comment") || (kind == "html_block" && text[r.clone()].trim_start().starts_with("<!--")) {
            out.push((r.start, r.end));
        }
    }
    out
}

/// Lint one file's text.
pub(crate) fn lint_text(project: &Project, entry: &FileEntry, text: &str, mode: &RunMode<'_>) -> LintOutput {
    lint_text_with(project, entry, text, mode, None)
}

/// The host tree of `text`: a warm process's tree of it when it has one
/// (SR-ARCHITECTURE decision 23), otherwise a fresh parse. A tree of any
/// other text or grammar is never used, so the result is the same either way.
fn host_tree(entry: &FileEntry, text: &str, host: Option<&Root>) -> Root {
    match host {
        Some(root) if *root.lang() == Grammar::for_language(entry.language) && snipe_lang::text_of(root) == text => root.clone(),
        _ => snipe_lang::parse(entry.language, text),
    }
}

/// [`lint_text`], reusing `host` as the parse of `text` when it is one.
pub(crate) fn lint_text_with(project: &Project, entry: &FileEntry, text: &str, mode: &RunMode<'_>, host: Option<&Root>) -> LintOutput {
    let layers = project.config.layers_for(&entry.abs);
    let only = project.options.rules.as_ref();
    let active: Vec<(usize, &CompiledRule, RuleConfig)> = project
        .compiled
        .iter()
        .enumerate()
        .filter(|(_, r)| only.is_none_or(|o| o.iter().any(|id| id == r.id())))
        .filter(|(_, r)| !matches!(r.matcher, Matcher::Unsupported(_) | Matcher::Graph(_)))
        // Only a rule a preset turns on or a layer names can be on: the
        // rest of the packs' rules cost no glob and no settings (W-172).
        .filter(|(_, r)| r.loaded.default.is_some() || layers.iter().any(|l| l.rules.contains_key(r.id())))
        .filter(|(_, r)| r.applies_to_path(&entry.rel))
        .filter_map(|(i, r)| project.rules.effective(&r.loaded, &layers).filter(|c| c.severity.is_some()).map(|c| (i, r, c)))
        // A finding gated on the target (SR-RULE-FORMAT decision 2d): the
        // rule is quiet where the file's target is outside its range, or
        // unknown.
        .filter(|(_, r, _)| r.loaded.rule.finding_target.as_ref().is_none_or(|t| project.finding_admits(entry, r.id(), t)))
        .collect();

    let host_rules: Vec<_> = active.iter().filter(|(_, r, _)| r.applies_to_language(entry.language) && r.loaded.rule.host.is_none()).cloned().collect();
    let opts = region_options(project);
    let may_have_regions = has_regions(entry.language, opts);
    let region_rules_exist = may_have_regions
        && active.iter().any(|(_, r, _)| {
            r.loaded.rule.languages.iter().any(|l| *l != entry.language)
                || (entry.language == Language::Markdown && r.applies_to_language(Language::Markdown) && r.kinds_for(Grammar::MarkdownInline).is_some())
        });
    if host_rules.is_empty() && !region_rules_exist {
        // No rule runs here, but a suppression still has to name a rule and
        // give a reason (SR-LINTER decision 6).
        let mut diagnostics = Vec::new();
        if text.contains(suppress::MARKER) {
            let root = host_tree(entry, text, host);
            let comments = comment_ranges(&root, text);
            let index = LineIndex::new(text);
            apply_suppressions(&entry.rel, &layers, text, &index, &comments, project, &[], &mut diagnostics);
        }
        return LintOutput { diagnostics, candidates: Vec::new(), asked: Vec::new() };
    }

    let host_root = {
        let _timed = project.timings.as_ref().map(|t| t.guard(Phase::Parse));
        host_tree(entry, text, host)
    };
    let mut units: Vec<Unit> = Vec::new();
    if region_rules_exist {
        for region in snipe_lang::regions(entry.language, &host_root, text, opts) {
            if !language_enabled(project, &entry.abs, region.language) {
                continue;
            }
            // A `target:` rule's paths are about a whole file; inside another
            // file's region (front matter, a code block) it runs only where
            // its `host:` names that file's language (SR-RULE-FORMAT 3e).
            let rules: Vec<_> = active
                .iter()
                .filter(|(_, r, _)| r.applies_to_language(region.language) && r.loaded.rule.host.is_none_or(|h| h == entry.language))
                .filter(|(_, r, _)| !matches!(r.matcher, Matcher::Target(_)) || r.loaded.rule.host.is_some())
                .cloned()
                .collect();
            if rules.is_empty() {
                continue;
            }
            let rules: Vec<_> = rules.into_iter().filter(|(_, r, _)| r.kinds_for(region.grammar).is_some()).collect();
            if rules.is_empty() {
                continue;
            }
            let root = {
                let _timed = project.timings.as_ref().map(|t| t.guard(Phase::Parse));
                snipe_lang::parse_grammar(region.grammar, &region.text)
            };
            units.push(Unit { language: region.language, grammar: region.grammar, root, text: region.text.clone(), region: Some(region), rules });
        }
    }
    let host_text = text.to_owned();
    units.insert(0, Unit { language: entry.language, grammar: Grammar::for_language(entry.language), root: host_root, text: host_text, region: None, rules: host_rules });

    let crlf = dominant_crlf(text);
    // Every unit, regions included, sees the host file (decision 15b).
    let as_of = || project.as_of_text();
    let file = ProjectFile::new(&entry.rel, text, mode.bom, project.root(), mode.tree).with_as_of(&as_of).with_providers(&project.providers).with_project(project);
    let mut findings: Vec<Finding> = Vec::new();
    let mut comments: Vec<(usize, usize)> = Vec::new();
    // Type rules no program answered: they did not run (SR-TYPES decision 6).
    let mut not_run: BTreeSet<usize> = BTreeSet::new();
    for unit in &units {
        let (unit_findings, skipped) = run_unit(project, entry, unit, mode, &file);
        not_run.extend(skipped);
        // A region's offsets map back to the host; nothing inside a hole
        // (a template's `${…}`) does, and no edit may reach into one.
        let span = |s: usize, e: usize| match &unit.region {
            Some(r) => r.span_to_host(s, e),
            None => Some((s, e)),
        };
        let edit_span = |s: usize, e: usize| match &unit.region {
            Some(r) => r.edit_to_host(s, e),
            None => Some((s, e)),
        };
        for c in comment_ranges(&unit.root, &unit.text) {
            if let Some(m) = span(c.0, c.1) {
                comments.push(m);
            }
        }
        for mut f in unit_findings {
            let Some((s, e)) = span(f.start, f.end) else { continue };
            f.start = s;
            f.end = e;
            if let Some(edits) = f.edits.take() {
                let mapped: Option<Vec<TextEdit>> =
                    edits.into_iter().map(|ed| edit_span(ed.start, ed.end).map(|(s, e)| TextEdit::new(s, e, ed.text))).collect();
                match mapped {
                    Some(m) => f.edits = Some(with_line_endings(m, crlf)),
                    None => f.note = Some("fix-outside-region".into()),
                }
            }
            // Each choice maps like an edit set; one that reaches outside
            // the region is dropped, and none left is no fix.
            if !f.choices.is_empty() {
                let choices = std::mem::take(&mut f.choices);
                f.choices = choices
                    .into_iter()
                    .filter_map(|mut c| {
                        let mapped: Option<Vec<TextEdit>> =
                            c.edits.into_iter().map(|ed| edit_span(ed.start, ed.end).map(|(s, e)| TextEdit::new(s, e, ed.text))).collect();
                        c.edits = with_line_endings(mapped?, crlf);
                        Some(c)
                    })
                    .collect();
                if f.choices.is_empty() {
                    f.note = Some("fix-outside-region".into());
                }
            }
            findings.push(f);
        }
    }
    comments.sort();
    comments.dedup();

    let index = LineIndex::new(text);
    let mut diagnostics = Vec::new();
    // A rule that failed did not run, so a suppression of it is not unused.
    let failed: BTreeSet<&str> =
        findings.iter().filter(|f| f.note.as_deref() == Some(INTERNAL_ERROR)).map(|f| project.compiled[f.rule].id()).collect();
    let ran: Vec<(usize, &CompiledRule, RuleConfig)> =
        active.iter().filter(|(i, r, _)| !failed.contains(r.id()) && !not_run.contains(i)).cloned().collect();
    // Copies of findings in text config files (decision 15d), each with the
    // place of the finding it copies: kept only while that one is.
    let mut mirrors: Vec<((usize, usize, String), Diagnostic)> = Vec::new();
    for mut f in findings {
        let rule = &project.compiled[f.rule];
        let also = std::mem::take(&mut f.also);
        if f.note.as_deref() == Some(INTERNAL_ERROR) {
            // Decision 25: a rule failure is the engine's own diagnostic,
            // never the rule's, so no severity, suppression or cache hides it.
            if let Some(mut d) = meta_diagnostic(&entry.rel, &layers, "snipe/internal-error", internal_error_parts(rule.id(), &f.message)) {
                d.start_byte = f.start;
                d.end_byte = f.end;
                d.start = index.position(f.start);
                d.end = index.position(f.end);
                diagnostics.push(d);
            }
            continue;
        }
        // SR-LAW-13 decisions 3 and 4: a range covering the whole file is
        // drawn small for a rule that declares `file_wide`, and is a bug in
        // any other, an engine error, never drawn (`run_unit` marks it).
        if f.note.as_deref() == Some(WHOLE_FILE) && rule.loaded.rule.file_wide {
            f.note = None;
            f.start = 0;
            f.end = 0;
        } else if f.note.as_deref() == Some(WHOLE_FILE) {
            let lines = text.lines().count();
            let parts = MessageParts::new(
                format!("Rule `{}` flagged the whole file (lines 1–{lines})", rule.id()),
                "a rule must flag the smallest span that has the problem (L13), so a range covering the whole file is a bug in the rule; its finding was dropped",
                "Reporting the rule to its maintainer gets its range tightened; nothing in your file changes",
            );
            diagnostics.extend(meta_diagnostic(&entry.rel, &layers, "snipe/internal-error", parts));
            continue;
        }
        let cfg = active.iter().find(|(i, _, _)| *i == f.rule).map(|(_, _, c)| c).expect("an active rule");
        let declared = rule.loaded.rule.fix;
        // The finding's own rung, never above its rule's (L4 decision 2).
        let reach = f.rung.map_or(declared, |r| r.max(declared));
        // A target-gated fix is `auto` only where the file's target meets
        // the rule's `fix_target` (SR-RULE-FORMAT decision 2c); elsewhere
        // `suggest`, its note naming the line that would make it `auto`.
        let (reach, gate) = match &rule.loaded.rule.fix_target {
            Some(t) if reach == FixClass::Auto => match project.target_gate(entry, rule.id(), t, &|| crate::targets::fixed_text(text, f.start, f.end, f.edits.as_deref().unwrap_or_default())) {
                Ok(()) => (reach, None),
                Err(why) => (FixClass::Suggest, Some(why)),
            },
            _ => (reach, None),
        };
        let external = matches!(rule.fix, Some(FixSpec::External(_)));
        let mut note = f.note.or(gate);
        let mut edits = Vec::new();
        let mut choices = Vec::new();
        let mut files = std::mem::take(&mut f.files);
        let refused = |e: &[TextEdit]| mode.refused.is_some_and(|r| r.contains(&Candidate { rule: rule.id().to_owned(), edits: e.to_vec() }.key(text)));
        let class = match f.edits.filter(|e| !e.is_empty() || !files.is_empty()) {
            _ if declared == FixClass::Manual => FixClass::Manual,
            // Choices are `suggest` (L4 decision 4); a refused default
            // choice drops the finding to `manual` like a refused edit.
            _ if !f.choices.is_empty() => {
                if f.choices.iter().any(|c| c.default && refused(&c.edits)) {
                    note = note.or(Some("fix-refused".into()));
                    FixClass::Manual
                } else {
                    choices = f.choices;
                    reach.max(FixClass::Suggest)
                }
            }
            Some(e) => {
                let key = Candidate { rule: rule.id().to_owned(), edits: e.clone() }.key(text);
                if mode.refused.is_some_and(|r| r.contains(&key)) {
                    note = note.or(Some("fix-refused".into()));
                    FixClass::Manual
                } else {
                    edits = e;
                    reach
                }
            }
            // An external fixer runs in `snipe fix`; `check` names it.
            None if external && !mode.external_fixers && note.is_none() => {
                note = Some("external-fixer-runs-in-fix".into());
                declared
            }
            None => {
                note.get_or_insert_with(|| "fix-unavailable".into());
                FixClass::Manual
            }
        };
        if class == FixClass::Manual {
            files.clear();
        }
        // A fix that edits other files obeys `multi_file` (SR-MULTI-FILE-FIXES
        // decision 3): `suggest` keeps it a diff, `off` makes the finding
        // `manual` with its edits as the steps.
        let elsewhere = |fs: &[FileEdit]| fs.iter().any(|x| x.path != entry.rel && (!x.edits.is_empty() || x.strip_bom));
        let multi = class != FixClass::Manual && (elsewhere(&files) || choices.iter().any(|c: &FixChoice| elsewhere(&c.files)));
        let multi_off = multi && project.multi_file_of(rule.id(), &layers).0 == snipe_config::MultiFile::Off;
        let class = if multi && project.multi_file_of(rule.id(), &layers).0 == snipe_config::MultiFile::Suggest { class.max(FixClass::Suggest) } else { class };
        // A config entry may lower the rung, never raise it (L4 decision
        // 16). Lowered to `suggest`, the edit is offered, not applied;
        // lowered to `manual`, nothing applies it and it is the step to make.
        let own = class;
        let class = if multi_off { FixClass::Manual } else { cfg.fix.map_or(class, |f| class.max(f)) };
        let mut steps = if class == FixClass::Manual && own == FixClass::Manual {
            if rule.loaded.rule.steps.is_empty() { vec![FALLBACK_STEP.replace("<rule>", rule.id())] } else { rule.loaded.rule.steps.clone() }
        } else {
            Vec::new()
        };
        if class == FixClass::Manual && own != FixClass::Manual {
            if multi_off {
                steps.push(multi_file_off_step(&edits, &files, &choices, &entry.rel, text));
            } else {
                steps.push(lowered_step(&edits, &choices, text));
            }
            edits.clear();
            choices.clear();
            files.clear();
        }
        let fix_exception = match class {
            FixClass::Manual if multi_off => Some(FixException::Restructure),
            FixClass::Manual => Some(manual_exception(&rule.loaded.rule)),
            _ => None,
        };
        diagnostics.push(Diagnostic {
            rule: rule.id().to_owned(),
            severity: f.severity.or(cfg.severity).expect("active"),
            file: entry.rel.clone(),
            start_byte: f.start,
            end_byte: f.end,
            start: index.position(f.start),
            end: index.position(f.end),
            message: f.message,
            what: f.parts.as_ref().map(|p| p.what.clone()),
            why: f.parts.as_ref().map(|p| p.why.clone()),
            after_fix: f.parts.as_ref().map(|p| p.after_fix.clone()),
            fix: class,
            edits,
            steps,
            source: rule.loaded.source.label(),
            note,
            data: f.data,
            choices,
            fix_exception,
            files,
        });
        let primary = diagnostics.last().expect("just pushed");
        let mut refused = None;
        for e in also {
            match mirror(&file, primary, declared, &rule.loaded.rule.steps, e) {
                Ok(d) => mirrors.push(((primary.start_byte, primary.end_byte, primary.rule.clone()), d)),
                Err(why) => refused = refused.or(Some(why)),
            }
        }
        if let Some(why) = refused {
            diagnostics.extend(meta_diagnostic(&entry.rel, &layers, "snipe/internal-error", internal_error_parts(rule.id(), &why)));
        }
    }

    {
        let _timed = project.timings.as_ref().map(|t| t.guard(Phase::Suppress));
        apply_suppressions(&entry.rel, &layers, text, &index, &comments, project, &ran, &mut diagnostics);
    }
    // A copy goes where its finding goes: a suppression of the finding
    // suppresses it too (decision 15d).
    for ((start, end, id), d) in mirrors {
        if diagnostics.iter().any(|p| p.file == entry.rel && p.start_byte == start && p.end_byte == end && p.rule == id && p.message == d.message) {
            diagnostics.push(d);
        }
    }
    // A text config file is never written: its edits are for the editor.
    // A finding with choices offers its default one, or the one `fix`
    // was asked for (L4 decision 4).
    // A multi-file fix is applied after every file's own fixes, never in
    // the loop of one file (SR-MULTI-FILE-FIXES decision 2).
    let candidates = diagnostics
        .iter()
        .filter(|d| d.file == entry.rel && d.fix != FixClass::Manual && !d.is_multi_file())
        .filter_map(|d| d.applicable_edits(mode.choice).map(|e| (Candidate { rule: d.rule.clone(), edits: e.to_vec() }, d.fix)))
        .collect();
    LintOutput { diagnostics, candidates, asked: file.asked() }
}
#[allow(clippy::too_many_arguments)]
fn apply_suppressions(
    rel: &str,
    layers: &[Layer],
    text: &str,
    index: &LineIndex<'_>,
    comments: &[(usize, usize)],
    project: &Project,
    active: &[(usize, &CompiledRule, RuleConfig)],
    diagnostics: &mut Vec<Diagnostic>,
) {
    let aliases = project.aliases.as_ref();
    let mut sups = suppress::find_with(text, comments, index, aliases.map_or(&[][..], |a| &a.tools[..]));
    if sups.is_empty() {
        return;
    }
    if let Some(a) = aliases {
        suppress::translate(&mut sups, &a.ported);
    }
    // Dated exceptions (SR-BASELINE decision 9): the as-of date is read
    // only when a comment carries a date; an expired one covers nothing.
    let exceptions = project.exceptions;
    let as_of = if sups.iter().any(|s| s.dated.expires.is_some()) { project.as_of().date } else { None };
    let states: Vec<Expiry> = sups.iter().map(|s| expiry(as_of, s.dated.expires, None, s.dated.warn_days.unwrap_or(exceptions.warn_days))).collect();
    diagnostics.retain(|d| {
        if d.rule.starts_with("snipe/") {
            return true;
        }
        for (i, s) in sups.iter_mut().enumerate() {
            if s.dated.bad.is_some() || matches!(states[i], Expiry::Expired { .. }) {
                continue;
            }
            if s.reason.is_some() && s.target_line == d.start.line && suppress::covers(s, &d.rule) {
                s.used = true;
                return false;
            }
        }
        true
    });
    for (s, state) in sups.iter().zip(&states) {
        // Another tool's comment is that tool's to judge: never unknown,
        // unreasoned or unused here (SR-LINTER decision 6).
        if s.alias.is_some() {
            continue;
        }
        let meta = |id: &str, parts: MessageParts, fix: Option<TextEdit>| -> Option<Diagnostic> {
            let mut d = meta_diagnostic(rel, layers, id, parts)?;
            d.start_byte = s.start;
            d.end_byte = s.end;
            d.start = index.position(s.start);
            d.end = index.position(s.end);
            if let Some(e) = fix {
                d.edits = vec![e];
                d.steps.clear();
            }
            Some(d)
        };
        let unknown: Vec<&String> = s
            .rules
            .iter()
            .filter(|r| project.rules.get(r).is_none() && snipe_rules::engine_rule(r).is_none())
            .collect();
        if s.rules.is_empty() || !unknown.is_empty() {
            let (what, why) = if s.rules.is_empty() {
                ("This `snipe-ignore` names no rule".to_owned(), "a suppression has to say which rule it silences, so this one silences nothing".to_owned())
            } else {
                (format!("This `snipe-ignore` names unknown rule `{}`", unknown[0]), format!("no rule `{}` exists in this project, so this suppression silences nothing", unknown[0]))
            };
            diagnostics.extend(meta(
                "snipe/unknown-suppression",
                MessageParts::new(what, why, "Naming a rule that exists (see `snipe rules`) makes it take effect; only this comment changes"),
                None,
            ));
            continue;
        }
        if s.reason.is_none() {
            diagnostics.extend(meta(
                "snipe/suppression-needs-reason",
                MessageParts::new(
                    "This `snipe-ignore` has no reason",
                    "a suppression without a reason cannot be reviewed later: nobody can tell whether it is still needed",
                    "Adding the reason as `snipe-ignore <rule>: <reason>` changes only this comment; the finding stays suppressed",
                ),
                None,
            ));
            continue;
        }
        if let Some(bad) = &s.dated.bad {
            diagnostics.extend(meta(
                "snipe/unknown-suppression",
                MessageParts::new(
                    "This `snipe-ignore` has a dated key that cannot be read",
                    format!("{bad}, so the suppression is ignored and silences nothing"),
                    "Correcting the key makes the suppression apply again; only this comment changes",
                ),
                None,
            ));
            continue;
        }
        let ids = s.rules.join(", ");
        if let Some(by) = s.dated.by.as_deref().filter(|b| !snipe_baseline::exception::valid_email(b)) {
            diagnostics.extend(meta(
                AUTHOR_RULE,
                MessageParts::new(
                    format!("This `snipe-ignore {ids}` has `by={by}`"),
                    "`by=` must be an email address, so nobody can be asked about this exception",
                    "Writing an email address in `by=` changes only this comment; the suppression keeps working",
                ),
                None,
            ));
        }
        if exceptions.require_expiry && s.dated.expires.is_none() {
            diagnostics.extend(meta(
                WITHOUT_EXPIRY_RULE,
                MessageParts::new(
                    format!("This `snipe-ignore {ids}` has no `expires=`"),
                    "`[exceptions] require_expiry` is on, so every suppression must say when it ends",
                    "Adding `expires=<date>` changes only this comment; the suppression holds until that date",
                ),
                None,
            ));
        }
        match *state {
            Expiry::Expired { expires } => {
                diagnostics.extend(meta(
                    EXPIRED_RULE,
                    MessageParts::new(
                        format!("This `snipe-ignore {ids}` expired on {expires}"),
                        "an expired suppression no longer silences anything, so the findings it hid are back",
                        "Fixing those findings and deleting the comment closes this; extending `expires=` hides them again",
                    ),
                    None,
                ));
                continue;
            }
            Expiry::Expiring { days, expires } => {
                diagnostics.extend(meta(
                    EXPIRING_RULE,
                    MessageParts::new(
                        format!("This `snipe-ignore {ids}` expires {}", snipe_baseline::exception::when(days, expires)),
                        "when it ends the suppression stops silencing its findings and they return as warnings",
                        "Fixing the findings and deleting this comment removes the need; extending `expires=` only postpones it",
                    ),
                    None,
                ));
            }
            Expiry::Holds => {}
        }
        let all_ran = s.rules.iter().all(|r| active.iter().any(|(_, a, _)| a.id() == r));
        if !s.used && all_ran {
            let (a, b) = suppress::removal(text, s);
            diagnostics.extend(meta(
                "snipe/unused-suppression",
                MessageParts::new(
                    format!("This `snipe-ignore {}` suppresses nothing", s.rules.join(", ")),
                    "no finding of that rule sits on the line it covers, so the comment is dead weight that hides future ones",
                    "Deleting the comment changes no behaviour; the code is untouched",
                ),
                Some(TextEdit::delete(a, b)),
            ));
        }
    }
}

/// The copy of `primary` at `e`, a place in a text config file (SR-LAW-3
/// decision 10, SR-ARCHITECTURE decision 15d): the same rule, severity and
/// message; its own edits when the rule gave some and its fix class allows
/// them, else `manual`, with a step that names where the fix is. `data`
/// carries `primary`: that finding's file, line and column.
fn mirror(file: &dyn FileContext, primary: &Diagnostic, declared: FixClass, steps: &[String], e: Elsewhere) -> Result<Diagnostic, String> {
    if !snipe_core::is_text_config(&e.path) {
        return Err(format!("it put a finding in `{}`, which is not a text config file (SR-LAW-3 decision 10)", e.path));
    }
    let text = file.read(&e.path).ok_or_else(|| format!("it put a finding in `{}`, which cannot be read", e.path))?;
    let ok = |o: usize| text.is_char_boundary(o);
    if e.start > e.end || !ok(e.start) || !ok(e.end) || e.edits.iter().any(|x| x.start > x.end || !ok(x.start) || !ok(x.end)) {
        return Err(format!("its place in `{}` is not a range of that file", e.path));
    }
    let index = LineIndex::new(&text);
    let at = format!("{}:{}:{}", primary.file, primary.start.line, primary.start.column);
    let (fix, edits, steps) = if declared != FixClass::Manual && !e.edits.is_empty() {
        (declared, e.edits, Vec::new())
    } else {
        let mut s = steps.to_vec();
        s.push(format!("This finding is reported at `{at}` too; fixing it there clears it here."));
        (FixClass::Manual, Vec::new(), s)
    };
    let mut data = match primary.data.clone() {
        Some(serde_json::Value::Object(m)) => m,
        Some(v) => serde_json::Map::from_iter([("value".to_owned(), v)]),
        None => serde_json::Map::new(),
    };
    data.insert("primary".into(), serde_json::json!({ "file": primary.file, "line": primary.start.line, "column": primary.start.column }));
    Ok(Diagnostic {
        rule: primary.rule.clone(),
        severity: primary.severity,
        file: e.path,
        start_byte: e.start,
        end_byte: e.end,
        start: index.position(e.start),
        end: index.position(e.end),
        message: primary.message.clone(),
        what: primary.what.clone(),
        why: primary.why.clone(),
        after_fix: primary.after_fix.clone(),
        fix,
        edits,
        steps,
        source: primary.source.clone(),
        note: None,
        data: Some(serde_json::Value::Object(data)),
        choices: Vec::new(),
        fix_exception: None,
        files: Vec::new(),
    })
}

/// The note that marks a finding as a rule failure (decision 25).
const INTERNAL_ERROR: &str = "internal-error";

fn internal_error(rule: usize, start: usize, end: usize, id: &str, what: &str) -> Finding {
    Finding { rule, start, end, message: format!("rule `{id}` failed on this file: {what}"), parts: None, edits: None, note: Some(INTERNAL_ERROR.into()), data: None, severity: None, also: Vec::new(), rung: None, choices: Vec::new(), files: Vec::new() }
}

fn panic_message(p: &(dyn std::any::Any + Send)) -> String {
    p.downcast_ref::<&str>().map(|s| s.to_string()).or_else(|| p.downcast_ref::<String>().cloned()).unwrap_or_else(|| "panic".into())
}

/// Walk one unit once, dispatching each node to the rules whose kinds
/// match (decision 15); a rule that panics is isolated (decision 25).
fn run_unit(project: &Project, entry: &FileEntry, unit: &Unit<'_>, mode: &RunMode<'_>, file: &ProjectFile<'_>) -> (Vec<Finding>, Vec<usize>) {
    if unit.rules.is_empty() {
        return (Vec::new(), Vec::new());
    }
    let grammar = unit.grammar;
    let n = unit.rules.len();
    let mut failed: Vec<Option<String>> = vec![None; n];
    let timings = project.timings.as_ref();
    // An idle options-only rule (SR-RULE-FORMAT decision 2e) builds nothing.
    let idle = |r: &crate::compile::CompiledRule, cfg: &RuleConfig| matches!(&r.matcher, Matcher::Native(nr) if snipe_native::is_idle(*nr, &cfg.options));
    let semantic = if unit.rules.iter().any(|(_, r, c)| r.needs_semantic && !idle(r, c)) {
        let _timed = timings.map(|t| t.guard(Phase::Semantic));
        match catch_unwind(AssertUnwindSafe(|| snipe_semantic::build(unit.language, &unit.root, &unit.text))) {
            Ok(model) => model,
            // A model that panics fails every rule that needs it (decision 25);
            // the other rules still run.
            Err(p) => {
                let why = format!("the semantic model failed: {}", panic_message(p.as_ref()));
                for (slot, (_, r, _)) in unit.rules.iter().enumerate() {
                    if r.needs_semantic {
                        failed[slot] = Some(why.clone());
                    }
                }
                None
            }
        }
    } else {
        None
    };
    let _timed = timings.map(|t| t.guard(Phase::Rules));
    let mut by_kind: Vec<Vec<usize>> = Vec::new();
    let mut any_kind: Vec<usize> = Vec::new();
    for (slot, (_, rule, cfg)) in unit.rules.iter().enumerate() {
        // An options-only rule (SR-RULE-FORMAT decision 2e) with none of its
        // options set finds nothing: it is asked about no node at all.
        if let Matcher::Native(nr) = &rule.matcher
            && snipe_native::is_idle(*nr, &cfg.options)
        {
            continue;
        }
        match rule.kinds_for(grammar) {
            None => {}
            Some(None) => any_kind.push(slot),
            Some(Some(kinds)) => {
                for k in kinds {
                    let k = k as usize;
                    if by_kind.len() <= k {
                        by_kind.resize(k + 1, Vec::new());
                    }
                    by_kind[k].push(slot);
                }
            }
        }
    }
    let mut matches: Vec<Vec<Match>> = vec![Vec::new(); n];
    let mut native: Vec<Vec<NativeFinding>> = vec![Vec::new(); n];
    let empty = std::collections::BTreeMap::new();
    // A native rule that names a config section reads its keys as options,
    // under the rule's own (SR-RULE-PACKS decision 15).
    let sectioned: Vec<Option<std::collections::BTreeMap<String, serde_json::Value>>> = unit
        .rules
        .iter()
        .map(|(_, rule, cfg)| match &rule.matcher {
            Matcher::Native(nr) => nr.config_section().map(|name| {
                let mut o = project.config.section_options(name);
                o.extend(cfg.options.clone());
                o
            }),
            _ => None,
        })
        .collect();
    // A rule whose `match:` needs a certain kind of parent is not asked about
    // a node whose parent has another; the walk that visits the nodes knows
    // the parent, where asking a node for it walks down from the root.
    let gates: Vec<Option<&snipe_match::ParentGate>> = unit
        .rules
        .iter()
        .map(|(_, rule, _)| match &rule.matcher {
            Matcher::Match(_) => rule.compiled_match(grammar).map(snipe_match::CompiledMatch::parent_gate).filter(|g| !g.is_empty()),
            _ => None,
        })
        .collect();
    let parents = gates.iter().any(Option::is_some).then(|| snipe_lang::preorder_parents(&unit.root.root()));
    // The walks agree node for node; if one ever did not, no gate is applied.
    let mut aligned = parents.is_some();
    // The rules to ask about one node, in rule order; one buffer for the unit.
    let mut slots: Vec<usize> = Vec::new();
    for (visited, node) in unit.root.root().dfs().enumerate() {
        let k = node.kind_id() as usize;
        let parent_kind = match &parents {
            Some(p) if aligned => match p.get(visited) {
                Some(&(id, kind)) if id == node.node_id() => Some(kind),
                _ => {
                    aligned = false;
                    None
                }
            },
            _ => None,
        };
        slots.clear();
        if let Some(own) = by_kind.get(k) {
            slots.extend_from_slice(own);
        }
        if !any_kind.is_empty() {
            slots.extend(&any_kind);
            slots.sort_unstable();
        }
        for &slot in &slots {
            if failed[slot].is_some() {
                continue;
            }
            if let (Some(parent), Some(gate)) = (parent_kind, gates[slot])
                && !gate.allows(k as u16, parent)
            {
                continue;
            }
            let (index, rule, cfg) = &unit.rules[slot];
            let started = timings.map(|_| Instant::now());
            match &rule.matcher {
                Matcher::Match(_) => {
                    let cm = rule.compiled_match(grammar).expect("dispatched for this grammar");
                    match catch_unwind(AssertUnwindSafe(|| cm.try_match_with(node.clone(), semantic.as_ref(), &cfg.options))) {
                        Ok(Some(m)) => {
                            if !matches[slot].iter().any(|x| x.start == m.start && x.end == m.end) {
                                matches[slot].push(m);
                            }
                        }
                        Ok(None) => {}
                        Err(p) => failed[slot] = Some(panic_message(p.as_ref())),
                    }
                }
                Matcher::Native(nr) => {
                    let options = match &sectioned[slot] {
                        Some(o) => o,
                        None if cfg.options.is_empty() => &empty,
                        None => &cfg.options,
                    };
                    let ctx = NativeContext { source: &unit.text, language: unit.language, semantic: semantic.as_ref(), options, data: &rule.loaded.data, file };
                    let out = &mut native[slot];
                    if let Err(p) = catch_unwind(AssertUnwindSafe(|| nr.check(node.clone(), &ctx, out))) {
                        failed[slot] = Some(panic_message(p.as_ref()));
                    }
                }
                Matcher::Graph(_) | Matcher::Target(_) | Matcher::TypeErrors | Matcher::Unsupported(_) => {}
            }
            if let (Some(t), Some(s)) = (timings, started) {
                t.rule(*index, s);
            }
        }
    }
    let (type_errors, not_run) = ask_types(project, entry, unit, &mut matches, &mut failed);

    let mut out = Vec::new();
    // The data tree, built once for every `target:` rule of the unit; a
    // build that panics fails each of them (decision 25).
    let mut data_tree: Option<Result<Option<snipe_match::data::DataTree>, String>> = None;
    for (slot, (index, rule, cfg)) in unit.rules.iter().enumerate() {
        if let Some(why) = &failed[slot] {
            out.push(internal_error(*index, 0, 0, rule.id(), why));
            continue;
        }
        let started = timings.map(|_| Instant::now());
        let ctx = FixContext { source: &unit.text, root: &unit.root, language: unit.language, semantic: semantic.as_ref() };
        let wants_fix = rule.loaded.rule.fix != FixClass::Manual;
        match &rule.matcher {
            Matcher::Native(nr) => {
                let options = sectioned[slot].as_ref().unwrap_or(&unit.rules[slot].2.options);
                let nctx = NativeContext { source: &unit.text, language: unit.language, semantic: semantic.as_ref(), options, data: &rule.loaded.data, file };
                for f in std::mem::take(&mut native[slot]) {
                    let severity = nr.severity_of(&f, options);
                    let data = nr.data_of(&f, options);
                    let also = match catch_unwind(AssertUnwindSafe(|| nr.elsewhere(&f, &nctx))) {
                        Ok(a) => a,
                        Err(p) => {
                            out.push(internal_error(*index, 0, 0, rule.id(), &panic_message(p.as_ref())));
                            Vec::new()
                        }
                    };
                    let (rung, choices) = match catch_unwind(AssertUnwindSafe(|| (nr.rung_of(&f, &nctx), nr.choices_of(&f, &nctx)))) {
                        Ok(r) => r,
                        Err(p) => {
                            out.push(internal_error(*index, 0, 0, rule.id(), &panic_message(p.as_ref())));
                            (None, Vec::new())
                        }
                    };
                    let choices = if wants_fix { choices } else { Vec::new() };
                    let files = if wants_fix && choices.is_empty() { snipe_native::files_in(&f.edits) } else { Vec::new() };
                    let edits = (wants_fix && !f.edits.is_empty() && choices.is_empty()).then(|| snipe_native::plain_edits(f.edits));
                    // L12: the engine's text is `what`; the rule's file gives `why` and `after_fix` (W-201).
                    let (message, parts) = match &rule.loaded.rule.block.message {
                        Some(m) => m.native(f.message),
                        None => (f.message, None),
                    };
                    out.push(Finding { rule: *index, start: f.start, end: f.end, message, parts, edits, note: None, data, severity, also, rung, choices, files });
                }
            }
            Matcher::Match(_) => {
                let ms = &matches[slot];
                if ms.is_empty() {
                    continue;
                }
                let message = rule.loaded.rule.block.message.clone().expect("the loader requires a message (L12)");
                let mut per: Vec<(Option<Vec<TextEdit>>, Option<String>)> = vec![(None, None); ms.len()];
                let mut per_choices: Vec<Vec<FixChoice>> = vec![Vec::new(); ms.len()];
                match (&rule.fix, wants_fix) {
                    (Some(spec @ FixSpec::Choices(_)), true) => {
                        for (i, m) in ms.iter().enumerate() {
                            match catch_unwind(AssertUnwindSafe(|| choice_edits(spec, m, &ctx))) {
                                Ok(Ok(c)) => per_choices[i] = c,
                                Ok(Err(e)) => per[i].1 = Some(format!("fix-unavailable: {e}")),
                                Err(p) => per[i].1 = Some(format!("fix-unavailable: {}", panic_message(p.as_ref()))),
                            }
                        }
                    }
                    (Some(spec @ FixSpec::Steps(_)), true) if spec.is_group() => {
                        let r = catch_unwind(AssertUnwindSafe(|| group_edits(spec, ms, &ctx)));
                        let res = match r {
                            Ok(Ok(e)) => (Some(e), None),
                            Ok(Err(e)) => (None, Some(format!("fix-unavailable: {e}"))),
                            Err(p) => (None, Some(format!("fix-unavailable: {}", panic_message(p.as_ref())))),
                        };
                        per = vec![res; ms.len()];
                    }
                    (Some(spec @ FixSpec::Steps(_)), true) => {
                        for (i, m) in ms.iter().enumerate() {
                            per[i] = match catch_unwind(AssertUnwindSafe(|| edits_for(spec, m, &ctx))) {
                                Ok(Ok(e)) => (Some(e), None),
                                Ok(Err(e)) => (None, Some(format!("fix-unavailable: {e}"))),
                                Err(p) => (None, Some(format!("fix-unavailable: {}", panic_message(p.as_ref())))),
                            };
                        }
                    }
                    (Some(FixSpec::External(cmd)), true) => {
                        let allowed = rule.loaded.external_allowed;
                        let res = if !allowed {
                            (None, Some("external-fixer-not-allowed: add the pack to `allow_pack_fixers`".to_owned()))
                        } else if !mode.external_fixers {
                            (None, None)
                        } else {
                            let call = ExternalCall {
                                command: cmd,
                                cwd: project.root(),
                                timeout: project.config.external_timeout(),
                                rule: rule.id(),
                                file: &entry.rel,
                                language: unit.language.name(),
                                source: &unit.text,
                                matches: ms,
                            };
                            match run_external(&call) {
                                Ok(e) => (Some(e), None),
                                Err(e) => (None, Some(format!("external-fixer-failed: {e}"))),
                            }
                        };
                        per = vec![res; ms.len()];
                    }
                    _ => {}
                }
                for ((m, (edits, note)), choices) in ms.iter().zip(per).zip(per_choices) {
                    // Outside `auto_when:` an `auto` rule's finding is `suggest`.
                    let rung = (!m.auto).then_some(FixClass::Suggest);
                    let (message, parts) = message.render(|t| interpolate(&snipe_match::expand_options(t, &rule.loaded.rule.options, &cfg.options), m, &unit.text));
                    // `at:` narrows the range; the fix still replaces the match (L13).
                    let (start, end) = m.flag();
                    out.push(Finding {
                        rule: *index,
                        start,
                        end,
                        message,
                        parts,
                        edits,
                        note,
                        data: None,
                        severity: None,
                        also: Vec::new(),
                        rung,
                        choices,
                        files: Vec::new(),
                    });
                }
            }
            Matcher::Graph(_) => {}
            Matcher::Target(t) => {
                let tree = data_tree.get_or_insert_with(|| {
                    catch_unwind(AssertUnwindSafe(|| snipe_match::data::build(unit.language, unit.root.root().get_inner_node(), &unit.text)))
                        .map_err(|p| format!("the data tree failed: {}", panic_message(p.as_ref())))
                });
                let tree = match tree {
                    Ok(Some(t)) => &*t,
                    Ok(None) => continue,
                    Err(why) => {
                        out.push(internal_error(*index, 0, 0, rule.id(), why));
                        continue;
                    }
                };
                let found = match catch_unwind(AssertUnwindSafe(|| t.check(tree))) {
                    Ok(f) => f,
                    Err(p) => {
                        out.push(internal_error(*index, 0, 0, rule.id(), &panic_message(p.as_ref())));
                        continue;
                    }
                };
                let message = rule.loaded.rule.block.message.clone().expect("the loader requires a message (L12)");
                for f in found {
                    let (edits, note) = match (&rule.data_fix, wants_fix) {
                        (Some(steps), true) => {
                            let ctx = DataFixContext { source: &unit.text, language: unit.language, tree, document: f.document, assert: &t.assert };
                            match catch_unwind(AssertUnwindSafe(|| data_edits(steps, &ctx, &f.slot))) {
                                Ok(Ok(e)) => (Some(e), None),
                                Ok(Err(e)) => (None, Some(format!("fix-unavailable: {e}"))),
                                Err(p) => (None, Some(format!("fix-unavailable: {}", panic_message(p.as_ref())))),
                            }
                        }
                        _ => (None, None),
                    };
                    let (text, parts) = message.render(|t| snipe_match::target::interpolate(t, tree, &f.slot, &unit.text, f.error.as_deref()));
                    out.push(Finding { rule: *index, start: f.start, end: f.end, message: text, parts, edits, note, data: None, severity: None, also: Vec::new(), rung: None, choices: Vec::new(), files: Vec::new() });
                }
            }
            Matcher::TypeErrors => {
                for d in type_errors.iter().flatten() {
                    // TypeScript's warnings stay warnings; its errors take
                    // the rule's severity.
                    let severity = (d.category == "warning").then_some(Severity::Warn);
                    let (message, parts) = match &rule.loaded.rule.block.message {
                        Some(m) => m.native(format!("TS{}: {}", d.code, d.message)),
                        None => (format!("TS{}: {}", d.code, d.message), None),
                    };
                    out.push(Finding { rule: *index, start: d.start, end: d.end, message, parts, edits: None, note: None, data: None, severity, also: Vec::new(), rung: None, choices: Vec::new(), files: Vec::new() });
                }
            }
            Matcher::Unsupported(_) => {}
        }
        if let (Some(t), Some(s)) = (timings, started) {
            t.rule(*index, s);
        }
    }
    // SR-LAW-13 decision 4: a finding whose range is the whole unit and
    // more than one top-level node cannot be the smallest span; mark it for
    // the engine error. A unit that is one construct is that construct.
    let tops = unit.root.root().children().filter(|c| c.is_named()).count();
    if tops >= 2 {
        for f in out.iter_mut().filter(|f| f.note.as_deref() != Some(INTERNAL_ERROR)) {
            if covers_whole_file(&unit.text, f.start, f.end) {
                f.note = Some(WHOLE_FILE.into());
            }
        }
    }
    (out, not_run)
}

/// The type questions of a unit (SR-TYPES), asked once after matching: a
/// type rule's matches are kept only where every answer holds, and
/// `ts/type-error` gets TypeScript's diagnostics. Where no program can
/// answer (a region, no TypeScript ≥ 7.1, no Node, a hook with no warm
/// program), the type rules do not run, and their indexes come back.
fn ask_types(
    project: &Project,
    entry: &FileEntry,
    unit: &Unit<'_>,
    matches: &mut [Vec<Match>],
    failed: &mut [Option<String>],
) -> (Option<Vec<snipe_types::TsDiagnostic>>, Vec<usize>) {
    let typed: Vec<usize> = (0..unit.rules.len()).filter(|s| unit.rules[*s].1.typed && failed[*s].is_none()).collect();
    if typed.is_empty() {
        return (None, Vec::new());
    }
    let skip = |matches: &mut [Vec<Match>]| {
        for s in &typed {
            matches[*s].clear();
        }
        (None, typed.iter().map(|s| unit.rules[*s].0).collect())
    };
    // Only a TypeScript file's own text has a program: never a region.
    if unit.region.is_some() || !matches!(unit.language, Language::Typescript | Language::Tsx) {
        return skip(matches);
    }
    let grammar = unit.grammar;
    let mut questions: Vec<snipe_types::Question> = Vec::new();
    for s in &typed {
        if let Some(cm) = unit.rules[*s].1.compiled_match(grammar) {
            for m in &matches[*s] {
                questions.extend(cm.type_questions(m).into_iter().map(|(start, end, question)| snipe_types::Question { start, end, question }));
            }
        }
    }
    questions.sort();
    questions.dedup();
    let wants_errors = typed.iter().any(|s| matches!(unit.rules[*s].1.matcher, Matcher::TypeErrors));
    if questions.is_empty() && !wants_errors {
        // Nothing to ask: no program is loaded, but a gap is still noted.
        return match project.types_available(entry) {
            Ok(_) => (None, Vec::new()),
            Err(_) => skip(matches),
        };
    }
    let helper = match project.types_helper(entry) {
        Ok(h) => h,
        Err(_) => return skip(matches),
    };
    let asked = helper.lock().unwrap_or_else(|e| e.into_inner()).check(&entry.abs, &unit.text, &questions, wants_errors);
    let answers = match asked {
        Ok(a) => a,
        Err(e) => {
            // A helper that fails on a file fails its type rules there
            // (decision 25); the other rules still run.
            for s in &typed {
                failed[*s] = Some(format!("the type helper failed: {e}"));
            }
            return (None, Vec::new());
        }
    };
    let answer = |start: usize, end: usize, question: &'static str| -> Option<bool> {
        let q = snipe_types::Question { start, end, question };
        questions.binary_search(&q).ok().and_then(|i| answers.answers[i])
    };
    for s in &typed {
        if let Some(cm) = unit.rules[*s].1.compiled_match(grammar) {
            matches[*s].retain(|m| cm.types_hold(m, &answer));
        }
    }
    (wants_errors.then_some(answers.diagnostics), Vec::new())
}
