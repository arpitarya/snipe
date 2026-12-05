use super::*;
use snipe_core::{Language, TextEdit};
use snipe_lang::Grammar;
use snipe_match::{Match, compile};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// Compile a `snipe` block and return a closure listing its matches.
fn matcher(language: Language, block: &str) -> (snipe_rules::RuleFile, snipe_match::CompiledMatch) {
    let ext = language.extension();
    let class = if block.contains("choices:") { "suggest\nfix_reason: test" } else { "auto" };
    let text = format!(
        "---\nid: t/r\ntitle: t\nlanguages: [{}]\nfix: {class}\n---\n\nSummary.\n\n**Why:** test.\n\n```snipe\n{block}\n```\n\n## Examples\n\n### {}\n\n#### Don't\n\n```{ext}\nx\n```\n\n#### Do\n\n```{ext}\ny\n```\n",
        language.name(),
        language.display()
    );
    let rule = snipe_rules::parse_rule(Path::new("t/r.md"), &text, Some("t/r")).unwrap_or_else(|e| panic!("{e:?}"));
    let compiled = compile(&rule, Grammar::for_language(language), &BTreeMap::new()).unwrap();
    (rule, compiled)
}

fn find(language: Language, compiled: &snipe_match::CompiledMatch, root: &snipe_lang::Root, src: &str) -> Vec<Match> {
    let model = snipe_semantic::build(language, root, src);
    root.root().dfs().filter_map(|n| compiled.try_match(n, model.as_ref())).collect()
}

/// Run one rule's fix to a fixpoint.
fn fix(language: Language, block: &str, src: &str) -> LoopOutcome {
    let (rule, compiled) = matcher(language, block);
    let spec = parse_fix(rule.block.fix.as_ref().unwrap()).unwrap();
    fix_loop(language, src, |text, _| {
        let root = snipe_lang::parse(language, text);
        let model = snipe_semantic::build(language, &root, text);
        let ctx = FixContext { source: text, root: &root, language, semantic: model.as_ref() };
        let matches = find(language, &compiled, &root, text);
        if spec.is_group() {
            if matches.is_empty() {
                return vec![];
            }
            vec![Candidate { rule: "t/r".into(), edits: group_edits(&spec, &matches, &ctx).unwrap() }]
        } else {
            matches.iter().map(|m| Candidate { rule: "t/r".into(), edits: edits_for(&spec, m, &ctx).unwrap() }).collect()
        }
    })
}

#[test]
fn apply_and_overlap() {
    assert_eq!(apply_edits("abcdef", &[TextEdit::new(1, 2, "X"), TextEdit::insert(4, "Y")]).unwrap(), "aXcdYef");
    assert!(apply_edits("abcdef", &[TextEdit::new(1, 3, "X"), TextEdit::new(2, 4, "Y")]).is_err());
    assert!(overlaps(&[TextEdit::insert(3, "a")], &[TextEdit::new(2, 4, "b")]));
    assert!(!overlaps(&[TextEdit::new(0, 1, "a")], &[TextEdit::new(1, 2, "b")]));
}

#[test]
fn exports_at_end() {
    let block = "match:\n  kind: export_statement\n  has: { field: declaration, pattern: $DECL }\n  not: { has: { regex: ^default$ } }\nmessage: \"export at the end\"\nfix:\n  - strip-export-keyword: $DECL\n  - collect-into-block:\n      target: $DECL\n      block: \"export { $$$NAMES };\"\n      type_block: \"export type { $$$TYPE_NAMES };\"\n      position: end-of-file";
    let src = "/** Adds. */\nexport function add(a: number, b: number) { return a + b; }\nexport interface Point { x: number }\nexport const a = 1, b = 2;\n";
    let out = fix(Language::Typescript, block, src);
    assert_eq!(
        out.text,
        "/** Adds. */\nfunction add(a: number, b: number) { return a + b; }\ninterface Point { x: number }\nconst a = 1, b = 2;\nexport { add, a, b };\nexport type { Point };\n"
    );
    assert_eq!(out.passes, 1);
    assert!(out.failed.is_empty());
}

