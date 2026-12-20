//! The law checks W-02 owes (DoD 7): the L3 fixture matrix and isolation
//! diff, the L4 loader and fix-field checks, and the L5 determinism,
//! parity and no-model checks — run through the real `snipe` binary.

use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const LANGUAGES: &[&str] = &["javascript", "typescript", "python", "json", "yaml", "toml", "markdown", "css", "scss", "html"];

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(2).unwrap().to_path_buf()
}

fn fixtures() -> PathBuf {
    repo_root().join("fixtures/l3")
}

fn copy_dir(from: &Path, to: &Path) {
    for e in fs::read_dir(from).unwrap().flatten() {
        let dest = to.join(e.file_name());
        if e.path().is_dir() {
            fs::create_dir_all(&dest).unwrap();
            copy_dir(&e.path(), &dest);
        } else {
            fs::copy(e.path(), dest).unwrap();
        }
    }
}

fn temp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("snipe-laws-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    fs::canonicalize(d).unwrap()
}

/// A repo of the fixture rules plus the files of `languages`.
fn build_repo(name: &str, languages: &[&str]) -> PathBuf {
    let d = temp(name);
    fs::create_dir_all(d.join(".snipe/rules")).unwrap();
    copy_dir(&fixtures().join("rules"), &d.join(".snipe/rules"));
    for l in languages {
        copy_dir(&fixtures().join(l), &d);
    }
    d
}

fn snipe(cwd: &Path, args: &[&str]) -> (i32, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_snipe"))
        .args(args)
        .current_dir(cwd)
        .env_remove("SNIPE_CACHE_DIR")
        .env_remove("VIRTUAL_ENV")
        .env_remove("SNIPE_SITE_PACKAGES")
        .output()
        .unwrap();
    (out.status.code().unwrap_or(-1), String::from_utf8(out.stdout).unwrap(), String::from_utf8(out.stderr).unwrap())
}

fn check_json(cwd: &Path, extra: &[&str]) -> Value {
    let mut args = vec!["check", "--format", "json", "--no-cache"];
    args.extend_from_slice(extra);
    let (_, out, err) = snipe(cwd, &args);
    serde_json::from_str(&out).unwrap_or_else(|e| panic!("{e}: {out}\n{err}"))
}

/// Diagnostics per file, for the isolation diff.
fn by_file(v: &Value) -> BTreeMap<String, Vec<Value>> {
    let mut out: BTreeMap<String, Vec<Value>> = BTreeMap::new();
    for d in v["diagnostics"].as_array().unwrap() {
        out.entry(d["file"].as_str().unwrap().to_owned()).or_default().push(d.clone());
    }
    out
}

fn files_under(root: &Path, rel_root: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut out = BTreeMap::new();
    for e in fs::read_dir(root).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            if p.file_name().is_some_and(|n| n == ".snipe") {
                continue;
            }
            out.extend(files_under(&p, rel_root));
        } else {
            out.insert(p.strip_prefix(rel_root).unwrap().to_string_lossy().replace('\\', "/"), fs::read(&p).unwrap());
        }
    }
    out
}

#[test]
fn l3_each_language_alone_and_together() {
    let combined = build_repo("combined", LANGUAGES);
    let together = check_json(&combined, &[]);
    let all = by_file(&together);
    // Together: one invocation, one report, one exit code (L3 decision 3).
    let rules: std::collections::BTreeSet<&str> = together["diagnostics"].as_array().unwrap().iter().map(|d| d["rule"].as_str().unwrap()).collect();
    assert_eq!(rules.len(), 10, "every language's rule fires in the combined repo: {rules:?}");
    for lang in LANGUAGES {
        let single = build_repo(lang, &[lang]);
        let v = check_json(&single, &[]);
        let alone = by_file(&v);
        // Equal capability (L3 decision 6): every language's rule runs.
        assert!(!alone.is_empty(), "{lang}: no diagnostics in its own repo: {v}");
        // Isolation (L3 decision 5): each file's diagnostics are the same
        // alone and in the combined repo.
        for (file, diags) in &alone {
            assert_eq!(Some(diags), all.get(file), "{lang}: {file} differs alone and together");
        }
        // `test` works in every single-language repo.
        let (code, out, err) = snipe(&single, &["test"]);
        assert_eq!(code, 0, "{lang}: snipe test\n{out}{err}");
        // `fix` writes the same bytes alone and together.
        let (code, _, err) = snipe(&single, &["fix", "--no-cache"]);
        assert!(code == 0 || code == 1, "{lang}: fix exited {code}: {err}");
        let _ = fs::remove_dir_all(&single);
    }
    let (code, _, err) = snipe(&combined, &["fix", "--no-cache"]);
    assert!(code == 0 || code == 1, "combined fix exited {code}: {err}");
    let fixed_together = files_under(&combined, &combined);
    for lang in LANGUAGES {
        let single = build_repo(&format!("{lang}-fix"), &[lang]);
        snipe(&single, &["fix", "--no-cache"]);
        for (file, bytes) in files_under(&single, &single) {
            assert_eq!(Some(&bytes), fixed_together.get(&file), "{lang}: {file} fixes differently alone and together");
        }
        let _ = fs::remove_dir_all(&single);
    }
    let _ = fs::remove_dir_all(&combined);
}

