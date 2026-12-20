//! The format pipeline (SR-FORMATTER decisions 1 and 4): `snipe format`,
//! the format step at the end of `fix`, and the `format/unformatted`
//! finding of `check`.

use crate::discover::FileEntry;
use crate::fix::{WriteError, safe_write};
use crate::lint::{FileResult, RunMode, lint_text, meta_diagnostic};
use crate::{CheckReport, EngineError, Project};
use snipe_core::{Diagnostic, LineIndex, MessageParts, TextEdit};
use snipe_format::editorconfig::{EditorConfig, Properties};
use snipe_format::{FormatError, FormatOptions};
use globset::{Glob, GlobSet, GlobSetBuilder};
use rayon::prelude::*;
use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

pub const UNFORMATTED: &str = "format/unformatted";
pub const FAILED: &str = "format/failed";

/// Each folder's `.editorconfig`, read once (`None`: the folder has none).
type EditorConfigs = Arc<Mutex<HashMap<PathBuf, Option<Arc<EditorConfig>>>>>;

/// The `[format]` settings of a project.
#[derive(Clone, Debug)]
pub struct Formatting {
    /// `[format]` over the defaults, before any `.editorconfig`.
    pub options: FormatOptions,
    /// The keys `[format]` sets, which `.editorconfig` does not change.
    set: BTreeSet<String>,
    exclude: GlobSet,
    /// `false` for a project with no folder on disk (the rule tester's).
    read_editorconfig: bool,
    editorconfigs: EditorConfigs,
}

impl Formatting {
    /// From the root config's `[format]` table.
    pub fn from_config(config: &snipe_config::Config) -> Result<Formatting, EngineError> {
        let root = config.files.first();
        let table = root.and_then(|f| f.raw.format.as_ref());
        let err = |m: String, why: &str, after: &str| EngineError::Config(snipe_config::ConfigError::new(root.map(|f| f.path.clone()), m, why, after));
        let options = FormatOptions::from_table(table).map_err(|e| {
            err(
                e,
                "the formatter lays out your files by `[format]`, and an option it cannot read would lay them out in a way you did not choose",
                "the formatter runs with the options you set",
            )
        })?;
        let mut b = GlobSetBuilder::new();
        for g in &options.exclude {
            b.add(Glob::new(g).map_err(|e| {
                err(
                    format!("[format] exclude: invalid glob `{g}`: {e}"),
                    "a glob that does not parse matches no path, so no file would be left out of formatting",
                    "files matching the glob are left unformatted",
                )
            })?);
        }
        let exclude = b.build().map_err(|e| {
            err(
                format!("[format] exclude: {e}"),
                "the globs together could not be compiled into one matcher, so no path could be matched against them",
                "files matching the globs are left unformatted",
            )
        })?;
        Ok(Formatting {
            options,
            set: FormatOptions::set_keys(table),
            exclude,
            read_editorconfig: config.root_dir.is_dir(),
            editorconfigs: EditorConfigs::default(),
        })
    }

    /// The `.editorconfig` of one folder, read and parsed once per run.
    fn editorconfig(&self, dir: &Path) -> Option<Arc<EditorConfig>> {
        let mut cache = self.editorconfigs.lock().unwrap_or_else(|e| e.into_inner());
        cache
            .entry(dir.to_path_buf())
            .or_insert_with(|| std::fs::read_to_string(dir.join(".editorconfig")).ok().map(|t| Arc::new(EditorConfig::parse(&t))))
            .clone()
    }

    /// Sort class lists with the provider's table (SR-FORMATTER decision 9):
    /// whenever there is one, unless `[format.tailwind] sort = false`.
    pub(crate) fn set_class_table(&mut self, table: Option<Arc<crate::providers::ProviderTable>>, warnings: &mut Vec<String>) {
        match (table, self.options.tailwind_sort) {
            (_, Some(false)) => {}
            (Some(t), _) => {
                self.options.class_sort = Some(snipe_format::ClassSort { table: t, lists: self.options.class_lists.clone() });
            }
            (None, Some(true)) => warnings.push("`[format.tailwind] sort = true`, but no provider gave a class table: class lists are not sorted".into()),
            (None, None) => {}
        }
    }