#[test]
fn remove_takes_the_comma_and_the_line() {
    let block = "match:\n  kind: number\n  regex: ^2$\nmessage: two\nfix: [remove]";
    assert_eq!(fix(Language::Javascript, block, "f(1, 2, 3);\n").text, "f(1, 3);\n");
    assert_eq!(fix(Language::Javascript, block, "f(1, 2);\n").text, "f(1);\n");
    let stmt = "match:\n  kind: expression_statement\n  has: { kind: call_expression, regex: ^debug }\nmessage: debug\nfix: [remove]";
    assert_eq!(fix(Language::Javascript, stmt, "a();\n  debug(x);\nb();\n").text, "a();\nb();\n");
}

#[test]
fn a_fix_that_breaks_the_parse_is_refused() {
    let block = "match:\n  kind: number\nmessage: n\nfix: \"(\"";
    let out = fix(Language::Javascript, block, "const a = 1;\n");
    assert_eq!(out.text, "const a = 1;\n");
    assert_eq!(out.failed, BTreeSet::from([("t/r".to_string(), Failure::VerifyFailed)]));
}

#[test]
fn alternating_fixes_are_a_conflict() {
    // a -> b and b -> a in one rule: the file comes back to where it was.
    let block = "match:\n  kind: identifier\n  regex: ^[ab]$\nmessage: flip\nfix: \"x\"";
    let (rule, compiled) = matcher(Language::Javascript, block);
    let _ = rule;
    let out = fix_loop(Language::Javascript, "a;\n", |text, _| {
        let root = snipe_lang::parse(Language::Javascript, text);
        find(Language::Javascript, &compiled, &root, text)
            .into_iter()
            .map(|m| Candidate { rule: "t/r".into(), edits: vec![TextEdit::new(m.start, m.end, if &text[m.start..m.end] == "a" { "b" } else { "a" })] })
            .collect()
    });
    assert_eq!(out.text, "b;\n");
    assert!(out.failed.contains(&("t/r".to_string(), Failure::Conflict)));
}

#[test]
fn rename_symbol_local() {
    let block = "match:\n  kind: variable_declarator\n  has: { field: name, regex: ^tmp$, pattern: $N }\nmessage: rename\nfix:\n  - rename-symbol-local: { target: $N, to: total }";
    assert_eq!(fix(Language::Javascript, block, "let tmp = 1;\ntmp += 2;\nlog(tmp, o.tmp);\n").text, "let total = 1;\ntotal += 2;\nlog(total, o.tmp);\n");
    let (rule, compiled) = matcher(Language::Javascript, block);
    let spec = parse_fix(rule.block.fix.as_ref().unwrap()).unwrap();
    let src = "export let tmp = 1;\n";
    let root = snipe_lang::parse(Language::Javascript, src);
    let model = snipe_semantic::build(Language::Javascript, &root, src);
    let ctx = FixContext { source: src, root: &root, language: Language::Javascript, semantic: model.as_ref() };
    let m = &find(Language::Javascript, &compiled, &root, src)[0];
    assert!(edits_for(&spec, m, &ctx).unwrap_err().contains("exported"));
}

#[test]
fn bad_fix_specs() {
    assert!(parse_fix(&serde_json::json!([{"strip-export": "$X"}])).unwrap_err().contains("did you mean `strip-export-keyword`"));
    assert!(parse_fix(&serde_json::json!([{"replace": {"target": "$X"}}])).unwrap_err().contains("needs `with`"));
    assert!(parse_fix(&serde_json::json!({"external": "x", "y": 1})).is_err());
    // A multi-byte name is an error, not a panic (W-17).
    for name in ["fixé", "éééé-x", "a😀", ""] {
        assert!(parse_fix(&serde_json::json!([{ name: "$X" }])).unwrap_err().contains("unknown fix primitive"), "{name}");
    }
}

