//! `snipe/preview-off` (W-209, SR-RULE-PACKS decisions 6 and 9): when the
//! rules a config turns on are skipped because `preview = true` is not set,
//! the run says so and names the line to add, instead of `snipe/no-rules`;
//! and it says so too when other rules ran.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(2).unwrap().to_path_buf()
}

fn temp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("snipe-preview-off-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    fs::canonicalize(d).unwrap()
}

fn snipe(cwd: &Path, args: &[&str]) -> (i32, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_snipe"))
        .args(args)
        .current_dir(cwd)
        .env_remove("VIRTUAL_ENV")
        .env_remove("SNIPE_SITE_PACKAGES")
        .env_remove("SNIPE_AS_OF")
        .env("SNIPE_CACHE_DIR", cwd.join(".cache"))
        .output()
        .unwrap();
    (out.status.code().unwrap_or(-1), String::from_utf8(out.stdout).unwrap(), String::from_utf8(out.stderr).unwrap())
}

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for e in fs::read_dir(from).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            copy_dir(&p, &to.join(e.file_name()));
        } else {
            fs::copy(&p, to.join(e.file_name())).unwrap();
        }
    }
}

/// A project with the `js` pack installed, `config` as its `snipe.toml`,
/// and `a.js` with a `debugger;` statement.
fn project(name: &str, config: &str) -> PathBuf {
    let d = temp(name);
    copy_dir(&repo().join("packs/js"), &d.join("node_modules/@snipelint/rules-js"));
    fs::write(d.join("snipe.toml"), config).unwrap();
    fs::write(d.join("a.js"), "debugger;\n").unwrap();
    d
}

fn rules(out: &str) -> Vec<String> {
    let v: serde_json::Value = serde_json::from_str(out).unwrap();
    v["diagnostics"].as_array().unwrap().iter().map(|d| d["rule"].as_str().unwrap().to_owned()).collect()
}

#[test]
fn packs_installed_but_every_rule_preview_says_turn_on_preview() {
    let d = project("all", "extends = [\"snipe:js/recommended\"]\nlanguages = [\"javascript\"]\n");
    let (_, out, err) = snipe(&d, &["check", "--format", "json", "--no-cache", "a.js"]);
    let found = rules(&out);
    assert!(found.contains(&"snipe/preview-off".to_owned()), "{out}{err}");
    assert!(!found.contains(&"snipe/no-rules".to_owned()), "packs are installed: {out}");
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    let n = v["diagnostics"].as_array().unwrap().iter().find(|d| d["rule"] == "snipe/preview-off").unwrap();
    assert!(n["what"].as_str().unwrap().contains("add `preview = true`"), "{n:#}");
    assert!(n["why"].as_str().unwrap().contains("no rule ran"), "{n:#}");
    assert_eq!(n["file"], "snipe.toml", "{n:#}");
    // With `preview = true`, the rules run and the note is gone.
    fs::write(d.join("snipe.toml"), "extends = [\"snipe:js/recommended\"]\npreview = true\nlanguages = [\"javascript\"]\n").unwrap();
    let (_, out, _) = snipe(&d, &["check", "--format", "json", "--no-cache", "a.js"]);
    let found = rules(&out);
    assert!(found.contains(&"js/no-debugger".to_owned()), "{out}");
    assert!(!found.iter().any(|r| r == "snipe/preview-off" || r == "snipe/no-rules"), "{out}");
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn some_rules_run_and_preview_ones_are_skipped_says_so_too() {
    let d = project("some", "extends = [\"snipe:js/recommended\"]\nlanguages = [\"javascript\"]\n");
    // A stable local rule runs; the pack's preview rules do not.
    fs::create_dir_all(d.join(".snipe/rules/local")).unwrap();
    fs::write(
        d.join(".snipe/rules/local/no-debugger-here.md"),
        "---\nid: local/no-debugger-here\ntitle: No debugger here\nlanguages: [javascript]\nfix: manual\nfix_reason: \"a test fixture\"\nfix_exception: restructure\nstability: stable\n---\n\nA fixture.\n\n**Why:** a test.\n\n```snipe\nmatch:\n  kind: debugger_statement\nmessage:\n  what: \"debugger\"\n  why: \"the fixture flags it\"\n  after_fix: \"nothing; a fixture\"\n```\n\n## How to fix\n\n1. Remove it.\n\n## Examples\n\n### JavaScript\n\n#### Don't\n\n```js\ndebugger;\n```\n\n#### Do\n\n```js\n// nothing\n```\n",
    )
    .unwrap();
    let (_, out, err) = snipe(&d, &["check", "--format", "json", "--no-cache", "a.js"]);
    let found = rules(&out);
    assert!(found.contains(&"local/no-debugger-here".to_owned()), "{out}{err}");
    assert_eq!(found.iter().filter(|r| *r == "snipe/preview-off").count(), 1, "once per run: {out}");
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    let n = v["diagnostics"].as_array().unwrap().iter().find(|d| d["rule"] == "snipe/preview-off").unwrap();
    assert!(n["why"].as_str().unwrap().contains("the other rules only"), "{n:#}");
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn no_pack_and_no_local_rule_still_says_no_rules() {
    let d = temp("none");
    fs::write(d.join("snipe.toml"), "languages = [\"javascript\"]\n").unwrap();
    fs::write(d.join("a.js"), "debugger;\n").unwrap();
    let (_, out, err) = snipe(&d, &["check", "--format", "json", "--no-cache", "a.js"]);
    let found = rules(&out);
    assert!(found.contains(&"snipe/no-rules".to_owned()), "{out}{err}");
    assert!(!found.contains(&"snipe/preview-off".to_owned()), "{out}");
    let _ = fs::remove_dir_all(&d);
}

/// The editor shows the same note as `check` (SR-EDITOR decision 3).
#[test]
fn the_editor_says_turn_on_preview_too() {
    use std::io::{Read, Write};
    use std::process::Stdio;
    let d = project("lsp", "extends = [\"snipe:js/recommended\"]\nlanguages = [\"javascript\"]\n");
    let file = format!("file://{}/a.js", d.to_string_lossy().replace('\\', "/"));
    let frame = |body: &str| format!("Content-Length: {}\r\n\r\n{body}", body.len());
    let mut child = Command::new(env!("CARGO_BIN_EXE_snipe"))
        .args(["lsp", "--stdio"])
        .current_dir(&d)
        .env("SNIPE_CACHE_DIR", d.join(".cache"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    for body in [
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"capabilities":{}}}"#.to_owned(),
        r#"{"jsonrpc":"2.0","method":"initialized","params":{}}"#.to_owned(),
        format!(r#"{{"jsonrpc":"2.0","method":"textDocument/didOpen","params":{{"textDocument":{{"uri":"{file}","languageId":"javascript","version":1,"text":"debugger;\n"}}}}}}"#),
        r#"{"jsonrpc":"2.0","id":2,"method":"shutdown"}"#.to_owned(),
        r#"{"jsonrpc":"2.0","method":"exit"}"#.to_owned(),
    ] {
        stdin.write_all(frame(&body).as_bytes()).unwrap();
    }
    drop(stdin);
    let mut out = String::new();
    child.stdout.take().unwrap().read_to_string(&mut out).unwrap();
    assert!(child.wait().unwrap().success(), "{out}");
    assert!(out.contains("snipe/preview-off") && !out.contains("snipe/no-rules"), "{out}");
    let _ = fs::remove_dir_all(&d);
}
