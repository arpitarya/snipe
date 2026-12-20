//! The engine's own diagnostics (SR-RULE-PACKS decision 1). They are not
//! rule files, but every one still carries its fix class and steps (L4).

use snipe_core::{FixClass, FixException, Severity};

pub struct EngineRule {
    pub id: &'static str,
    pub title: &'static str,
    pub severity: Severity,
    pub fix: FixClass,
    pub steps: &'static [&'static str],
}

pub const ENGINE_RULES: &[EngineRule] = &[
    EngineRule {
        id: "snipe/no-rules",
        title: "No rule pack and no local rule is configured",
        severity: Severity::Info,
        fix: FixClass::Manual,
        steps: &["Run `snipe init` to install the rule packs for the languages in this repo, or add a rule under `.snipe/rules/`."],
    },
    EngineRule {
        id: "snipe/preview-off",
        title: "Rules your config turns on are preview and were skipped",
        severity: Severity::Info,
        fix: FixClass::Manual,
        steps: &["Add `preview = true` to `snipe.toml` (top level) to run the preview rules your presets and `[rules]` turn on, or turn those rules off."],
    },
    EngineRule {
        id: "snipe/not-utf8",
        title: "File is not valid UTF-8 and was skipped",
        severity: Severity::Info,
        fix: FixClass::Manual,
        steps: &["Re-encode the file as UTF-8, or exclude it in `snipe.toml`."],
    },
    EngineRule {
        id: "snipe/file-too-large",
        title: "File is larger than `[files] max_file_size` and was skipped",
        severity: Severity::Info,
        fix: FixClass::Manual,
        steps: &["Exclude the file, or raise `[files] max_file_size` in `snipe.toml`."],
    },
    EngineRule {
        id: "snipe/generated",
        title: "File is marked generated and was skipped",
        severity: Severity::Info,
        fix: FixClass::Manual,
        steps: &["Fix the generator instead, or set `[files] lint_generated = true`."],
    },
    EngineRule {
        id: "snipe/internal-error",
        title: "A rule failed on this file",
        severity: Severity::Error,
        fix: FixClass::Manual,
        steps: &["Report the rule and file to the rule's maintainer; the rest of the run is unaffected."],
    },
    EngineRule {
        id: "format/unformatted",
        title: "File is not formatted",
        severity: Severity::Warn,
        fix: FixClass::Auto,
        steps: &["Run `snipe format` (or `snipe fix`) on the file."],
    },
    EngineRule {
        id: "format/failed",
        title: "The formatter left the file as it was",
        severity: Severity::Info,
        fix: FixClass::Manual,
        steps: &[
            "If the file does not parse, correct the syntax error and run `snipe format` again.",
            "Otherwise the formatted text failed verification; add the file to `[format] exclude` and report it with the file attached.",
        ],
    },
    EngineRule {
        id: "snipe/file-changed-during-run",
        title: "File changed on disk during the run, so the fix was not written",
        severity: Severity::Warn,
        fix: FixClass::Manual,
        steps: &["Run `snipe fix` again once the file is no longer being edited."],
    },
    EngineRule {
        id: "snipe/write-failed",
        title: "The fixed file could not be written, so it is unchanged",
        severity: Severity::Error,
        fix: FixClass::Manual,
        steps: &["Make the file writable (its permissions, a read-only disk, a full disk), then run `snipe fix` again."],
    },
    EngineRule {
        id: "snipe/suppression-needs-reason",
        title: "A `snipe-ignore` comment has no reason",
        severity: Severity::Error,
        fix: FixClass::Manual,
        steps: &["Write the reason after a colon: `snipe-ignore <rule>: <reason>`."],
    },
    EngineRule {
        id: "snipe/unused-suppression",
        title: "A `snipe-ignore` comment suppresses nothing",
        severity: Severity::Info,
        fix: FixClass::Auto,
        steps: &[],
    },
    EngineRule {
        id: "graph/no-deprecated-usage",
        title: "A deprecated symbol is used",
        severity: Severity::Error,
        fix: FixClass::Manual,
        steps: &[
            "Replace the use with the replacement `.snipe/deprecations.toml` names (or the deprecation marker's message gives).",
            "An existing use may stay until its deadline only through `.snipe/baseline/graph--no-deprecated-usage.toml`, which a person adds with `snipe baseline add`.",
        ],
    },
    EngineRule {
        id: "snipe/stale-baseline",
        title: "A baseline entry allows more findings than its file has",
        severity: Severity::Error,
        fix: FixClass::Manual,
        steps: &["Run `snipe baseline prune` (or `snipe fix`, which prunes too) to lower the entry; lowering is always safe."],
    },
    EngineRule {
        id: "snipe/expiring-exception",
        title: "An exception (a baseline entry, a deprecation, a `snipe-ignore`) expires within its warning window",
        severity: Severity::Warn,
        fix: FixClass::Manual,
        steps: &[
            "Fix the findings the exception covers before its `expires` date: on that day they are reported again and the exception is an error.",
            "To keep it longer, a person moves `expires` later with `snipe baseline add --expires …` (a baseline entry) or edits the comment; `snipe baseline check` flags an extended deadline for review.",
        ],
    },
    EngineRule {
        id: "snipe/expired-exception",
        title: "An exception reached its `expires` date and no longer covers anything",
        severity: Severity::Error,
        fix: FixClass::Manual,
        steps: &[
            "Fix the findings it covered; they are reported again at their rule's own severity.",
            "Then remove the exception: `snipe baseline prune` (or `snipe fix`) lowers a baseline entry, and the `snipe-ignore` comment is deleted by hand.",
        ],
    },
    EngineRule {
        id: "snipe/exception-without-expiry",
        title: "An exception has no `expires` date while `[exceptions] require_expiry` is on",
        severity: Severity::Error,
        fix: FixClass::Manual,
        steps: &["Add `expires = \"YYYY-MM-DD\"` (the first day it no longer holds): `snipe baseline add --expires …` rewrites a baseline entry; a `snipe-ignore` takes `expires=YYYY-MM-DD` before its colon."],
    },
    EngineRule {
        id: "snipe/exception-author",
        title: "An exception's `added_by` is not an email address, or not the git author of the change",
        severity: Severity::Error,
        fix: FixClass::Manual,
        steps: &["Set `added_by` (`by=` in a `snipe-ignore`) to your own git email, `git config user.email`; `snipe baseline add` writes it for you."],
    },
    EngineRule {
        id: "snipe/unknown-suppression",
        title: "A `snipe-ignore` comment names a rule that does not exist",
        severity: Severity::Error,
        fix: FixClass::Manual,
        steps: &["Correct the rule id, or remove the comment."],
    },
    EngineRule {
        id: "graph/untested-function",
        title: "A new or edited function is reached by no test file",
        severity: Severity::Error,
        fix: FixClass::Manual,
        steps: &[
            "Write a unit test that imports the function (or its module, for a function the module does not export) and calls it: a test needs judgment, so snipe does not write one.",
            "If the function should never need its own test (a thin wrapper, generated code), exempt it in `.snipeignore` — `<path>#<name> graph/untested-function forever: <reason>`; to defer the test, give the line `expires=YYYY-MM-DD` and `on_touch=…` and a reason.",
        ],
    },
    EngineRule {
        id: "graph/function-coverage",
        title: "A new or edited function's line coverage is under `[coverage] min`",
        severity: Severity::Error,
        fix: FixClass::Manual,
        steps: &[
            "Add test cases that run the lines the coverage report shows as missed, regenerate the lcov report in the same job, and run `snipe check --coverage <report>` again: a test needs judgment, so snipe does not write one.",
            "If the function cannot reasonably be covered, exempt it in `.snipeignore` — `<path>#<name> graph/function-coverage` with `expires=` or `forever`, `on_touch=` and a reason.",
        ],
    },
    EngineRule {
        id: "snipe/stale-coverage",
        title: "The coverage report does not match this file, so its coverage is not judged",
        severity: Severity::Warn,
        fix: FixClass::Manual,
        steps: &["Regenerate the lcov report from the code being checked — in the same CI job, after the tests and before `snipe check` — and pass it with `--coverage` or `[coverage] report`."],
    },
    EngineRule {
        id: "snipe/stale-ignore",
        title: "A `.snipeignore` line matches no file or function",
        severity: Severity::Warn,
        fix: FixClass::Auto,
        steps: &[],
    },
    EngineRule {
        id: "snipe/incomplete-ignore",
        title: "A `.snipeignore` line is missing a field or contradicts itself, so it exempts nothing",
        severity: Severity::Error,
        fix: FixClass::Manual,
        steps: &[
            "Give the line what the message names: the rules it exempts after the target, each a rule this project has or a namespace (`js/*`); a reason after a colon (always, with `expires=` or `forever`); `expires=YYYY-MM-DD` or `forever` (`[snipeignore] require_expiry`); and `on_touch=error|warn|keep` unless it is `forever` (`[snipeignore] require_on_touch`).",
            "`forever` takes no `expires=`, `warn_days=` or `on_touch=`; a glob takes no `on_touch_scope=function`; no line exempts a `snipe/` rule.",
        ],
    },
    EngineRule {
        id: "snipe/off-without-reason",
        title: "A rule is turned `\"off\"` in the config without a `reason` while `[rules] require_reason` is on",
        severity: Severity::Error,
        fix: FixClass::Manual,
        steps: &["Write the entry as a table with a reason: `\"py/no-print\" = { severity = \"off\", reason = \"CLI tool: print is the output\" }` (SR-CONFIG decision 11c)."],
    },
    EngineRule {
        id: "git/commit-message",
        title: "A commit message does not follow `[commits]` (Conventional Commits by default)",
        severity: Severity::Error,
        fix: FixClass::Manual,
        steps: &[
            "Reword the message to the form the finding shows: `git commit --amend` for the last commit, `git rebase -i <base>` and `reword` for an earlier one; a message is never rewritten for you.",
            "If the convention is wrong for this repository, change `[commits]` in `snipe.toml` (`preset`, `types`, `scopes`, `subject_max`, `subject_case`, `ticket`, `skip`).",
        ],
    },
    EngineRule {
        id: "git/branch-name",
        title: "The branch name does not follow `[branches]`",
        severity: Severity::Error,
        fix: FixClass::Manual,
        steps: &[
            "Rename the branch (`git branch -m <new-name>`), push it under the new name and open the pull request from it; the finding shows a name that passes.",
            "Or change `[branches] pattern` or `max_length`, or add the branch to `[branches] protected`.",
        ],
    },
    EngineRule {
        id: "git/pr-size",
        title: "The pull request changes more lines than `[pr] max_lines`",
        severity: Severity::Warn,
        fix: FixClass::Manual,
        steps: &[
            "Split the change into pull requests that each stand alone — the refactor first, then the feature that uses it.",
            "Lockfiles and generated files are not counted: add other generated paths to `[pr] exclude`, or raise `[pr] max_lines`.",
        ],
    },
    EngineRule {
        id: "git/pr-description",
        title: "The pull request's title or description does not follow `[pr]`",
        severity: Severity::Error,
        fix: FixClass::Manual,
        steps: &[
            "Edit the pull request as the finding says: a title that matches `[pr] title_pattern`, a ticket in the title or description, each section of `[pr] template_sections` filled in.",
            "Then run the CI job again: the description is read from what the CI hands the job, never fetched.",
        ],
    },
];