#[cfg(unix)]
#[test]
fn external_fixer_contract() {
    let (_, compiled) = matcher(Language::Javascript, "match:\n  kind: number\nmessage: n\nfix: { external: x }");
    let src = "f(1);\n";
    let root = snipe_lang::parse(Language::Javascript, src);
    let matches = find(Language::Javascript, &compiled, &root, src);
    let call = |command: &'static str| ExternalCall {
        command,
        cwd: Path::new("."),
        timeout: std::time::Duration::from_secs(5),
        rule: "t/r",
        file: "a.js",
        language: "javascript",
        source: src,
        matches: &matches,
    };
    let json = request_json(&call("x"));
    assert!(json.starts_with("{\"schema\":1,\"rule\":\"t/r\""), "{json}");
    let edits = run_external(&call("cat >/dev/null; echo '{\"edits\":[{\"range\":[2,3],\"text\":\"42\"}]}'")).unwrap();
    assert_eq!(edits, vec![TextEdit::new(2, 3, "42")]);
    assert!(run_external(&call("cat >/dev/null; exit 3")).unwrap_err().contains("exited"));
    let slow = ExternalCall { timeout: std::time::Duration::from_millis(100), ..call("sleep 5") };
    assert!(run_external(&slow).unwrap_err().contains("timed out"));
    // W-17: a fixer that writes far more to stderr than a pipe holds is
    // not blocked; its last stderr line names a failure.
    let chatty = "cat >/dev/null; i=0; while [ $i -lt 4000 ]; do echo 'noise noise noise noise noise noise noise noise noise noise' >&2; i=$((i+1)); done; echo '{\"edits\":[]}'";
    assert_eq!(run_external(&call(chatty)).unwrap(), vec![]);
    assert!(run_external(&call("cat >/dev/null; echo 'bad input' >&2; exit 1")).unwrap_err().contains("bad input"));
    // A grandchild that keeps stdout open neither hangs the run nor
    // outlives the timeout: the whole process group is stopped.
    let started = std::time::Instant::now();
    let held = run_external(&call("cat >/dev/null; (sleep 30) & echo '{\"edits\":[]}'"));
    assert_eq!(held.unwrap(), vec![]);
    let slow_tree = ExternalCall { timeout: std::time::Duration::from_millis(200), ..call("cat >/dev/null; sleep 30 & sleep 30") };
    assert!(run_external(&slow_tree).unwrap_err().contains("timed out"));
    assert!(started.elapsed() < std::time::Duration::from_secs(10), "{:?}", started.elapsed());
}

#[test]
fn the_trace_names_every_step() {
    let block = "match:\n  kind: identifier\n  regex: ^[ab]$\nmessage: flip\nfix: \"x\"";
    let (_, compiled) = matcher(Language::Javascript, block);
    let mut trace = Some(crate::LoopTrace::default());
    let out = crate::fix_loop_traced(
        Language::Javascript,
        "a;\n",
        |text, _| {
            let root = snipe_lang::parse(Language::Javascript, text);
            find(Language::Javascript, &compiled, &root, text)
                .into_iter()
                .map(|m| Candidate { rule: "t/r".into(), edits: vec![TextEdit::new(m.start, m.end, if &text[m.start..m.end] == "a" { "b" } else { "a" })] })
                .collect()
        },
        &mut trace,
    );
    use crate::TraceEvent::*;
    let trace = trace.unwrap();
    assert_eq!(out.text, "b;\n");
    assert_eq!(trace.end, crate::LoopEnd::Conflict);
    let r = || "t/r".to_string();
    assert_eq!(
        trace.passes,
        vec![
            vec![Offered { rule: r(), edits: 1 }, Applied { rule: r(), edits: 1 }],
            vec![Offered { rule: r(), edits: 1 }, Applied { rule: r(), edits: 1 }, Refused { rule: r(), why: Failure::Conflict }],
        ]
    );
}

