//! `node/no-deprecated-api`: Node.js APIs the docs deprecate, reached
//! through `import`, `require()` or a global. The table is the pack's
//! `node/deprecated-api` data: `{ "<module>": { "<member>": "<use instead>" } }`,
//! with `"*"` for a module deprecated as a whole and `"globals"` for
//! globals such as `Buffer()`.
//!
//! `node/hashbang`: a command `package.json`'s `bin` names starts with a
//! Node.js hashbang, and no other file has one.

use crate::util::{ancestor, named_children, remove_list_item, remove_statement, string_value, text};
use crate::{NativeContext, NativeFinding, NativeRule};
use snipe_core::{Language, TextEdit};
use snipe_lang::SyntaxNode;
use snipe_semantic::Imported;
use serde_json::Value;
use tree_sitter::Node;

pub struct NoDeprecatedApi;

fn module_key(source: &str) -> &str {
    source.strip_prefix("node:").unwrap_or(source)
}

/// A deprecated API that is the same function as another, so the edit
/// cannot change behaviour (the subset `fix_reason:` names): a global
/// (`util.isArray` is `Array.isArray`) or a member of the same module
/// under its current name (`os.tmpDir` is `os.tmpdir`).
#[derive(Clone, Copy)]
enum Same {
    Global(&'static str),
    Member(&'static str),
}

const SAME: &[(&str, &str, Same)] = &[
    ("util", "isArray", Same::Global("Array.isArray")),
    ("util", "isBuffer", Same::Global("Buffer.isBuffer")),
    ("os", "tmpDir", Same::Member("tmpdir")),
    ("os", "getNetworkInterfaces", Same::Member("networkInterfaces")),
    ("path", "_makeLong", Same::Member("toNamespacedPath")),
    ("crypto", "rng", Same::Member("randomBytes")),
    ("crypto", "prng", Same::Member("randomBytes")),
    ("crypto", "pseudoRandomBytes", Same::Member("randomBytes")),
];

fn same(module: &str, member: &str) -> Option<Same> {
    SAME.iter().find(|(m, n, _)| *m == module_key(module) && *n == member).map(|(_, _, s)| *s)
}

/// The edits replacing every read of `sym` with `with`, or `None` when a
/// read can't take an expression (a shorthand property, an export).
fn replace_reads(model: &snipe_semantic::SemanticModel, root: Node<'_>, sym: usize, with: &str) -> Option<Vec<TextEdit>> {
    let mut out = Vec::new();
    for &r in &model.symbol(sym).refs {
        let reference = &model.references[r];
        let id = root.descendant_for_byte_range(reference.start, reference.end)?;
        let parent = id.parent()?;
        if matches!(parent.kind(), "shorthand_property_identifier" | "export_specifier" | "export_clause") || id.kind() == "shorthand_property_identifier" {
            return None;
        }
        out.push(TextEdit::new(reference.start, reference.end, with));
    }
    Some(out)
}

/// The edit removing one binding of a declaration — an import specifier or
/// a destructured property — with the whole statement when it is the only
/// one.
fn remove_binding(item: Node<'_>, src: &str) -> Option<TextEdit> {
    let list = item.parent()?;
    if named_children(list).len() > 1 {
        return Some(remove_list_item(item, src));
    }
    let stmt = ancestor(list, &["import_statement", "lexical_declaration", "variable_declaration"])?;
    if stmt.kind() != "import_statement" && named_children(stmt).len() > 1 {
        return None;
    }
    if stmt.kind() == "import_statement" && named_children(stmt).iter().any(|c| c.kind() == "import_clause" && named_children(*c).len() > 1) {
        return None;
    }
    Some(remove_statement(stmt, src))
}

fn lookup<'d>(table: &'d serde_json::Map<String, Value>, module: &str, member: &str) -> Option<&'d str> {
    table.get(module_key(module)).and_then(|m| m.get(member)).and_then(|v| v.as_str())
}

/// The module a `require("<m>")` call loads.
fn required_module(n: Node<'_>, src: &str) -> Option<String> {
    if n.kind() != "call_expression" || n.child_by_field_name("function").is_none_or(|f| text(f, src) != "require") {
        return None;
    }
    let arg = named_children(n.child_by_field_name("arguments")?).into_iter().next()?;
    (arg.kind() == "string").then(|| string_value(arg, src))
}