#[test]
fn l3_a_language_switched_off_costs_nothing() {
    let repo = build_repo("lang-off", LANGUAGES);
    let v = check_json(&repo, &["--lang", "python"]);
    let files: Vec<&str> = v["diagnostics"].as_array().unwrap().iter().map(|d| d["file"].as_str().unwrap()).collect();
    assert_eq!(files, ["pkg/mod.py"]);
    assert_eq!(v["summary"]["files_checked"], 1);
    let _ = fs::remove_dir_all(&repo);
}

#[test]
fn l4_every_diagnostic_carries_its_fix() {
    let repo = build_repo("l4-fields", LANGUAGES);
    let v = check_json(&repo, &[]);
    let diags = v["diagnostics"].as_array().unwrap();
    assert!(!diags.is_empty());
    for d in diags {
        let class = d["fix"]["class"].as_str().unwrap();
        let edits = d["fix"]["edits"].as_array().unwrap();
        let steps = d["fix"]["steps"].as_array().unwrap();
        for field in ["rule", "file", "message"] {
            assert!(d[field].is_string(), "{d}");
        }
        assert!(d["range"]["start"]["line"].is_u64(), "{d}");
        match class {
            "auto" => assert!(!edits.is_empty(), "an auto diagnostic without edits: {d}"),
            // One diff, or labelled choices (SR-LAW-4 decision 4).
            "suggest" => assert!(!edits.is_empty() || d["fix"]["choices"].as_array().is_some_and(|c| !c.is_empty()), "a suggest diagnostic without edits: {d}"),
            // Steps and the named exception (decisions 5 and 8).
            "manual" => {
                assert!(!steps.is_empty(), "a manual diagnostic without steps: {d}");
                assert!(["value", "restructure", "authored", "security"].contains(&d["fix"]["exception"].as_str().unwrap_or_default()), "a manual diagnostic without its exception: {d}");
            }
            other => panic!("unknown fix class {other}"),
        }
    }
    let _ = fs::remove_dir_all(&repo);
}

#[test]
fn l4_the_loader_refuses_a_rule_without_a_fix() {
    let repo = temp("l4-loader");
    let rule = fs::read_to_string(fixtures().join("rules/fixture/js-eqeqeq.md")).unwrap().replace("fix: auto\n", "");
    fs::create_dir_all(repo.join(".snipe/rules/fixture")).unwrap();
    fs::write(repo.join(".snipe/rules/fixture/js-eqeqeq.md"), rule).unwrap();
    fs::write(repo.join("a.js"), "a == b;\n").unwrap();
    let (code, _, err) = snipe(&repo, &["check"]);
    assert_eq!(code, 2);
    assert!(err.contains("`fix:` is required"), "{err}");
    let (code, _, err) = snipe(&repo, &["rules", "lint"]);
    assert_eq!(code, 1, "{err}");
    let _ = fs::remove_dir_all(&repo);
}