#[test]
fn each_branch_of_an_any_gets_the_steps_on_its_own_captures() {
    // W-139: a step whose capture the matched branch did not bind is skipped,
    // so one rule can map each alias to its own replacement.
    let block = "match:\n  kind: property_identifier\n  any:\n    - { regex: ^toBeCalled$, pattern: $A }\n    - { regex: ^toThrowError$, pattern: $B }\nmessage: alias\nfix:\n  - replace: { target: $A, with: toHaveBeenCalled }\n  - replace: { target: $B, with: toThrow }";
    let out = fix(Language::Javascript, block, "expect(f).toBeCalled();\nexpect(g).toThrowError();\n");
    assert_eq!(out.text, "expect(f).toHaveBeenCalled();\nexpect(g).toThrow();\n");
}

#[test]
fn a_filter_computes_the_replacement() {
    // W-162: `|map` on an operator captured with `$$OP` (SR-RULE-FORMAT 3b).
    let block = "match:\n  any:\n    - pattern: $A == $B\n    - pattern: $A != $B\n  has: { field: operator, pattern: $$OP }\nmessage: m\nfix:\n  - replace: { target: $OP, with: \"$OP|map(==:===, !=:!==)\" }";
    let out = fix(Language::Javascript, block, "if (a == b || c != d) {}\n");
    assert_eq!(out.text, "if (a === b || c !== d) {}\n");
}

#[test]
fn a_transform_gives_the_template_a_new_capture() {
    // W-162: ast-grep's own `transform:` beside `match:`.
    let block = "match:\n  pattern: el.getAttribute($S)\ntransform:\n  K:\n    substring: { source: $S, startChar: 6, endChar: -1 }\n  C:\n    convert: { source: $K, toCase: camelCase }\nmessage: m\nfix: \"el.dataset.$C\"";
    let out = fix(Language::Javascript, block, "el.getAttribute('data-foo-bar');\n");
    assert_eq!(out.text, "el.dataset.fooBar;\n");
}

#[test]
fn a_filter_that_cannot_produce_a_value_offers_no_fix() {
    let (rule, compiled) = matcher(Language::Javascript, "match:\n  pattern: $A < $B\n  has: { field: operator, pattern: $$OP }\nmessage: m\nfix:\n  - replace: { target: $OP, with: \"$OP|map(==:===)\" }");
    let spec = parse_fix(rule.block.fix.as_ref().unwrap()).unwrap();
    let src = "a < b;\n";
    let root = snipe_lang::parse(Language::Javascript, src);
    let ctx = FixContext { source: src, root: &root, language: Language::Javascript, semantic: None };
    let m = find(Language::Javascript, &compiled, &root, src);
    assert!(edits_for(&spec, &m[0], &ctx).unwrap_err().contains("no entry for `<`"));
}

#[test]
fn edit_text_edits_inside_a_comment_in_order() {
    // W-162: `edit-text` (SR-RULE-FORMAT 3c), two steps chained on one node.
    let block = "match:\n  kind: comment\n  regex: '^/\\*\\*[ \\t]*[^\\s*]'\nmessage: m\nfix:\n  - edit-text: { pattern: '\\A/\\*\\*[ \\t]*([^\\s*][^\\n]*)\\n([ \\t]*)\\*', replace: \"/**\\n${2}* ${1}\\n${2}*\" }\n  - edit-text: { pattern: '\\n([ \\t]*)(\\*[ \\t]*)?([^\\s*][^\\n]*?)[ \\t]*\\*/\\z', replace: \"\\n${1}* ${3}\\n${1}*/\" }";
    let out = fix(Language::Javascript, block, "/** a\n * b */\nf();\n");
    assert_eq!(out.text, "/**\n * a\n * b\n */\nf();\n");
}