    /// The options for one file (SR-FORMATTER decision 5): `.editorconfig`
    /// as the base layer (the file's folder and each one above it, up to
    /// one with `root = true`), and `[format]` over it.
    pub fn options_for(&self, abs: &Path) -> FormatOptions {
        if !self.read_editorconfig {
            return self.options.clone();
        }
        let mut chain = Vec::new();
        for dir in abs.ancestors().skip(1) {
            if let Some(ec) = self.editorconfig(dir) {
                let root = ec.root;
                chain.push((dir, ec));
                if root {
                    break;
                }
            }
        }
        let mut props = Properties::default();
        for (dir, ec) in chain.iter().rev() {
            if let Ok(rel) = abs.strip_prefix(dir) {
                ec.apply_to(&snipe_core::normalize_path(rel), &mut props);
            }
        }
        if props.is_empty() { self.options.clone() } else { props.apply(&self.options, &self.set) }
    }
}

/// What `snipe format` takes.
#[derive(Clone, Copy, Debug, Default)]
pub struct FormatRunOptions {
    /// `--check` (and `--diff`): compute, write nothing.
    pub check: bool,
}

/// One file `snipe format` changed, or would change.
#[derive(Clone, Debug, Default)]
pub struct FormattedFile {
    pub file: String,
    pub original: String,
    pub formatted: String,
    pub written: bool,
}

/// The outcome of `snipe format`.
#[derive(Clone, Debug, Default)]
pub struct FormatReport {
    /// Files whose layout the formatter changed (or would change), sorted.
    pub files: Vec<FormattedFile>,
    /// Files that could not be formatted or written, as diagnostics; and
    /// the files formatted, skipped and the warnings.
    pub check: CheckReport,
}

impl Project {
    /// Whether this run formats `entry`: `[format] enabled`, not excluded,
    /// and, under `--rule`, only when `format/unformatted` is one of them.
    pub(crate) fn formats(&self, entry: &FileEntry) -> bool {
        self.formatting.options.enabled
            && !self.formatting.exclude.is_match(&entry.rel)
            && self.options.rules.as_ref().is_none_or(|only| only.iter().any(|r| r == UNFORMATTED))
    }

    /// Format one file's text in memory, verified (decision 4); nothing is
    /// written. The text is returned unchanged when the file is excluded.
    pub fn format_source(&self, rel_path: &str, language: snipe_core::Language, source: &str) -> Result<String, FormatError> {
        let entry = FileEntry { abs: self.config.root_dir.join(rel_path), rel: rel_path.to_owned(), language };
        if !self.formats(&entry) {
            return Ok(source.to_owned());
        }
        verified(self, &entry, source)
    }

    /// Format files and folders (the project root when `paths` is empty)
    /// and write the results, or with `check` only report them.
    pub fn format(&mut self, paths: &[PathBuf], options: &FormatRunOptions) -> Result<FormatReport, EngineError> {
        let (files, mut skipped, warnings) = crate::discover::discover(self, paths)?;
        let this = &*self;
        let results: Vec<(Option<FormattedFile>, FileResult)> = self.pool.install(|| files.par_iter().map(|e| format_file(this, e, options)).collect());
        let mut report = FormatReport { check: CheckReport { warnings: self.warnings.clone(), ..Default::default() }, ..Default::default() };
        report.check.warnings.extend(warnings);
        for (file, result) in results {
            report.check.diagnostics.extend(result.diagnostics);
            match result.skipped {
                Some(s) => skipped.push(s),
                None => report.check.files_checked += 1,
            }
            report.files.extend(file);
        }
        report.check.diagnostics.sort_by(|a, b| a.sort_key().cmp(&b.sort_key()));
        skipped.sort();
        report.check.skipped = skipped;
        Ok(report)
    }
}