#[test]
fn l4_the_loader_refuses_a_manual_rule_without_an_exception() {
    let repo = temp("l4-exception");
    let rule = fs::read_to_string(fixtures().join("rules/fixture/py-no-print.md")).unwrap().replace("fix_exception: value\n", "");
    fs::create_dir_all(repo.join(".snipe/rules/fixture")).unwrap();
    fs::write(repo.join(".snipe/rules/fixture/py-no-print.md"), rule).unwrap();
    fs::write(repo.join("a.py"), "print(1)\n").unwrap();
    let (code, _, err) = snipe(&repo, &["check"]);
    assert_eq!(code, 2);
    assert!(err.contains("needs `fix_exception:`"), "{err}");
    let _ = fs::remove_dir_all(&repo);
}

/// SR-LAW-4 decisions 5 and 7: `--fix-stats --check` passes on every
/// first-party pack, and counts each `manual` rule under its exception or as
/// pending. No count limits a pack's `manual` rules (decision 6, retired).
#[test]
fn l4_fix_stats_counts_every_pack() {
    let root = repo_root();
    let (code, out, err) = snipe(&root, &["rules", "--fix-stats", "--packs", "packs", "--check"]);
    assert_eq!(code, 0, "{out}{err}");
    let (_, json, _) = snipe(&root, &["rules", "--fix-stats", "--packs", "packs", "--format", "json"]);
    let v: Value = serde_json::from_str(&json).unwrap();
    let packs = v["packs"].as_array().unwrap();
    assert_eq!(packs.len(), fs::read_dir(root.join("packs")).unwrap().flatten().filter(|e| e.path().is_dir()).count());
    for p in packs {
        let manual = p["manual"].as_u64().unwrap();
        let named: u64 = p["exceptions"].as_object().unwrap().values().map(|n| n.as_u64().unwrap()).sum();
        assert_eq!(manual, named + p["pending"].as_u64().unwrap(), "{p}");
    }
}

#[test]
fn l5_same_output_from_any_folder_and_thread_count() {
    let repo = build_repo("l5", LANGUAGES);
    let a = check_json(&repo, &["--threads", "1"]);
    let b = check_json(&repo.join("src"), &["--threads", "8", repo.to_str().unwrap()]);
    assert_eq!(a, b);
    let (_, text_a, _) = snipe(&repo, &["check", "--no-cache"]);
    let (_, text_b, _) = snipe(&repo, &["check", "--no-cache"]);
    assert_eq!(text_a, text_b);
    let _ = fs::remove_dir_all(&repo);
}

#[test]
fn l5_cli_and_library_agree() {
    let repo = build_repo("parity", LANGUAGES);
    let cli = check_json(&repo, &[]);
    let mut project = snipe_engine::Project::load(&repo, snipe_engine::EngineOptions { no_cache: true, ..Default::default() }).unwrap();
    let lib = snipe_report::check_json(&project.check(&[]).unwrap());
    assert_eq!(cli, lib);
    let _ = fs::remove_dir_all(&repo);
}

#[test]
fn l5_no_model_in_the_dependency_graph() {
    let lock = fs::read_to_string(repo_root().join("Cargo.lock")).unwrap();
    let banned = ["openai", "anthropic", "llm", "langchain", "ollama", "tokenizers", "candle", "onnx", "tch", "async-openai", "llama"];
    for line in lock.lines().filter(|l| l.starts_with("name = ")) {
        let name = line.trim_start_matches("name = ").trim_matches('"');
        assert!(!banned.iter().any(|b| name == *b || name.starts_with(&format!("{b}-")) || name.ends_with(&format!("-{b}"))), "model dependency `{name}` (L5)");
    }
}

/// One unformatted file per L3 language, for the L7 check.
const MESSY: &[(&str, &str, &str)] = &[
    ("javascript", "m.js", "const a = {b:1}\n"),
    ("typescript", "m.ts", "let a:number=1\n"),
    ("python", "m.py", "x = {  'a':1 }\n"),
    ("json", "m.json", "{\"a\":1}\n"),
    ("yaml", "m.yaml", "a:   1\n"),
    ("toml", "m.toml", "a=1\n"),
    ("markdown", "m.md", "# T\n* a\n"),
    ("css", "m.css", "a{color:red}\n"),
    ("scss", "m.scss", "$a:1px;a{b:{c:$a}}\n"),
    ("html", "m.html", "<div><p>x</p>\n\n\n</div>\n"),
];