#[test]
fn edit_text_that_finds_nothing_offers_no_fix() {
    let (rule, compiled) = matcher(Language::Javascript, "match:\n  kind: comment\nmessage: m\nfix:\n  - edit-text: { pattern: 'zzz', replace: 'y' }");
    let spec = parse_fix(rule.block.fix.as_ref().unwrap()).unwrap();
    let src = "// a\n";
    let root = snipe_lang::parse(Language::Javascript, src);
    let ctx = FixContext { source: src, root: &root, language: Language::Javascript, semantic: None };
    let m = find(Language::Javascript, &compiled, &root, src);
    assert!(edits_for(&spec, &m[0], &ctx).is_err());
    assert!(parse_fix(&serde_json::json!([{ "edit-text": { "pattern": "(", "replace": "" } }])).unwrap_err().contains("not a regular expression"));
}

#[test]
fn unwrap_block_replaces_the_else_with_its_statements() {
    // W-162: `unwrap-block` (SR-RULE-FORMAT 3c).
    let block = "match:\n  kind: if_statement\n  has: { field: alternative, kind: else_clause, pattern: $E, has: { kind: statement_block, pattern: $B } }\nmessage: m\nfix:\n  - unwrap-block: { target: $B, within: $E }";
    let src = "function f(n) {\n  if (n) {\n    return 1;\n  } else {\n    // two\n    g();\n    return 2;\n  }\n}\n";
    let out = fix(Language::Javascript, block, src);
    assert_eq!(out.text, "function f(n) {\n  if (n) {\n    return 1;\n  }\n  // two\n  g();\n  return 2;\n}\n");
}

#[test]
fn move_puts_the_target_on_its_own_line_above() {
    let block = "match:\n  kind: comment\n  follows: { regex: '.', pattern: $P }\nmessage: m\nfix:\n  - move: { before: $P }";
    let out = fix(Language::Javascript, block, "if (a) {\n  const max = 3; // retries\n}\n");
    assert_eq!(out.text, "if (a) {\n  // retries\n  const max = 3;\n}\n");
}

#[test]
fn merge_into_writes_the_items_into_the_earlier_list() {
    // W-162: `merge-into` (SR-RULE-FORMAT 3c), with `unique` for imports.
    let block = "match:\n  kind: import_statement\n  regex: '^import\\s*\\{'\n  pattern: $DUP\n  all:\n    - has: { field: source, pattern: $S }\n    - has: { kind: import_clause, has: { kind: named_imports, pattern: $FROM } }\n    - follows: { stopBy: end, kind: import_statement, regex: '^import\\s*\\{', has: { field: source, pattern: $S }, all: [{ has: { kind: import_clause, has: { kind: named_imports, pattern: $INTO } } }] }\nmessage: m\nfix:\n  - merge-into: { target: $FROM, into: $INTO, unique: true }\n  - remove: $DUP";
    let out = fix(Language::Javascript, block, "import { a } from \"./u\";\nimport x from \"./v\";\nimport { a, b } from \"./u\";\n");
    assert_eq!(out.text, "import { a, b } from \"./u\";\nimport x from \"./v\";\n");
}

#[test]
fn merge_into_keeps_repeated_items_unless_unique() {
    let block = "match:\n  kind: expression_statement\n  pattern: $A.push($$$X);\n  has: { kind: call_expression, has: { field: arguments, pattern: $INTO } }\n  precedes: { all: [{ pattern: $A.push($$$Y); }, { pattern: $NEXT }, { has: { kind: call_expression, has: { field: arguments, pattern: $FROM } } }] }\nmessage: m\nfix:\n  - merge-into: { target: $FROM, into: $INTO }\n  - remove: $NEXT";
    let out = fix(Language::Javascript, block, "a.push(1);\na.push(1);\na.push();\nb.push(2);\n");
    assert_eq!(out.text, "a.push(1, 1);\nb.push(2);\n");
    assert!(parse_fix(&serde_json::json!([{ "merge-into": { "target": "$A", "into": "$B", "unique": "yes" } }])).unwrap_err().contains("`unique`"));
}