impl NativeRule for NoDeprecatedApi {
    fn id(&self) -> &'static str {
        "node/no-deprecated-api"
    }
    fn languages(&self) -> &'static [Language] {
        &[Language::Javascript, Language::Jsx, Language::Typescript, Language::Tsx]
    }
    fn kinds(&self) -> &'static [&'static str] {
        &["program"]
    }
    fn needs_semantic(&self) -> bool {
        true
    }
    fn check(&self, node: SyntaxNode<'_>, ctx: &NativeContext<'_>, out: &mut Vec<NativeFinding>) {
        let Some(model) = ctx.semantic else { return };
        let Some(Value::Object(table)) = ctx.data.get("node/deprecated-api").map(|v| v.as_ref()) else { return };
        let root = node.get_inner_node();
        let src = ctx.source;
        let mut report = |start: usize, end: usize, what: String, instead: &str, edits: Option<Vec<TextEdit>>| {
            out.push(NativeFinding { start, end, message: format!("`{what}` is deprecated; use {instead}"), edits: edits.unwrap_or_default() });
        };
        // Bindings of whole modules: `import fs from`, `import * as fs`, `const fs = require()`.
        let mut module_bindings: Vec<(usize, String)> = Vec::new();
        for i in &model.imports {
            if let Some(instead) = lookup(table, &i.source, "*") {
                report(i.start, i.end, module_key(&i.source).to_owned(), instead, None);
                continue;
            }
            match (&i.imported, i.local) {
                (Imported::Named(name), local) => {
                    if let Some(instead) = lookup(table, &i.source, name) {
                        let spec = root.descendant_for_byte_range(i.start, i.end).and_then(|n| ancestor(n, &["import_specifier"]));
                        let edits = spec.zip(same(&i.source, name)).and_then(|(spec, s)| match s {
                            Same::Global(g) => {
                                let mut e = replace_reads(model, root, local?, g)?;
                                e.push(remove_binding(spec, src)?);
                                Some(e)
                            }
                            Same::Member(m) => {
                                let name_node = spec.child_by_field_name("name")?;
                                let with = if spec.child_by_field_name("alias").is_some() { m.to_owned() } else { format!("{m} as {name}") };
                                Some(vec![TextEdit::new(name_node.start_byte(), name_node.end_byte(), with)])
                            }
                        });
                        report(i.start, i.end, format!("{}.{name}", module_key(&i.source)), instead, edits);
                    }
                }
                (Imported::Default | Imported::Namespace, Some(local)) => module_bindings.push((local, i.source.clone())),
                _ => {}
            }
        }
        let mut stack = vec![root];
        while let Some(n) = stack.pop() {
            let mut c = n.walk();
            stack.extend(n.children(&mut c));
            if n.kind() == "variable_declarator"
                && let Some(m) = n.child_by_field_name("value").and_then(|v| required_module(v, src))
            {
                let Some(name) = n.child_by_field_name("name") else { continue };
                if let Some(instead) = lookup(table, &m, "*") {
                    report(n.start_byte(), n.end_byte(), module_key(&m).to_owned(), instead, None);
                } else if name.kind() == "identifier" {
                    if let Some(id) = model.declared_at(name.start_byte()) {
                        module_bindings.push((id, m));
                    }
                } else if name.kind() == "object_pattern" {
                    for p in named_children(name) {
                        let key = match p.kind() {
                            "shorthand_property_identifier_pattern" => Some(text(p, src)),
                            "pair_pattern" => p.child_by_field_name("key").map(|k| text(k, src)),
                            _ => None,
                        };
                        if let Some(k) = key
                            && let Some(instead) = lookup(table, &m, k)
                        {
                            let edits = same(&m, k).and_then(|s| match (s, p.kind()) {
                                (Same::Global(g), _) => {
                                    let local = if p.kind() == "pair_pattern" { p.child_by_field_name("value")? } else { p };
                                    if local.kind() != "identifier" && local.kind() != "shorthand_property_identifier_pattern" {
                                        return None;
                                    }
                                    let mut e = replace_reads(model, root, model.declared_at(local.start_byte())?, g)?;
                                    e.push(remove_binding(p, src)?);
                                    Some(e)
                                }
                                (Same::Member(mm), "shorthand_property_identifier_pattern") => Some(vec![TextEdit::new(p.start_byte(), p.end_byte(), format!("{mm}: {k}"))]),
                                (Same::Member(mm), _) => {
                                    let key = p.child_by_field_name("key")?;
                                    Some(vec![TextEdit::new(key.start_byte(), key.end_byte(), mm)])
                                }
                            });
                            report(p.start_byte(), p.end_byte(), format!("{}.{k}", module_key(&m)), instead, edits);
                        }
                    }
                }
            }
            // Globals: `new Buffer()`, `Buffer()`.
            if matches!(n.kind(), "new_expression" | "call_expression") {
                let callee = n.child_by_field_name("constructor").or_else(|| n.child_by_field_name("function"));
                if let Some(c) = callee.filter(|c| c.kind() == "identifier") {
                    let name = text(c, src);
                    let global = model.reference_at(c.start_byte()).is_some_and(|r| r.symbol.is_none());
                    if global && let Some(instead) = lookup(table, "globals", name) {
                        report(n.start_byte(), n.end_byte(), format!("{name}()"), instead, None);
                    }
                }
            }
        }
        // `fs.exists(...)` through a whole-module binding.
        for (sym, m) in module_bindings {
            let only = model.symbol(sym).refs.len() == 1;
            for &r in &model.symbol(sym).refs {
                let reference = &model.references[r];
                let Some(id) = root.descendant_for_byte_range(reference.start, reference.end) else { continue };
                let Some(member) = id.parent().filter(|p| p.kind() == "member_expression" && p.child_by_field_name("object").is_some_and(|o| o.id() == id.id())) else { continue };
                let Some(prop) = member.child_by_field_name("property") else { continue };
                if let Some(instead) = lookup(table, &m, text(prop, src)) {
                    let edits = same(&m, text(prop, src)).map(|s| match s {
                        Same::Global(g) => {
                            let mut e = vec![TextEdit::new(member.start_byte(), member.end_byte(), g)];
                            // The module's binding, read only here, goes with it.
                            let decl = model.symbol(sym).decls.first().and_then(|&(s, e)| root.descendant_for_byte_range(s, e));
                            let stmt = decl.and_then(|d| ancestor(d, &["import_statement", "lexical_declaration", "variable_declaration"]));
                            if only
                                && let Some(stmt) = stmt
                                && (stmt.kind() == "import_statement" && model.imports.iter().filter(|i| i.start >= stmt.start_byte() && i.end <= stmt.end_byte()).count() == 1
                                    || stmt.kind() != "import_statement" && named_children(stmt).len() == 1)
                            {
                                e.push(remove_statement(stmt, src));
                            }
                            e
                        }
                        Same::Member(mm) => vec![TextEdit::new(prop.start_byte(), prop.end_byte(), mm)],
                    });
                    report(member.start_byte(), member.end_byte(), format!("{}.{}", module_key(&m), text(prop, src)), instead, edits);
                }
            }
        }
    }
}