/// SR-LAW-7 §How L7 is enforced: over the L3 fixture matrix, every
/// language has a lint rule and a formatter that round-trips its fixtures.
#[test]
fn l7_every_language_has_a_lint_rule_and_a_formatter_that_round_trips_its_fixtures() {
    assert_eq!(MESSY.len(), LANGUAGES.len());
    for lang in LANGUAGES {
        let repo = build_repo(&format!("l7-{lang}"), &[lang]);
        // A lint rule: the language's fixture rule fires on its files.
        let v = check_json(&repo, &[]);
        let rules: Vec<&str> = v["diagnostics"].as_array().unwrap().iter().map(|d| d["rule"].as_str().unwrap()).collect();
        assert!(rules.iter().any(|r| r.starts_with("fixture/")), "{lang}: no lint rule fires: {rules:?}");
        // A formatter that round-trips the fixtures: they are formatted,
        // and formatting them changes no byte.
        assert!(!rules.iter().any(|r| r.starts_with("format/")), "{lang}: the fixtures are not formatted: {v}");
        let before = files_under(&repo, &repo);
        let (code, out, err) = snipe(&repo, &["format", "--check", "--no-cache"]);
        assert_eq!(code, 0, "{lang}: format --check\n{out}{err}");
        let (code, out, err) = snipe(&repo, &["format", "--no-cache"]);
        assert_eq!(code, 0, "{lang}: format\n{out}{err}");
        assert_eq!(files_under(&repo, &repo), before, "{lang}: formatting the fixtures changed them");
        // And it formats: an unformatted file is reported, rewritten, then clean.
        let (_, file, text) = MESSY.iter().find(|(l, _, _)| l == lang).unwrap();
        fs::write(repo.join(file), text).unwrap();
        let (code, out, _) = snipe(&repo, &["format", "--check", "--no-cache"]);
        assert_eq!((code, out.trim()), (1, format!("would format {file}").as_str()), "{lang}");
        let v = check_json(&repo, &[]);
        assert!(v["diagnostics"].as_array().unwrap().iter().any(|d| d["rule"] == "format/unformatted" && d["file"] == *file), "{lang}: check misses {file}");
        let (code, _, err) = snipe(&repo, &["format", "--no-cache"]);
        assert_eq!(code, 0, "{lang}: {err}");
        assert_ne!(fs::read_to_string(repo.join(file)).unwrap(), *text, "{lang}: {file} was not formatted");
        let (code, out, err) = snipe(&repo, &["format", "--check", "--no-cache"]);
        assert_eq!(code, 0, "{lang}: not idempotent\n{out}{err}");
        let _ = fs::remove_dir_all(&repo);
    }
}

/// SR-FORMATTER decision 4: a file the formatter cannot handle is reported
/// and left as it was.
#[test]
fn l7_a_format_that_fails_is_reported_and_the_file_kept() {
    let repo = temp("l7-fail");
    fs::write(repo.join("bad.js"), "const = ;\n").unwrap();
    let (code, out, _) = snipe(&repo, &["format", "--no-cache"]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("format/failed"), "{out}");
    assert_eq!(fs::read_to_string(repo.join("bad.js")).unwrap(), "const = ;\n");
    let _ = fs::remove_dir_all(&repo);
}

/// A fixture rule whose `message:` is the three parts of SR-LAW-12.
const THREE_PART: &str = r#"---
id: fixture/js-eqeqeq
title: L12 fixture rule
languages: [javascript]
fix: auto
stability: stable
---

A fixture rule for L12.

**Why:** `==` coerces its operands.

```snipe
match:
  pattern: $A == $B
message:
  what: "`$A == $B` compares with coercion"
  why: "`==` converts both sides before it compares them, so `0 == ''` is true"
  after_fix: "`===` compares without converting; a comparison of two values of one type behaves the same"
fix: "$A === $B"
```

## Examples

### JavaScript

#### Don't

```js
a == b;
```

#### Do

```js
a === b;
```
"#;