#[test]
fn a_choice_with_nothing_to_edit_is_left_out() {
    // W-162: a choice whose steps act on a capture another branch binds.
    let (rule, compiled) = matcher(
        Language::Javascript,
        "match:\n  kind: identifier\n  any:\n    - { regex: '^a$', pattern: $A }\n    - { regex: '^b$' }\nmessage: m\nfix:\n  choices:\n    - label: one\n      fix:\n        - replace: { target: $A, with: one }\n    - label: two\n      fix:\n        - replace: { target: $A, with: two }",
    );
    let spec = parse_fix(rule.block.fix.as_ref().unwrap()).unwrap();
    let src = "a; b;\n";
    let root = snipe_lang::parse(Language::Javascript, src);
    let ctx = FixContext { source: src, root: &root, language: Language::Javascript, semantic: None };
    let m = find(Language::Javascript, &compiled, &root, src);
    assert_eq!(choice_edits(&spec, &m[0], &ctx).unwrap().len(), 2);
    assert!(choice_edits(&spec, &m[1], &ctx).is_err());
}

#[test]
fn insert_with_line_writes_a_line_of_its_own() {
    // W-162: `insert-before` / `insert-after` with `line: true`.
    let block = "match:\n  kind: expression_statement\n  pattern: f();\nmessage: m\nfix:\n  - insert-before: { text: \"a();\", line: true }\n  - insert-after: { text: \"b();\", line: true }\n  - replace: g();";
    let out = fix(Language::Javascript, block, "if (x) {\n  f();\n}\n");
    assert_eq!(out.text, "if (x) {\n  a();\n  g();\n  b();\n}\n");
}

#[test]
fn move_after_takes_the_targets_lines() {
    // W-162: `move: { after }`; a target alone on its lines takes them.
    let block = "match:\n  kind: switch_default\n  precedes: { stopBy: end, kind: switch_case, not: { precedes: { kind: switch_case } }, pattern: $LAST }\nmessage: m\nfix:\n  - move: { after: $LAST }";
    let src = "switch (x) {\n  default:\n    b();\n    break;\n  case 1:\n    a();\n    break;\n}\n";
    let out = fix(Language::Javascript, block, src);
    assert_eq!(out.text, "switch (x) {\n  case 1:\n    a();\n    break;\n  default:\n    b();\n    break;\n}\n");
    let block = "match:\n  kind: lexical_declaration\n  follows: { stopBy: end, kind: function_declaration, pattern: $F }\nmessage: m\nfix:\n  - move: { before: $F }";
    let out = fix(Language::Javascript, block, "function f() {}\n\nconst a = 1;\n");
    assert_eq!(out.text, "const a = 1;\n\nfunction f() {}\n");
    assert!(parse_fix(&serde_json::json!([{ "move": { "before": "$A", "after": "$B" } }])).unwrap_err().contains("one of"));
}

#[test]
fn rename_symbol_renames_one_binding_to_a_fresh_name() {
    // W-162: `rename-symbol` and `$FRESH` (SR-RULE-FORMAT 3c).
    let block = "match:\n  kind: identifier\n  regex: ^NaN$\nwhere:\n  $$MATCH: declaration\nmessage: m\nfix:\n  - rename-symbol: { target: $$MATCH, to: \"$FRESH(_$$MATCH)\", scope: binding }";
    let out = fix(Language::Javascript, block, "function f(NaN) {\n  const _NaN = 1;\n  return NaN;\n}\nconst n = NaN;\n");
    assert_eq!(out.text, "function f(_NaN2) {\n  const _NaN = 1;\n  return _NaN2;\n}\nconst n = NaN;\n");
}