fn format_file(project: &Project, entry: &FileEntry, options: &FormatRunOptions) -> (Option<FormattedFile>, FileResult) {
    let file = match project.read_entry(entry) {
        Ok(f) => f,
        Err(skip) => return (None, skip),
    };
    if !project.formats(entry) {
        return (None, FileResult::default());
    }
    let formatted = match verified(project, entry, &file.text) {
        Ok(f) => f,
        Err(e) => return (None, FileResult { diagnostics: failed(project, entry, &e).into_iter().collect(), skipped: None }),
    };
    if formatted == file.text {
        return (None, FileResult::default());
    }
    let mut out = FormattedFile { file: entry.rel.clone(), original: file.text.clone(), formatted, written: false };
    let mut diagnostics = Vec::new();
    if !options.check {
        match safe_write(&entry.abs, &file.bytes, &out.formatted, file.bom) {
            Ok(()) => out.written = true,
            Err(why) => {
                let layers = project.config.layers_for(&entry.abs);
                let (id, message) = match why {
                    WriteError::Changed => (
                        "snipe/file-changed-during-run",
                        MessageParts::new(
                            "The file changed on disk during the run",
                            "writing the formatted text over it would have lost that change, so it was not formatted",
                            "Running `snipe format` again formats the file as it is now; nothing was written this time",
                        ),
                    ),
                    WriteError::Failed(e) => (
                        "snipe/write-failed",
                        MessageParts::new(
                            "The formatted file could not be written",
                            format!("the write failed: {e}"),
                            "Once the file can be written, `snipe format` formats it; until then it is unchanged",
                        ),
                    ),
                };
                diagnostics.extend(meta_diagnostic(&entry.rel, &layers, id, message));
            }
        }
    }
    (Some(out), FileResult { diagnostics, skipped: None })
}

/// The rules that fire on `text`, by id.
fn rules_firing(project: &Project, entry: &FileEntry, text: &str) -> BTreeSet<String> {
    lint_text(project, entry, text, &RunMode::check()).diagnostics.into_iter().map(|d| d.rule).collect()
}

/// Format with the engine's own checks, then the lint check of decision 4:
/// no rule fires on the result that did not fire before.
pub(crate) fn verified(project: &Project, entry: &FileEntry, text: &str) -> Result<String, FormatError> {
    let options = project.formatting.options_for(&entry.abs);
    let out = {
        let _timed = project.timings.as_ref().map(|t| t.guard(crate::timings::Phase::Format));
        snipe_format::format(entry.language, &entry.rel, text, &options)?
    };
    if out != text && project.rules.has_rules() {
        let before = rules_firing(project, entry, text);
        let new: Vec<String> = rules_firing(project, entry, &out).difference(&before).cloned().collect();
        if !new.is_empty() {
            return Err(FormatError::Verify(format!("the formatted file makes {} fire", new.join(", "))));
        }
    }
    Ok(out)
}

/// `format/failed`: why the file was left as it was.
pub(crate) fn failed(project: &Project, entry: &FileEntry, e: &FormatError) -> Option<Diagnostic> {
    let layers = project.config.layers_for(&entry.abs);
    let mut d = meta_diagnostic(
        &entry.rel,
        &layers,
        FAILED,
        MessageParts::new(
            "The file could not be formatted",
            format!("{e} ({})", snipe_format::engine(entry.language)),
            "Fixing that lets `snipe format` format the file; until then it is left exactly as it is",
        ),
    )?;
    d.note = Some(
        match e {
            FormatError::Syntax(_) => "format-syntax",
            FormatError::Engine(_) => "format-engine",
            FormatError::Verify(_) => "format-verify-failed",
        }
        .into(),
    );
    Some(d)
}

/// The one edit that turns `text` into `formatted`: the differing middle.
fn middle_edit(text: &str, formatted: &str) -> TextEdit {
    let mut start = text.bytes().zip(formatted.bytes()).take_while(|(a, b)| a == b).count();
    while !text.is_char_boundary(start) || !formatted.is_char_boundary(start) {
        start -= 1;
    }
    let max_suffix = text.len().min(formatted.len()) - start;
    let mut suffix = text.bytes().rev().zip(formatted.bytes().rev()).take(max_suffix).take_while(|(a, b)| a == b).count();
    while !text.is_char_boundary(text.len() - suffix) || !formatted.is_char_boundary(formatted.len() - suffix) {
        suffix -= 1;
    }
    TextEdit::new(start, text.len() - suffix, &formatted[start..formatted.len() - suffix])
}

/// One run of changed lines between a file and its formatted text, with no
/// context lines (SR-LAW-13 decision 5): lines `first..last` (0-based,
/// `last` exclusive) of the file become `new_text`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hunk {
    pub first: usize,
    pub last: usize,
    /// The bytes of those lines in the file.
    pub start: usize,
    pub end: usize,
    pub new_text: String,
}