/// SR-LAW-12 decisions 1 and 5: a rule's message is three parts, and every
/// output carries them: `message` is the joined line, `what`, `why` and
/// `after_fix` are fields beside it.
#[test]
fn l12_the_three_parts_reach_every_output() {
    let repo = temp("l12-outputs");
    fs::create_dir_all(repo.join(".snipe/rules/fixture")).unwrap();
    fs::write(repo.join(".snipe/rules/fixture/js-eqeqeq.md"), THREE_PART).unwrap();
    fs::write(repo.join("a.js"), "a == b;\n").unwrap();
    let v = check_json(&repo, &[]);
    let d = &v["diagnostics"][0];
    assert_eq!(d["what"], "`a == b` compares with coercion", "{v:#}");
    assert!(d["why"].as_str().unwrap().contains("converts both sides"), "{d:#}");
    assert!(d["after_fix"].as_str().unwrap().starts_with("`===` compares without converting"), "{d:#}");
    assert_eq!(
        d["message"],
        "`a == b` compares with coercion — `==` converts both sides before it compares them, so `0 == ''` is true. Fixing: `===` compares without converting; a comparison of two values of one type behaves the same.",
        "the joined line"
    );
    let (_, sarif, _) = snipe(&repo, &["check", "--format", "sarif", "--no-cache"]);
    let sarif: Value = serde_json::from_str(&sarif).unwrap();
    let props = &sarif["runs"][0]["results"][0]["properties"];
    assert_eq!(props["what"], d["what"], "{sarif:#}");
    assert_eq!(props["afterFix"], d["after_fix"], "{sarif:#}");
    let (_, text, _) = snipe(&repo, &["check", "--no-cache"]);
    assert!(text.contains("compares with coercion — `==` converts both sides") && text.contains("Fixing: `===`"), "{text}");
    let _ = fs::remove_dir_all(&repo);
}

/// SR-LAW-12 decision 1: a rule missing a part does not load.
#[test]
fn l12_the_loader_refuses_a_message_missing_a_part() {
    let repo = temp("l12-loader");
    let rule = THREE_PART.replace("  after_fix: \"`===` compares without converting; a comparison of two values of one type behaves the same\"\n", "");
    fs::create_dir_all(repo.join(".snipe/rules/fixture")).unwrap();
    fs::write(repo.join(".snipe/rules/fixture/js-eqeqeq.md"), rule).unwrap();
    fs::write(repo.join("a.js"), "a == b;\n").unwrap();
    let (code, _, err) = snipe(&repo, &["check"]);
    assert_eq!(code, 2);
    assert!(err.contains("`message:` is missing `after_fix`"), "{err}");
    let empty = THREE_PART.replace("why: \"`==` converts both sides before it compares them, so `0 == ''` is true\"", "why: \"\"");
    fs::write(repo.join(".snipe/rules/fixture/js-eqeqeq.md"), empty).unwrap();
    let (code, _, err) = snipe(&repo, &["check"]);
    assert_eq!(code, 2);
    assert!(err.contains("`why` is empty"), "{err}");
    let _ = fs::remove_dir_all(&repo);
}

/// SR-LAW-12 decision 9: the engine's own errors — a config it cannot read,
/// a rule it cannot load, a command used wrongly — say what failed, why and
/// what happens once it is fixed, in the joined line `<what> — <why>. Fixing:
/// <after>.`
#[test]
fn l12_the_engines_own_errors_have_three_parts() {
    let repo = temp("l12-errors");
    let three = |err: &str, what: &str| {
        let line = err.lines().find(|l| l.contains(what)).unwrap_or_else(|| panic!("no `{what}` in {err}"));
        assert!(line.contains(" — ") && line.contains(". Fixing: "), "not three parts: {line}");
    };
    fs::write(repo.join("a.js"), "a;\n").unwrap();
    // A config key it does not know.
    fs::write(repo.join("snipe.toml"), "extend = []\n").unwrap();
    let (code, _, err) = snipe(&repo, &["check"]);
    assert_eq!(code, 2, "{err}");
    three(&err, "unknown key `extend`");
    // A config value out of its set.
    fs::write(repo.join("snipe.toml"), "[rules]\n\"js/x\" = \"loud\"\n").unwrap();
    let (code, _, err) = snipe(&repo, &["check"]);
    assert_eq!(code, 2, "{err}");
    three(&err, "invalid severity `loud`");
    // A rule it cannot load.
    fs::remove_file(repo.join("snipe.toml")).unwrap();
    fs::create_dir_all(repo.join(".snipe/rules/fixture")).unwrap();
    fs::write(repo.join(".snipe/rules/fixture/bad.md"), "no frontmatter\n").unwrap();
    let (code, _, err) = snipe(&repo, &["check"]);
    assert_eq!(code, 2, "{err}");
    three(&err, "a rule file starts with `---` frontmatter");
    fs::remove_dir_all(repo.join(".snipe")).unwrap();
    // A command used wrongly, by the engine and by the CLI.
    let (code, _, err) = snipe(&repo, &["check", "--rule", "nope/none"]);
    assert_eq!(code, 2, "{err}");
    three(&err, "unknown rule `nope/none`");
    let (code, _, err) = snipe(&repo, &["check", "--format", "xml"]);
    assert_eq!(code, 2, "{err}");
    three(&err, "unknown --format `xml`");
    let (code, _, err) = snipe(&repo, &["tree", "-e", "a;"]);
    assert_eq!(code, 2, "{err}");
    three(&err, "`-e` needs `--lang`");
    let _ = fs::remove_dir_all(&repo);
}