#[test]
fn rename_symbol_refuses_a_taken_name_and_a_shorthand() {
    let block = "match:\n  kind: identifier\n  regex: ^ok$\nwhere:\n  $$MATCH: declaration\nmessage: m\nfix:\n  - rename-symbol: { target: $$MATCH, to: resolve }";
    let (rule, compiled) = matcher(Language::Javascript, block);
    let spec = parse_fix(rule.block.fix.as_ref().unwrap()).unwrap();
    for src in ["new Promise((ok) => resolve(ok));\n", "function f(ok) { return { ok }; }\n"] {
        let root = snipe_lang::parse(Language::Javascript, src);
        let model = snipe_semantic::build(Language::Javascript, &root, src);
        let ctx = FixContext { source: src, root: &root, language: Language::Javascript, semantic: model.as_ref() };
        let m = find(Language::Javascript, &compiled, &root, src);
        assert!(edits_for(&spec, &m[0], &ctx).is_err(), "{src}");
    }
}

#[test]
fn edit_text_patterns_name_captures_escaped() {
    let block = "match:\n  kind: for_statement\n  all:\n    - has: { field: condition, pattern: '$I < $A.length' }\n    - has: { stopBy: end, pattern: '$A[$I]' }\nmessage: m\nfix:\n  - edit-text: { pattern: '$A\\[$I\\]', replace: \"$FRESH(item)\" }";
    let out = fix(Language::Javascript, block, "for (let i = 0; i < a.b.length; i++) f(a.b[i], axb[i]);\nconst item = 1;\n");
    assert_eq!(out.text, "for (let i = 0; i < a.b.length; i++) f(item2, axb[i]);\nconst item = 1;\n");
}


#[test]
fn ensure_import_reuses_or_adds_an_import() {
    // W-162: `ensure-import` (SR-RULE-FORMAT 3c).
    let block = "match:\n  kind: call\n  pattern: isclose($A, $B)\nmessage: m\nfix:\n  - replace: \"math.isclose($A, $B)\"\n  - ensure-import: { module: math }";
    let out = fix(Language::Python, block, "\"\"\"Doc.\"\"\"\nimport os\n\nx = isclose(a, 0.1)\n");
    assert_eq!(out.text, "\"\"\"Doc.\"\"\"\nimport os\nimport math\n\nx = math.isclose(a, 0.1)\n");
    let block = "match:\n  kind: call\n  pattern: make($A)\nmessage: m\nfix:\n  - replace: \"field($A)\"\n  - ensure-import: { module: dataclasses, name: field }";
    let out = fix(Language::Python, block, "from dataclasses import dataclass\n\nx = make(1)\n");
    assert_eq!(out.text, "from dataclasses import dataclass, field\n\nx = field(1)\n");
    let block = "match:\n  kind: jsx_self_closing_element\n  has: { field: name, regex: ^a$, pattern: $N }\nmessage: m\nfix:\n  - replace: { target: $N, with: Link }\n  - ensure-import: { module: next/link, name: default, as: Link }";
    let out = fix(Language::Jsx, block, "\"use client\";\nconst a = <a href=\"/x\" />;\n");
    assert_eq!(out.text, "\"use client\";\nimport Link from \"next/link\";\nconst a = <Link href=\"/x\" />;\n");
}

#[test]
fn ensure_import_refuses_a_name_taken_by_something_else() {
    let (rule, compiled) = matcher(Language::Python, "match:\n  kind: call\n  pattern: make($A)\nmessage: m\nfix:\n  - ensure-import: { module: dataclasses, name: field }");
    let spec = parse_fix(rule.block.fix.as_ref().unwrap()).unwrap();
    let src = "field = 1\nx = make(1)\n";
    let root = snipe_lang::parse(Language::Python, src);
    let ctx = FixContext { source: src, root: &root, language: Language::Python, semantic: None };
    let m = find(Language::Python, &compiled, &root, src);
    assert!(edits_for(&spec, &m[0], &ctx).unwrap_err().contains("already a name"));
}