/// The hunks that turn `text` into `formatted`, in order: contiguous
/// changed lines, two hunks being separated by at least one line that is
/// fine (SR-LAW-13 decision 2).
pub fn hunks(text: &str, formatted: &str) -> Vec<Hunk> {
    use similar::{DiffTag, TextDiff};
    let diff = TextDiff::from_lines(text, formatted);
    let mut starts = vec![0];
    starts.extend(text.match_indices('\n').map(|(i, _)| i + 1));
    let at = |line: usize| starts.get(line).copied().unwrap_or(text.len()).min(text.len());
    let new_lines: Vec<_> = diff.iter_new_slices().collect();
    let mut out: Vec<Hunk> = Vec::new();
    let mut open: Option<(usize, usize, usize, usize)> = None;
    let close = |open: &mut Option<(usize, usize, usize, usize)>, out: &mut Vec<Hunk>| {
        if let Some((o0, o1, n0, n1)) = open.take() {
            out.push(Hunk { first: o0, last: o1, start: at(o0), end: at(o1), new_text: new_lines[n0..n1].concat() });
        }
    };
    for op in diff.ops() {
        if op.tag() == DiffTag::Equal {
            close(&mut open, &mut out);
            continue;
        }
        let (old, new) = (op.old_range(), op.new_range());
        match &mut open {
            Some((_, o1, _, n1)) => {
                *o1 = old.end;
                *n1 = new.end;
            }
            None => open = Some((old.start, old.end, new.start, new.end)),
        }
    }
    close(&mut open, &mut out);
    out
}

/// The span a hunk is flagged on (SR-LAW-13 decision 1): its own lines,
/// without the last line break; for a hunk that only inserts lines, the
/// line they go before (the last line when they go at the end).
fn hunk_span(text: &str, h: &Hunk) -> (usize, usize) {
    let trim = |s: usize, e: usize| {
        let mut e = e;
        while e > s && matches!(text.as_bytes()[e - 1], b'\n' | b'\r') {
            e -= 1;
        }
        e
    };
    if h.first < h.last {
        return (h.start, trim(h.start, h.end).max(h.start));
    }
    if h.start < text.len() {
        let end = text[h.start..].find('\n').map(|i| h.start + i).unwrap_or(text.len());
        return (h.start, trim(h.start, end));
    }
    // The insertion is at the end: flag the last line.
    let body = text.trim_end_matches(['\n', '\r']);
    let start = body.rfind('\n').map(|i| i + 1).unwrap_or(0);
    (start, body.len().max(start))
}

/// The kinds of difference between the lines a hunk replaces and the lines
/// it becomes, for `format/unformatted`'s `why` (SR-LAW-12 decision 8).
fn difference_kinds(old: &str, new: &str) -> String {
    let squash = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
    let strip_ws = |s: &str| s.chars().filter(|c| !c.is_whitespace()).collect::<String>();
    let swap_quotes = |s: &str| s.replace('\'', "\"");
    let mut kinds: Vec<&str> = Vec::new();
    let (ol, nl): (Vec<&str>, Vec<&str>) = (old.lines().collect(), new.lines().collect());
    if old.is_empty() || new.is_empty() {
        let (lines, blank) = if old.is_empty() { (&nl, new.trim().is_empty()) } else { (&ol, old.trim().is_empty()) };
        let n = lines.len();
        let plural = |one: &'static str, many: &'static str| if n == 1 { one } else { many };
        kinds.push(match (old.is_empty(), blank) {
            (true, true) => plural("a blank line is missing", "blank lines are missing"),
            (true, false) => plural("a line is missing", "lines are missing"),
            (false, true) => plural("an extra blank line", "extra blank lines"),
            (false, false) => plural("an extra line", "extra lines"),
        });
    } else if ol.iter().map(|l| l.trim_end()).eq(nl.iter().map(|l| l.trim_end())) && ol != nl {
        kinds.push("trailing whitespace");
    } else if ol.len() == nl.len() && ol.iter().zip(&nl).all(|(a, b)| a.trim_start() == b.trim_start()) {
        kinds.push("indentation");
    } else if strip_ws(old) == strip_ws(new) {
        kinds.push(if ol.len() == nl.len() { "spacing" } else { "line wrapping" });
    } else if swap_quotes(&strip_ws(old)) == swap_quotes(&strip_ws(new)) {
        kinds.push("quote style");
    } else if squash(old) != squash(new) {
        kinds.push("punctuation or layout of the code itself");
    }
    kinds.join(", ")
}