/// SR-LAW-12 decision 6: `snipe test` fails a `why` that only repeats the
/// rule's title.
#[test]
fn l12_snipe_test_fails_a_why_that_repeats_the_title() {
    let repo = temp("l12-test");
    fs::create_dir_all(repo.join(".snipe/rules/fixture")).unwrap();
    fs::write(repo.join(".snipe/rules/fixture/js-eqeqeq.md"), THREE_PART).unwrap();
    let (code, out, err) = snipe(&repo, &["test", ".snipe/rules/fixture/js-eqeqeq.md"]);
    assert_eq!(code, 0, "{out}{err}");
    let bad = THREE_PART.replace("why: \"`==` converts both sides before it compares them, so `0 == ''` is true\"", "why: \"L12 fixture rule\"");
    fs::write(repo.join(".snipe/rules/fixture/js-eqeqeq.md"), bad).unwrap();
    let (code, out, _) = snipe(&repo, &["test", ".snipe/rules/fixture/js-eqeqeq.md"]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("`why` only repeats the rule's title"), "{out}");
    let _ = fs::remove_dir_all(&repo);
}

/// SR-LAW-12 decision 8 and SR-LAW-13 decisions 2 and 5: `format/unformatted`
/// is one finding per region, each on its own lines, each saying what differs,
/// why and what the fix does; two regions split by a clean line are two.
#[test]
fn l12_and_l13_the_formatter_reports_each_region_alone() {
    let repo = temp("l13-regions");
    let clean = "const ok = 1;\n";
    // Lines 1 and 6 are wrong; lines 2-5 are fine.
    let text = format!("const a=1;\n{}const b=2;\n", clean.repeat(4));
    fs::write(repo.join("a.js"), &text).unwrap();
    let v = check_json(&repo, &[]);
    let found: Vec<&Value> = v["diagnostics"].as_array().unwrap().iter().filter(|d| d["rule"] == "format/unformatted").collect();
    assert_eq!(found.len(), 2, "one finding per region: {v:#}");
    let lines = |d: &Value| (d["range"]["start"]["line"].as_u64().unwrap(), d["range"]["end"]["line"].as_u64().unwrap());
    assert_eq!(lines(found[0]), (1, 1), "{:#}", found[0]);
    assert_eq!(lines(found[1]), (6, 6), "{:#}", found[1]);
    for d in &found {
        assert!(d["what"].as_str().unwrap().starts_with("Line "), "{d:#}");
        assert!(d["why"].as_str().unwrap().contains("spacing"), "{d:#}");
        assert!(d["after_fix"].as_str().unwrap().contains("layout only"), "{d:#}");
        // The fix touches only the region (SR-LAW-4 decision 10).
        let edit = &d["fix"]["edits"][0];
        let (s, e) = (edit["range"]["start"].as_u64().unwrap() as usize, edit["range"]["end"].as_u64().unwrap() as usize);
        assert!(text[s..e].lines().count() <= 1, "{d:#}");
    }
    let _ = fs::remove_dir_all(&repo);
}