/// `node/hashbang`: a file `package.json`'s `bin` names starts with
/// `#!/usr/bin/env node`; any other file has no hashbang. Reads the nearest
/// `package.json` above the file (SR-ARCHITECTURE decision 15b); with none,
/// nothing is checked.
pub struct Hashbang;

const NODE_HASHBANG: &str = "#!/usr/bin/env node";

/// The nearest `package.json` at or above `path`'s folder: its folder and
/// its parsed text.
fn nearest_package(ctx: &NativeContext<'_>) -> Option<(String, Value)> {
    let mut dir = crate::resolve_path(ctx.file.path(), ".")?;
    loop {
        let manifest = if dir.is_empty() { "package.json".to_owned() } else { format!("{dir}/package.json") };
        if let Some(text) = ctx.file.read(&manifest) {
            return serde_json::from_str(&text).ok().map(|v| (dir, v));
        }
        if dir.is_empty() {
            return None;
        }
        dir = dir.rsplit_once('/').map(|(d, _)| d.to_owned()).unwrap_or_default();
    }
}

/// Whether `bin` (a path or a map of names to paths) names `path`.
fn is_bin(bin: Option<&Value>, package_dir: &str, path: &str) -> bool {
    let manifest = if package_dir.is_empty() { "package.json".to_owned() } else { format!("{package_dir}/package.json") };
    let names = |p: &str| crate::resolve_path(&manifest, p).is_some_and(|r| r == path);
    match bin {
        Some(Value::String(s)) => names(s),
        Some(Value::Object(m)) => m.values().filter_map(|v| v.as_str()).any(names),
        _ => false,
    }
}