#[test]
fn unwrap_block_dedents_a_python_block() {
    // W-162: `unwrap-block` on a Python `block`.
    let block = "match:\n  kind: else_clause\n  has: { field: body, pattern: $B }\nmessage: m\nfix:\n  - unwrap-block: { target: $B, within: $$MATCH }";
    let out = fix(Language::Python, block, "def f(x):\n    if x:\n        return 1\n    else:\n        # two\n        y = 2\n        return y\n");
    assert_eq!(out.text, "def f(x):\n    if x:\n        return 1\n    # two\n    y = 2\n    return y\n");
}

/// A fresh folder of its own for one writer test.
fn write_dir(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("snipe-fix-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn writes(dir: &Path, files: &[(&str, &str, &str)]) -> Vec<FileWrite> {
    files
        .iter()
        .map(|(name, before, after)| {
            std::fs::write(dir.join(name), before).unwrap();
            FileWrite { path: dir.join(name), read: before.as_bytes().to_vec(), bytes: after.as_bytes().to_vec() }
        })
        .collect()
}

fn leftovers(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).filter(|n| n.ends_with(".tmp")).collect();
    v.sort();
    v
}

#[test]
fn a_multi_file_fix_writes_every_file() {
    let dir = write_dir("all");
    let w = writes(&dir, &[("a.css", ".navBar {}\n", ".nav-bar {}\n"), ("b.html", "<p class=\"navBar\"></p>\n", "<p class=\"nav-bar\"></p>\n")]);
    write_all_or_nothing(&w).unwrap();
    assert_eq!(std::fs::read_to_string(dir.join("a.css")).unwrap(), ".nav-bar {}\n");
    assert_eq!(std::fs::read_to_string(dir.join("b.html")).unwrap(), "<p class=\"nav-bar\"></p>\n");
    assert!(leftovers(&dir).is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_failed_rename_puts_back_every_file_already_renamed() {
    let dir = write_dir("none");
    let w = writes(&dir, &[("a.css", "A\n", "A2\n"), ("b.html", "B\n", "B2\n"), ("c.js", "C\n", "C2\n")]);
    let mut calls = 0;
    let err = write_with(&w, &mut |from, to| {
        calls += 1;
        if calls == 3 { Err(std::io::Error::other("disk full")) } else { std::fs::rename(from, to) }
    })
    .unwrap_err();
    assert!(matches!(err, WriteAllError::Failed(_, _)), "{err:?}");
    for (name, before) in [("a.css", "A\n"), ("b.html", "B\n"), ("c.js", "C\n")] {
        assert_eq!(std::fs::read_to_string(dir.join(name)).unwrap(), before, "{name} holds what it held");
    }
    assert!(leftovers(&dir).is_empty(), "{:?}", leftovers(&dir));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_file_changed_since_it_was_read_writes_nothing() {
    let dir = write_dir("changed");
    let w = writes(&dir, &[("a.css", "A\n", "A2\n"), ("b.html", "B\n", "B2\n")]);
    std::fs::write(dir.join("b.html"), "edited in the editor\n").unwrap();
    let err = write_all_or_nothing(&w).unwrap_err();
    assert!(matches!(&err, WriteAllError::Changed(p) if p.ends_with("b.html")), "{err:?}");
    assert_eq!(std::fs::read_to_string(dir.join("a.css")).unwrap(), "A\n");
    assert_eq!(std::fs::read_to_string(dir.join("b.html")).unwrap(), "edited in the editor\n");
    assert!(leftovers(&dir).is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_missing_file_writes_nothing() {
    let dir = write_dir("missing");
    let mut w = writes(&dir, &[("a.css", "A\n", "A2\n")]);
    w.push(FileWrite { path: dir.join("gone.html"), read: b"x".to_vec(), bytes: b"y".to_vec() });
    assert!(matches!(write_all_or_nothing(&w), Err(WriteAllError::Failed(_, _))));
    assert_eq!(std::fs::read_to_string(dir.join("a.css")).unwrap(), "A\n");
    assert!(leftovers(&dir).is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}