/// `format/unformatted`'s message for one hunk (SR-LAW-12 decision 8).
fn unformatted_parts(text: &str, h: &Hunk, region: bool) -> MessageParts {
    let (a, b) = (h.first + 1, h.last.max(h.first + 1));
    let place = if h.first >= h.last { format!("Line {a} is missing lines the formatter adds") } else if a == b { format!("Line {a} differs from the formatter's output") } else { format!("Lines {a}–{b} differ from the formatter's output") };
    let kinds = difference_kinds(&text[h.start..h.end], &h.new_text);
    let why = if kinds.is_empty() { "the layout here is not what the formatter produces".to_owned() } else { format!("the difference is {kinds}") };
    let after = if region {
        "Formatting this region changes layout only; the code means exactly the same. Format file fixes every region at once"
    } else {
        "Formatting the file changes layout only; the code means exactly the same. This region cannot be fixed alone, so only Format file is offered"
    };
    MessageParts::new(place, why, after)
}

/// How many hunks of a layout-significant file are tried alone before the
/// rest offer only the whole-file fix (SR-LAW-13 decision 6).
const REGION_CHECKS: usize = 16;

/// Whether applying `h` alone could change what the file means or break
/// it: true for the languages whose layout is syntax.
fn layout_is_syntax(language: snipe_core::Language) -> bool {
    use snipe_core::Language::{Markdown, Python, Yaml};
    matches!(language, Python | Yaml | Markdown)
}

/// `check`'s findings for one file (SR-FORMATTER decision 1, SR-LAW-13
/// decision 5): one `format/unformatted` per hunk of the diff against the
/// formatted text, each with the `auto` edit that formats that region, or
/// `format/failed`. A hunk that cannot be applied alone (a layout-significant
/// file where the formatter does not reach the same text from it) carries
/// the whole-file edit instead, so only Format file is offered for it.
pub(crate) fn check_diagnostics(project: &Project, entry: &FileEntry, text: &str) -> Vec<Diagnostic> {
    if !project.formatting.options.check || !project.formats(entry) {
        return Vec::new();
    }
    let formatted = match verified(project, entry, text) {
        Ok(f) => f,
        Err(e) => return failed(project, entry, &e).into_iter().collect(),
    };
    if formatted == text {
        return Vec::new();
    }
    let layers = project.config.layers_for(&entry.abs);
    let options = project.formatting.options_for(&entry.abs);
    let region_ok = |n: usize, h: &Hunk| {
        if layout_is_syntax(entry.language) {
            n < REGION_CHECKS && {
                let alone = format!("{}{}{}", &text[..h.start], h.new_text, &text[h.end..]);
                snipe_format::format(entry.language, &entry.rel, &alone, &options).is_ok_and(|f| f == formatted)
            }
        } else {
            true
        }
    };
    unformatted_diagnostics(&entry.rel, &layers, text, &formatted, region_ok)
}