/// SR-LAW-13 decision 4: a rule whose finding covers the whole file (more
/// than one top-level node) is an engine error, never drawn; a rule that
/// declares `file_wide: true` has it drawn on line 1 with no underline.
#[test]
fn l13_a_whole_file_range_is_an_error_unless_the_rule_is_file_wide() {
    let repo = temp("l13-whole");
    let rule = r#"---
id: fixture/whole-program
title: L13 fixture rule
languages: [javascript]
fix: manual
fix_reason: "a test fixture"
fix_exception: restructure
stability: stable
---

A fixture rule that matches the whole program.

**Why:** a test.

```snipe
match:
  kind: program
message:
  what: "This file has statements"
  why: "the rule is written to match the whole program"
  after_fix: "nothing changes; this is a test fixture"
```

## How to fix

1. Nothing.

## Examples

### JavaScript

#### Don't

```js
a();
b();
```

#### Do

```js
// nothing
```
"#;
    fs::create_dir_all(repo.join(".snipe/rules/fixture")).unwrap();
    fs::write(repo.join(".snipe/rules/fixture/whole-program.md"), rule).unwrap();
    fs::write(repo.join("a.js"), "a();\nb();\nc();\n").unwrap();
    let (code, out, _) = snipe(&repo, &["check", "--format", "json", "--no-cache"]);
    assert_eq!(code, 2, "an engine error: {out}");
    let v: Value = serde_json::from_str(&out).unwrap();
    let d = v["diagnostics"].as_array().unwrap().iter().find(|d| d["rule"] == "snipe/internal-error").unwrap();
    assert!(d["what"].as_str().unwrap().contains("flagged the whole file"), "{d:#}");
    assert!(v["diagnostics"].as_array().unwrap().iter().all(|d| d["rule"] != "fixture/whole-program"), "{v:#}");
    // Declared, it is one marker on line 1 with an empty range.
    fs::write(repo.join(".snipe/rules/fixture/whole-program.md"), rule.replace("stability: stable", "file_wide: true\nstability: stable")).unwrap();
    let v = check_json(&repo, &[]);
    let d = v["diagnostics"].as_array().unwrap().iter().find(|d| d["rule"] == "fixture/whole-program").unwrap();
    assert_eq!((d["range"]["start"]["offset"].as_u64(), d["range"]["end"]["offset"].as_u64()), (Some(0), Some(0)), "{d:#}");
    let _ = fs::remove_dir_all(&repo);
}

/// SR-LAW-13 decision 8 (W-202 step 5): `snipe test` fails a `Don't`
/// finding wider than the lines that differ from the `Do`; `at:`'s
/// `regex:` (SR-RULE-FORMAT decision 3g) narrows it to one line and passes.
#[test]
fn l13_snipe_test_fails_a_finding_wider_than_the_change() {
    let repo = temp("l13-range");
    let rule = r#"---
id: fixture/old-call
title: L13 range fixture rule
languages: [javascript]
fix: manual
fix_reason: "a test fixture"
fix_exception: restructure
stability: stable
---

A fixture rule that flags a function calling `old()`.

**Why:** a test.

```snipe
match:
  kind: function_declaration
  regex: 'old\('
message:
  what: "This function calls old()"
  why: "the rule is written to flag a call to old()"
  after_fix: "nothing changes; this is a test fixture"
```

## How to fix

1. Call `new()`.

## Examples

### JavaScript

#### Don't

```js
function f() {
  old();
}
```

#### Do

```js
function f() {
  fresh();
}
```
"#;
    fs::create_dir_all(repo.join(".snipe/rules/fixture")).unwrap();
    let path = repo.join(".snipe/rules/fixture/old-call.md");
    fs::write(&path, rule).unwrap();
    let (code, out, err) = snipe(&repo, &["test", path.to_str().unwrap()]);
    assert_ne!(code, 0, "a three-line finding for a one-line change fails: {out}{err}");
    assert!(format!("{out}{err}").contains("L13: the finding spans lines 1–3"), "{out}{err}");
    fs::write(&path, rule.replace("message:\n", "at: { regex: 'old\\(\\)' }\nmessage:\n")).unwrap();
    let (code, out, err) = snipe(&repo, &["test", path.to_str().unwrap()]);
    assert_eq!(code, 0, "narrowed with at:'s regex, it passes: {out}{err}");
    let _ = fs::remove_dir_all(&repo);
}