/// The opt-in preset that turns on the test rules of new code (W-71):
/// `extends = ["snipe:tests"]`. It is the engine's, not a pack's, so it
/// has no namespace and no rule pack resolves it.
pub const TESTS_PRESET: &str = "snipe:tests";

/// The engine rules `snipe:tests` turns on.
pub const TEST_RULES: &[&str] = &["graph/untested-function", "graph/function-coverage"];

pub fn engine_rule(id: &str) -> Option<&'static EngineRule> {
    ENGINE_RULES.iter().find(|r| r.id == id)
}

/// Each `manual` engine rule's named exception (SR-LAW-4 decision 15), kept
/// beside `ENGINE_RULES` so a rule added there without one fails the test
/// below rather than another item's build.
pub fn engine_fix_exception(id: &str) -> Option<FixException> {
    use FixException::*;
    Some(match id {
        // The run, not the code: what to configure, re-encode or rerun is
        // the project's choice.
        "snipe/no-rules" | "snipe/preview-off" | "snipe/not-utf8" | "snipe/file-too-large" | "snipe/file-changed-during-run" | "snipe/write-failed" => Value,
        "format/failed" | "graph/no-deprecated-usage" | "snipe/stale-baseline" | "snipe/unknown-suppression" => Value,
        "snipe/expiring-exception" | "snipe/expired-exception" | "snipe/exception-without-expiry" | "snipe/exception-author" => Value,
        "snipe/incomplete-ignore" | "git/branch-name" => Value,
        // The fix is somewhere else: the generator, the rule, the CI job,
        // a second pull request.
        "snipe/generated" | "snipe/internal-error" | "snipe/stale-coverage" | "git/pr-size" => Restructure,
        // Missing human-authored content: a reason, a test, a message.
        "snipe/suppression-needs-reason" | "snipe/off-without-reason" | "graph/untested-function" | "graph/function-coverage" => Authored,
        "git/commit-message" | "git/pr-description" => Authored,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// SR-LAW-4 decision 15: every `manual` engine rule names its exception.
    #[test]
    fn every_manual_engine_rule_has_an_exception() {
        let missing: Vec<&str> =
            ENGINE_RULES.iter().filter(|r| r.fix == FixClass::Manual && engine_fix_exception(r.id).is_none()).map(|r| r.id).collect();
        assert!(missing.is_empty(), "add these to `engine_fix_exception`: {missing:?}");
    }
}