/// One `format/unformatted` per hunk of `text` against `formatted`.
/// `region_ok(n, hunk)` says whether hunk `n` can be applied alone; if
/// not, its diagnostic carries the whole-file edit.
pub fn unformatted_diagnostics(rel: &str, layers: &[snipe_config::Layer], text: &str, formatted: &str, region_ok: impl Fn(usize, &Hunk) -> bool) -> Vec<Diagnostic> {
    let index = LineIndex::new(text);
    let mut out = Vec::new();
    for (n, h) in hunks(text, formatted).iter().enumerate() {
        let region = region_ok(n, h);
        let parts = unformatted_parts(text, h, region);
        let Some(mut d) = meta_diagnostic(rel, layers, UNFORMATTED, parts) else { return out };
        let (start, end) = hunk_span(text, h);
        d.start_byte = start;
        d.end_byte = end;
        d.start = index.position(start);
        d.end = index.position(end);
        d.edits = if region {
            vec![TextEdit::new(h.start, h.end, &h.new_text)]
        } else {
            // Only the whole file fixes it.
            d.note = Some("format-region-unavailable".into());
            vec![middle_edit(text, formatted)]
        };
        out.push(d);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{Hunk, hunks, middle_edit, unformatted_diagnostics};

    fn apply(text: &str, formatted: &str) -> String {
        let e = middle_edit(text, formatted);
        format!("{}{}{}", &text[..e.start], e.text, &text[e.end..])
    }

    #[test]
    fn the_edit_is_the_differing_middle() {
        for (a, b) in [("a=1\n", "a = 1\n"), ("x\n", "x\n\n"), ("ab", "b"), ("é=1", "é = 1"), ("", "x\n"), ("aaa", "aa")] {
            assert_eq!(apply(a, b), b, "{a:?} -> {b:?}");
        }
        let e = middle_edit("const a=1;\n", "const a = 1;\n");
        assert_eq!((e.start, e.end, e.text.as_str()), (7, 8, " = "));
    }

    #[test]
    fn a_hunk_is_a_run_of_changed_lines_and_a_clean_line_splits_two() {
        let text = "a=1\nok\nok\nb=2\nc=3\nok\n";
        let formatted = "a = 1\nok\nok\nb = 2\nc = 3\nok\n";
        let h = hunks(text, formatted);
        assert_eq!(h.iter().map(|h| (h.first, h.last)).collect::<Vec<_>>(), vec![(0, 1), (3, 5)]);
        assert_eq!(h[1].new_text, "b = 2\nc = 3\n");
        assert_eq!((h[1].start, h[1].end), (10, 18));
        assert!(hunks(formatted, formatted).is_empty());
    }

    #[test]
    fn each_hunk_alone_applies_and_all_of_them_give_the_formatted_text() {
        let text = "a=1\n\n\nb=2\nok\nc=3";
        let formatted = "a = 1\n\nb = 2\nok\nc = 3\n";
        let h: Vec<Hunk> = hunks(text, formatted);
        let mut out = text.to_owned();
        for x in h.iter().rev() {
            out.replace_range(x.start..x.end, &x.new_text);
        }
        assert_eq!(out, formatted);
    }

    #[test]
    fn a_region_is_flagged_on_its_own_lines_only() {
        let text = "const a=1;\nconst ok = 1;\nconst ok2 = 2;\nconst b=2;\n";
        let formatted = "const a = 1;\nconst ok = 1;\nconst ok2 = 2;\nconst b = 2;\n";
        let d = unformatted_diagnostics("a.js", &[], text, formatted, |_, _| true);
        assert_eq!(d.len(), 2);
        assert_eq!((d[0].start.line, d[0].end.line), (1, 1));
        assert_eq!((d[1].start.line, d[1].end.line), (4, 4));
        assert_eq!(d[0].what.as_deref(), Some("Line 1 differs from the formatter's output"));
        assert_eq!(d[0].why.as_deref(), Some("the difference is spacing"));
        assert!(d[0].after_fix.as_deref().unwrap().contains("layout only"));
        // No region is the whole file, and each edit lies inside its own region.
        for x in &d {
            assert!(x.end_byte < text.len() && x.start_byte < x.end_byte);
            assert!(x.edits[0].start >= x.start_byte && x.edits[0].end <= x.end_byte + 1);
        }
    }

    #[test]
    fn lines_the_formatter_adds_flag_the_line_they_go_before() {
        let text = "a;\nb;\n";
        let formatted = "a;\n\nb;\n";
        let d = unformatted_diagnostics("a.js", &[], text, formatted, |_, _| true);
        assert_eq!(d.len(), 1);
        assert_eq!((d[0].start.line, d[0].end.line), (2, 2));
        assert_eq!(d[0].why.as_deref(), Some("the difference is a blank line is missing"));
    }

    #[test]
    fn a_region_that_cannot_be_alone_carries_the_whole_file_edit() {
        let text = "a=1\nok\nb=2\n";
        let formatted = "a = 1\nok\nb = 2\n";
        let d = unformatted_diagnostics("a.py", &[], text, formatted, |n, _| n == 0);
        assert_eq!(d[0].note, None);
        assert_eq!(d[1].note.as_deref(), Some("format-region-unavailable"));
        // The whole-file edit: everything from the first difference to the last.
        assert_eq!((d[1].edits[0].start, d[1].edits[0].end), (1, 9));
    }
}