impl NativeRule for Hashbang {
    fn id(&self) -> &'static str {
        "node/hashbang"
    }
    fn languages(&self) -> &'static [Language] {
        &[Language::Javascript, Language::Jsx]
    }
    fn kinds(&self) -> &'static [&'static str] {
        &["program"]
    }
    fn check(&self, _node: SyntaxNode<'_>, ctx: &NativeContext<'_>, out: &mut Vec<NativeFinding>) {
        let src = ctx.source;
        // A region (a `<script>`) is not the file `bin` names.
        if ctx.file.bytes().strip_prefix("\u{feff}".as_bytes()).unwrap_or(ctx.file.bytes()) != src.as_bytes() {
            return;
        }
        let Some((dir, manifest)) = nearest_package(ctx) else { return };
        let bin = is_bin(manifest.get("bin"), &dir, ctx.file.path());
        let first = src.split_inclusive('\n').next().unwrap_or("");
        let has = first.starts_with("#!");
        let line_end = first.trim_end_matches(['\n', '\r']).len();
        if bin && !has {
            out.push(NativeFinding {
                start: 0,
                end: 0,
                message: format!("`package.json` runs this file as a command, so it starts with `{NODE_HASHBANG}`"),
                edits: vec![TextEdit::new(0, 0, format!("{NODE_HASHBANG}\n"))],
            });
        } else if bin && has && first[..line_end].trim_end() != NODE_HASHBANG {
            out.push(NativeFinding {
                start: 0,
                end: line_end,
                message: format!("A command run by `package.json` starts with `{NODE_HASHBANG}`"),
                edits: vec![TextEdit::new(0, line_end, NODE_HASHBANG)],
            });
        } else if !bin && has {
            out.push(NativeFinding {
                start: 0,
                end: line_end,
                message: "`package.json`'s `bin` doesn't name this file, so it needs no hashbang".into(),
                edits: vec![TextEdit::new(0, first.len(), "")],
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    use std::sync::Arc;

    #[test]
    fn deprecated_apis() {
        let src = "import fs from 'node:fs';\nimport { isArray } from 'util';\nconst url = require('url');\nconst { createCipher } = require('crypto');\nconst d = require('domain');\nfs.exists(p, cb);\nfs.readFile(p, cb);\nurl.parse(s);\nnew Buffer(4);\nconst ok = Buffer.from('a');\n";
        let root = snipe_lang::parse(Language::Javascript, src);
        let model = snipe_semantic::build(Language::Javascript, &root, src);
        let mut data = BTreeMap::new();
        data.insert(
            "node/deprecated-api".to_owned(),
            Arc::new(serde_json::json!({ "fs": { "exists": "fs.stat" }, "util": { "isArray": "Array.isArray" }, "url": { "parse": "new URL()" }, "crypto": { "createCipher": "crypto.createCipheriv" }, "domain": { "*": "async_hooks" }, "globals": { "Buffer": "Buffer.from" } })),
        );
        let options = BTreeMap::new();
        let ctx = NativeContext { source: src, language: Language::Javascript, semantic: model.as_ref(), options: &options, data: &data, file: &crate::DetachedFile::default() };
        let mut out = Vec::new();
        NoDeprecatedApi.check(root.root(), &ctx, &mut out);
        let mut msgs: Vec<String> = out.into_iter().map(|f| f.message).collect();
        msgs.sort();
        assert_eq!(msgs, [
            "`Buffer()` is deprecated; use Buffer.from",
            "`crypto.createCipher` is deprecated; use crypto.createCipheriv",
            "`domain` is deprecated; use async_hooks",
            "`fs.exists` is deprecated; use fs.stat",
            "`url.parse` is deprecated; use new URL()",
            "`util.isArray` is deprecated; use Array.isArray",
        ]);
    }

    fn hashbang(path: &str, src: &str, files: &[(&str, &str)]) -> Vec<String> {
        let root = snipe_lang::parse(Language::Javascript, src);
        let (options, data) = (BTreeMap::new(), BTreeMap::new());
        let file = crate::MemoryFiles::new(path, src, files);
        let ctx = NativeContext { source: src, language: Language::Javascript, semantic: None, options: &options, data: &data, file: &file };
        let mut out = Vec::new();
        Hashbang.check(root.root(), &ctx, &mut out);
        out.into_iter().map(|f| f.edits.into_iter().map(|e| format!("{}..{} {:?}", e.start, e.end, e.text)).collect::<Vec<_>>().join(";")).collect()
    }

    #[test]
    fn hashbang_follows_bin() {
        let pkg = r#"{ "name": "x", "bin": { "x": "./bin/x.js" } }"#;
        let files = [("tools/package.json", pkg)];
        assert_eq!(hashbang("tools/bin/x.js", "run();\n", &files), ["0..0 \"#!/usr/bin/env node\\n\""]);
        assert!(hashbang("tools/bin/x.js", "#!/usr/bin/env node\nrun();\n", &files).is_empty());
        assert_eq!(hashbang("tools/bin/x.js", "#!/usr/bin/node\nrun();\n", &files), ["0..15 \"#!/usr/bin/env node\""]);
        assert_eq!(hashbang("tools/lib/y.js", "#!/usr/bin/env node\nrun();\n", &files), ["0..20 \"\""]);
        assert!(hashbang("tools/lib/y.js", "run();\n", &files).is_empty());
        // `bin` as a string, from a nested folder up to the root manifest.
        assert_eq!(hashbang("cli.js", "x;\n", &[("package.json", r#"{ "bin": "cli.js" }"#)]).len(), 1);
        // No package.json: nothing is known, nothing is reported.
        assert!(hashbang("a.js", "#!/usr/bin/env node\n", &[]).is_empty());
    }
}
