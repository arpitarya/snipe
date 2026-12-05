//! Native rules behind `py/recommended`'s flake8-bugbear ports (Ruff's
//! `B` rules): likely bugs and design problems a pattern can't see.

use crate::python_pyflakes::different_forks;
use crate::python_util::{
    call_args, decorator_target, decorators, hit, hit_fix, indent_at, is_docstring_stmt, is_empty_body, is_fstring, is_pure, is_string,
    kids, names_one_of, py_rule, qualified_name, starts_line, statements, string_value, unparen,
};
use crate::util::{children, text};
use crate::{NativeContext, NativeFinding};
use snipe_core::TextEdit;
use snipe_semantic::{ScopeKind, SemanticModel};
use std::collections::{BTreeMap, BTreeSet};
use tree_sitter::Node;

fn model<'a>(ctx: &'a NativeContext<'_>) -> Option<&'a SemanticModel> {
    ctx.semantic
}

/// The lines `start..end` (from the start of `start`'s line) with `by`
/// bytes of indentation taken off each: `None` when a line has less, or a
/// string spans lines (dedenting would change it).
fn dedented(src: &str, start: usize, end: usize, by: usize) -> Option<String> {
    let from = src[..start].rfind('\n').map_or(0, |i| i + 1);
    let chunk = &src[from..end];
    if chunk.contains("\"\"\"") || chunk.contains("'''") || chunk.contains('\\') {
        return None;
    }
    let mut out = Vec::new();
    for line in chunk.split('\n') {
        if line.trim().is_empty() {
            out.push("");
        } else if line.len() >= by && line[..by].trim().is_empty() {
            out.push(&line[by..]);
        } else {
            return None;
        }
    }
    Some(out.join("\n"))
}

/// A statement's whole lines: from its line's start to after its last line.
fn whole_stmt_lines(src: &str, start: usize, end: usize) -> (usize, usize) {
    let s = src[..start].rfind('\n').map_or(0, |i| i + 1);
    let e = src[end..].find('\n').map_or(src.len(), |i| end + i + 1);
    (s, e)
}

/// How the module names `name` of `module` (`abstractmethod` of `abc`),
/// and the edits importing it when it doesn't: added to a `from module
/// import …` there is, or a new `from module import name` above the first
/// statement that isn't a docstring or a `__future__` import. `None` when
/// the name is taken by something else.
fn imported_name(root: Node<'_>, m: &SemanticModel, src: &str, module: &str, name: &str) -> Option<(String, Vec<TextEdit>)> {
    let q = format!("{module}.{name}");
    for (k, ids) in &m.scopes[0].bindings {
        for &id in ids {
            if m.import_of(id).is_some() && m.imported_from(id, module, Some(name)) {
                return Some((k.clone(), Vec::new()));
            }
            if k == module && m.imported_from(id, module, None) {
                return Some((q.clone(), Vec::new()));
            }
        }
    }
    if m.scopes[0].bindings.contains_key(name) {
        return None;
    }
    let stmts = statements(root);
    for st in &stmts {
        if st.kind() == "import_from_statement"
            && st.child_by_field_name("module_name").is_some_and(|mn| text(mn, src) == module)
            && !kids(*st).iter().any(|c| c.kind() == "wildcard_import" || c.kind() == "comment")
            && !text(*st, src).contains('(')
        {
            return Some((name.to_owned(), vec![TextEdit::insert(st.end_byte(), format!(", {name}"))]));
        }
    }
    let first = stmts.iter().enumerate().find(|(i, x)| !(x.kind() == "future_import_statement" || (*i == 0 && is_docstring_stmt(**x)) || x.kind() == "comment")).map(|(_, x)| *x)?;
    if !starts_line(src, first.start_byte()) || first.start_byte() != src[..first.start_byte()].rfind('\n').map_or(0, |i| i + 1) {
        return None;
    }
    Some((name.to_owned(), vec![TextEdit::insert(first.start_byte(), format!("from {module} import {name}\n"))]))
}

fn unary_prefix_increment(n: Node<'_>, ctx: &NativeContext<'_>, out: &mut Vec<NativeFinding>) {
    let (Some(op), Some(arg)) = (n.child_by_field_name("operator"), n.child_by_field_name("argument")) else { return };
    let op = text(op, ctx.source);
    if (op == "+" || op == "-")
        && arg.kind() == "unary_operator"
        && arg.child_by_field_name("operator").is_some_and(|o| text(o, ctx.source) == op)
        && n.parent().is_none_or(|p| p.kind() != "unary_operator" || p.child_by_field_name("operator").is_none_or(|o| text(o, ctx.source) != op))
    {
        let what = if op == "+" { "increment" } else { "decrement" };
        let src = ctx.source;
        let target = arg.child_by_field_name("argument");
        // A statement: `x += 1` (or `-=`) or deleted; inside an expression,
        // the two signs dropped. `++x` is a no-op today, but `__pos__` may
        // not be (Decimal), so none is automatic.
        let edits = match (n.parent().filter(|p| p.kind() == "expression_statement" && p.named_child_count() == 1), target) {
            (Some(stmt), Some(t)) => {
                let mut choices = Vec::new();
                if matches!(t.kind(), "identifier" | "attribute" | "subscript") {
                    choices.push(crate::choice(what, false, vec![TextEdit::new(n.start_byte(), n.end_byte(), format!("{} {op}= 1", text(t, src)))]));
                }
                if let Some(del) = crate::python_util::remove_stmt(stmt, src) {
                    choices.push(crate::choice("delete", false, del));
                }
                crate::choice_edits(choices)
            }
            (None, Some(t)) => vec![TextEdit::new(n.start_byte(), n.end_byte(), text(t, src))],
            _ => Vec::new(),
        };
        out.push(hit_fix(n, format!("Python has no `{op}{op}` {what} operator; this applies unary `{op}` twice"), edits));
    }
}
py_rule!(UnaryPrefixIncrementDecrement, "py/unary-prefix-increment", ["unary_operator"], false, unary_prefix_increment);

fn assignment_to_os_environ(n: Node<'_>, ctx: &NativeContext<'_>, out: &mut Vec<NativeFinding>) {
    let Some(m) = model(ctx) else { return };
    let Some(left) = n.child_by_field_name("left") else { return };
    if left.kind() == "attribute" && names_one_of(left, m, ctx.source, &["os.environ"]) {
        // Replace the environment (clear, then update) or add to it; either
        // now changes the real process environment.
        let src = ctx.source;
        let edits = match (n.child_by_field_name("right"), n.parent()) {
            (Some(v), Some(stmt)) if stmt.kind() == "expression_statement" && n.child_by_field_name("type").is_none() && v.kind() != "assignment" && starts_line(src, n.start_byte()) => {
                let (env, val) = (text(left, src), text(v, src));
                let indent = indent_at(src, n.start_byte());
                crate::choice_edits(vec![
                    crate::choice("replace", false, vec![TextEdit::new(n.start_byte(), n.end_byte(), format!("{env}.clear()\n{indent}{env}.update({val})"))]),
                    crate::choice("update", false, vec![TextEdit::new(n.start_byte(), n.end_byte(), format!("{env}.update({val})"))]),
                ])
            }
            _ => Vec::new(),
        };
        out.push(hit_fix(left, "Assigning to `os.environ` replaces the mapping but doesn't change the process environment", edits));
    }
}
py_rule!(AssignmentToOsEnviron, "py/assignment-to-os-environ", ["assignment"], true, assignment_to_os_environ);

fn builtin_call<'t>(n: Node<'t>, ctx: &NativeContext<'_>, names: &[&str]) -> Option<String> {
    let f = n.child_by_field_name("function")?;
    let q = qualified_name(f, model(ctx)?, ctx.source)?;
    names.iter().find(|x| q == format!("builtins.{x}")).map(|x| x.to_string())
}

fn unreliable_callable_check(n: Node<'_>, ctx: &NativeContext<'_>, out: &mut Vec<NativeFinding>) {
    let Some(name) = builtin_call(n, ctx, &["hasattr", "getattr"]) else { return };
    let args = call_args(n, ctx.source);
    if args.positional.len() < 2 || string_value(args.positional[1], ctx.source).as_deref() != Some("__call__") {
        return;
    }
    let edits = if name == "hasattr" && args.positional.len() == 2 && args.keywords.is_empty() && !args.starred {
        vec![TextEdit::new(n.start_byte(), n.end_byte(), format!("callable({})", text(args.positional[0], ctx.source)))]
    } else {
        Vec::new()
    };
    out.push(hit_fix(n, "Test for a callable with `callable(x)`; checking for `__call__` is unreliable", edits));
}
py_rule!(UnreliableCallableCheck, "py/unreliable-callable-check", ["call"], true, unreliable_callable_check);

fn strip_with_multi_characters(n: Node<'_>, ctx: &NativeContext<'_>, out: &mut Vec<NativeFinding>) {
    let Some(f) = n.child_by_field_name("function").filter(|f| f.kind() == "attribute") else { return };
    let method = f.child_by_field_name("attribute").map(|a| text(a, ctx.source)).unwrap_or("");
    if !matches!(method, "strip" | "lstrip" | "rstrip") {
        return;
    }
    let args = call_args(n, ctx.source);
    if args.positional.len() != 1 || !args.keywords.is_empty() {
        return;
    }
    let Some(v) = string_value(args.positional[0], ctx.source) else { return };
    let chars: Vec<char> = v.chars().collect();
    let unique: BTreeSet<char> = chars.iter().copied().collect();
    if chars.len() > 1 && unique.len() != chars.len() {
        // `removeprefix`/`removesuffix` (Python 3.9+), what a repeated
        // character suggests was meant; or the set without repeats, which
        // strips the same.
        let src = ctx.source;
        let arg = args.positional[0];
        let raw = text(arg, src);
        let mut choices = Vec::new();
        let affix = match method {
            "lstrip" => Some("removeprefix"),
            "rstrip" => Some("removesuffix"),
            _ => None,
        };
        if let (Some(a), Some(attr)) = (affix, f.child_by_field_name("attribute")) {
            choices.push(crate::choice(a, false, vec![TextEdit::new(attr.start_byte(), attr.end_byte(), a)]));
        }
        let quote = raw.chars().find(|c| *c == '"' || *c == '\'');
        if let Some(q) = quote.filter(|_| arg.kind() == "string" && !raw.contains('\\') && raw.starts_with(['"', '\'']) && !raw.starts_with("\"\"\"") && !raw.starts_with("'''")) {
            let mut seen = BTreeSet::new();
            let set: String = chars.iter().filter(|c| seen.insert(**c)).collect();
            choices.push(crate::choice("deduplicate", false, vec![TextEdit::new(arg.start_byte(), arg.end_byte(), format!("{q}{set}{q}"))]));
        }
        out.push(hit_fix(n, format!("`.{method}()` removes a set of characters, not a prefix or suffix; the repeated characters suggest a string was meant"), crate::choice_edits(choices)));
    }
}
py_rule!(StripWithMultiCharacters, "py/strip-with-multi-characters", ["call"], false, strip_with_multi_characters);

const MUTABLE_CALLS: &[&str] = &[
    "builtins.list", "builtins.dict", "builtins.set", "builtins.bytearray", "collections.Counter", "collections.OrderedDict",
    "collections.defaultdict", "collections.deque",
];

const IMMUTABLE_CALLS: &[&str] = &[
    "builtins.tuple", "builtins.frozenset", "builtins.bool", "builtins.bytes", "builtins.complex", "builtins.float", "builtins.int",
    "builtins.str", "builtins.range", "datetime.date", "datetime.datetime", "datetime.timedelta", "datetime.time", "decimal.Decimal",
    "fractions.Fraction", "operator.attrgetter", "operator.itemgetter", "operator.methodcaller", "pathlib.Path", "types.MappingProxyType",
    "re.compile",
];

fn is_mutable(n: Node<'_>, ctx: &NativeContext<'_>) -> bool {
    let n = unparen(n);
    match n.kind() {
        "list" | "dictionary" | "set" | "list_comprehension" | "dictionary_comprehension" | "set_comprehension" => true,
        "call" => model(ctx).is_some_and(|m| n.child_by_field_name("function").is_some_and(|f| names_one_of(f, m, ctx.source, MUTABLE_CALLS))),
        _ => false,
    }
}

fn extra_immutable(ctx: &NativeContext<'_>) -> Vec<String> {
    ctx.options.get("extend_immutable_calls").and_then(|v| v.as_array()).into_iter().flatten().filter_map(|v| v.as_str().map(str::to_owned)).collect()
}

/// Calls in a default value, outside lambdas, that are neither mutable
/// constructors nor known to return immutable values.
fn suspicious_calls<'t>(n: Node<'t>, ctx: &NativeContext<'_>, extra: &[String], out: &mut Vec<Node<'t>>) {
    match n.kind() {
        "lambda" => {}
        "call" => {
            let Some(m) = model(ctx) else { return };
            let f = n.child_by_field_name("function");
            let q = f.and_then(|f| qualified_name(f, m, ctx.source));
            let shown = f.map(|f| text(f, ctx.source).to_owned()).unwrap_or_default();
            let immutable = q.as_deref().is_some_and(|q| IMMUTABLE_CALLS.contains(&q))
                || extra.iter().any(|e| q.as_deref() == Some(e.as_str()) || *e == shown);
            if is_mutable(n, ctx) || immutable {
                for c in kids(n) {
                    suspicious_calls(c, ctx, extra, out);
                }
            } else {
                out.push(n);
            }
        }
        _ => {
            for c in kids(n) {
                suspicious_calls(c, ctx, extra, out);
            }
        }
    }
}

fn defaults<'t>(def: Node<'t>) -> Vec<(Node<'t>, Node<'t>, Node<'t>)> {
    let mut out = Vec::new();
    if let Some(params) = def.child_by_field_name("parameters") {
        for p in kids(params) {
            if matches!(p.kind(), "default_parameter" | "typed_default_parameter")
                && let (Some(name), Some(value)) = (p.child_by_field_name("name"), p.child_by_field_name("value"))
            {
                out.push((p, name, value));
            }
        }
    }
    out
}

/// Where to insert statements at the start of a function body: after its
/// docstring, at the start of a line.
fn body_insertion(def: Node<'_>, src: &str) -> Option<(usize, String)> {
    let body = def.child_by_field_name("body")?;
    let stmts = statements(body);
    let first = *stmts.first()?;
    if !starts_line(src, first.start_byte()) {
        return None;
    }
    let indent = indent_at(src, first.start_byte());
    let anchor = if is_docstring_stmt(first) {
        match stmts.get(1) {
            Some(s) => *s,
            None => {
                let end = first.end_byte();
                let line_end = src[end..].find('\n').map(|i| end + i + 1)?;
                return Some((line_end, indent));
            }
        }
    } else {
        first
    };
    let line_start = src[..anchor.start_byte()].rfind('\n').map(|i| i + 1).unwrap_or(0);
    Some((line_start, indent))
}

fn mutable_argument_default(n: Node<'_>, ctx: &NativeContext<'_>, out: &mut Vec<NativeFinding>) {
    let src = ctx.source;
    for (p, name, value) in defaults(n) {
        if !is_mutable(value, ctx) {
            continue;
        }
        let mut edits = Vec::new();
        let mut names = Vec::new();
        loaded_names(value, &mut names);
        let self_reference = names.iter().any(|x| text(*x, src) == text(name, src));
        if p.kind() == "default_parameter"
            && !self_reference
            && !text(value, src).contains('\n')
            && let Some((at, indent)) = body_insertion(n, src)
        {
            let nm = text(name, src);
            edits.push(TextEdit::new(value.start_byte(), value.end_byte(), "None"));
            edits.push(TextEdit::new(at, at, format!("{indent}if {nm} is None:\n{indent}    {nm} = {}\n", text(value, src))));
        }
        out.push(hit_fix(value, "A mutable default is created once and shared by every call; default to `None` and create it in the body", edits));
    }
}
py_rule!(MutableArgumentDefault, "py/no-mutable-default", ["function_definition"], true, mutable_argument_default);

fn function_call_in_default_argument(n: Node<'_>, ctx: &NativeContext<'_>, out: &mut Vec<NativeFinding>) {
    let extra = extra_immutable(ctx);
    let src = ctx.source;
    for (p, name, value) in defaults(n) {
        let mut calls = Vec::new();
        suspicious_calls(value, ctx, &extra, &mut calls);
        let whole = calls.len() == 1 && unparen(value).id() == calls[0].id() && !text(value, src).contains('\n');
        for c in calls {
            let f = c.child_by_field_name("function").map(|f| text(f, ctx.source)).unwrap_or("");
            // `None` and the call in the body (it runs on every call, as was
            // likely meant), or the call as a module constant (it runs once,
            // as now, and says so).
            let mut choices = Vec::new();
            if whole {
                let nm = text(name, src);
                if p.kind() == "default_parameter"
                    && let Some((at, indent)) = body_insertion(n, src)
                {
                    choices.push(crate::choice(
                        "None default",
                        false,
                        vec![TextEdit::new(value.start_byte(), value.end_byte(), "None"), TextEdit::insert(at, format!("{indent}if {nm} is None:\n{indent}    {nm} = {}\n", text(value, src)))],
                    ));
                }
                let stmt = n.parent().filter(|d| d.kind() == "decorated_definition").unwrap_or(n);
                let func = n.child_by_field_name("name").map(|x| text(x, src)).unwrap_or("");
                let constant = format!("_{}_{}_DEFAULT", func.to_ascii_uppercase(), nm.to_ascii_uppercase());
                let free = model(ctx).is_some_and(|m| !m.symbols.iter().any(|s| s.name == constant));
                if stmt.parent().is_some_and(|x| x.kind() == "module") && free && starts_line(src, stmt.start_byte()) {
                    choices.push(crate::choice(
                        "module constant",
                        false,
                        vec![TextEdit::insert(stmt.start_byte(), format!("{constant} = {}\n\n\n", text(value, src))), TextEdit::new(value.start_byte(), value.end_byte(), constant.clone())],
                    ));
                }
            }
            out.push(hit_fix(c, format!("`{f}()` runs once, when the function is defined, not on every call"), crate::choice_edits(choices)));
        }
    }
}
py_rule!(FunctionCallInDefaultArgument, "py/function-call-in-default-argument", ["function_definition"], true, function_call_in_default_argument);

fn mutable_contextvar_default(n: Node<'_>, ctx: &NativeContext<'_>, out: &mut Vec<NativeFinding>) {
    let Some(m) = model(ctx) else { return };
    let Some(f) = n.child_by_field_name("function") else { return };
    if !names_one_of(f, m, ctx.source, &["contextvars.ContextVar"]) {
        return;
    }
    let Some(default) = call_args(n, ctx.source).keyword("default") else { return };
    let mut calls = Vec::new();
    suspicious_calls(default, ctx, &extra_immutable(ctx), &mut calls);
    if is_mutable(default, ctx) || !calls.is_empty() {
        // Its immutable twin: a list a tuple, a set a frozenset. Code that
        // changes the value in place stops working, so it is a suggestion;
        // a dict or a computed value is manual.
        let src = ctx.source;
        let d = unparen(default);
        let inner = |n: Node<'_>| &src[n.start_byte() + 1..n.end_byte() - 1];
        let new = match d.kind() {
            "list" if kids(d).iter().all(|c| c.kind() != "comment") => {
                let items = kids(d);
                let trailing = children(d).iter().rev().nth(1).is_some_and(|c| c.kind() == ",");
                Some(if items.len() == 1 && !trailing { format!("({},)", inner(d)) } else { format!("({})", inner(d)) })
            }
            "set" => Some(format!("frozenset({})", text(d, src))),
            "list_comprehension" => Some(format!("tuple({})", inner(d))),
            "set_comprehension" => Some(format!("frozenset({})", inner(d))),
            "call" if calls.is_empty() => {
                let f = d.child_by_field_name("function").map(|f| text(f, src));
                match f {
                    Some("list") => Some(format!("tuple{}", d.child_by_field_name("arguments").map(|a| text(a, src)).unwrap_or("()"))),
                    Some("set") => Some(format!("frozenset{}", d.child_by_field_name("arguments").map(|a| text(a, src)).unwrap_or("()"))),
                    _ => None,
                }
            }
            _ => None,
        };
        let edits = new.map(|t| vec![TextEdit::new(d.start_byte(), d.end_byte(), t)]).unwrap_or_default();
        out.push(hit_fix(default, "A `ContextVar` default is shared by every context; don't make it mutable or computed", edits));
    }
}
py_rule!(MutableContextvarDefault, "py/mutable-contextvar-default", ["call"], true, mutable_contextvar_default);

fn target_names<'t>(n: Node<'t>, out: &mut Vec<Node<'t>>) {
    match n.kind() {
        "identifier" => out.push(n),
        "pattern_list" | "tuple_pattern" | "list_pattern" | "tuple" | "list" | "parenthesized_expression" | "list_splat_pattern"
        | "list_splat" => {
            for c in kids(n) {
                target_names(c, out);
            }
        }
        _ => {}
    }
}

fn unused_loop_control_variable(n: Node<'_>, ctx: &NativeContext<'_>, out: &mut Vec<NativeFinding>) {
    let Some(m) = model(ctx) else { return };
    let (Some(left), Some(body)) = (n.child_by_field_name("left"), n.child_by_field_name("body")) else { return };
    let mut names = Vec::new();
    target_names(left, &mut names);
    for id in names {
        let name = text(id, ctx.source);
        if name.starts_with('_') {
            continue;
        }
        let Some(sym) = m.declared_at(id.start_byte()) else { continue };
        let s = m.symbol(sym);
        let refs: Vec<_> = s.refs.iter().map(|&r| &m.references[r]).filter(|r| r.read).collect();
        if refs.iter().any(|r| body.start_byte() <= r.start && r.start < body.end_byte()) {
            continue;
        }
        let edits = if refs.is_empty() && s.decls.len() == 1 {
            vec![TextEdit::new(id.start_byte(), id.end_byte(), format!("_{name}"))]
        } else {
            Vec::new()
        };
        out.push(hit_fix(id, format!("The loop variable `{name}` is not used in the loop body; name it `_{name}`"), edits));
    }
}
py_rule!(UnusedLoopControlVariable, "py/unused-loop-control-variable", ["for_statement"], true, unused_loop_control_variable);

const KEYWORDS: &[&str] = &[
    "False", "None", "True", "and", "as", "assert", "async", "await", "break", "class", "continue", "def", "del", "elif", "else", "except",
    "finally", "for", "from", "global", "if", "import", "in", "is", "lambda", "nonlocal", "not", "or", "pass", "raise", "return", "try",
    "while", "with", "yield",
];

fn plain_attribute_name(n: Node<'_>, src: &str) -> Option<String> {
    if n.kind() != "string" || is_fstring(n, src) {
        return None;
    }
    let v = string_value(n, src)?;
    let ident = v.chars().next().is_some_and(|c| c.is_alphabetic() || c == '_') && v.chars().all(|c| c.is_alphanumeric() || c == '_');
    let mangled = v.starts_with("__") && !v.ends_with("__");
    (ident && !mangled && !KEYWORDS.contains(&v.as_str()) && v.is_ascii()).then_some(v)
}

fn as_object(n: Node<'_>, src: &str) -> String {
    let t = text(n, src);
    match n.kind() {
        "identifier" | "attribute" | "call" | "subscript" | "parenthesized_expression" | "string" | "list" | "dictionary" | "tuple" => {
            t.to_owned()
        }
        _ => format!("({t})"),
    }
}

fn getattr_with_constant(n: Node<'_>, ctx: &NativeContext<'_>, out: &mut Vec<NativeFinding>) {
    if builtin_call(n, ctx, &["getattr"]).is_none() {
        return;
    }
    let src = ctx.source;
    let args = call_args(n, src);
    if args.positional.len() != 2 || !args.keywords.is_empty() || args.starred {
        return;
    }
    let Some(attr) = plain_attribute_name(args.positional[1], src) else { return };
    let repl = format!("{}.{attr}", as_object(args.positional[0], src));
    out.push(hit_fix(n, format!("Write `{repl}`; `getattr` with a constant name is no safer"), vec![TextEdit::new(n.start_byte(), n.end_byte(), repl)]));
}
py_rule!(GetAttrWithConstant, "py/getattr-with-constant", ["call"], true, getattr_with_constant);

fn setattr_with_constant(n: Node<'_>, ctx: &NativeContext<'_>, out: &mut Vec<NativeFinding>) {
    if builtin_call(n, ctx, &["setattr"]).is_none() || n.parent().is_none_or(|p| p.kind() != "expression_statement") {
        return;
    }
    let src = ctx.source;
    let args = call_args(n, src);
    if args.positional.len() != 3 || !args.keywords.is_empty() || args.starred {
        return;
    }
    let Some(attr) = plain_attribute_name(args.positional[1], src) else { return };
    let repl = format!("{}.{attr} = {}", as_object(args.positional[0], src), text(args.positional[2], src));
    out.push(hit_fix(n, format!("Write `{repl}`; `setattr` with a constant name is no safer"), vec![TextEdit::new(n.start_byte(), n.end_byte(), repl)]));
}
py_rule!(SetAttrWithConstant, "py/setattr-with-constant", ["call"], true, setattr_with_constant);

fn assert_false(n: Node<'_>, ctx: &NativeContext<'_>, out: &mut Vec<NativeFinding>) {
    let items = kids(n);
    let Some(first) = items.first().filter(|f| f.kind() == "false") else { return };
    let msg = items.get(1).map(|m| text(*m, ctx.source)).unwrap_or("");
    let edits = vec![TextEdit::new(n.start_byte(), n.end_byte(), format!("raise AssertionError({msg})"))];
    out.push(hit_fix(*first, "`python -O` removes `assert False`; raise `AssertionError` instead", edits));
}
py_rule!(AssertFalse, "py/assert-false", ["assert_statement"], false, assert_false);

fn jump_statement_in_finally(n: Node<'_>, ctx: &NativeContext<'_>, out: &mut Vec<NativeFinding>) {
    let is_return = n.kind() == "return_statement";
    let mut cur = n;
    while let Some(p) = cur.parent() {
        match p.kind() {
            "function_definition" | "lambda" | "class_definition" => return,
            "for_statement" | "while_statement" if !is_return && p.child_by_field_name("body") == Some(cur) => return,
            "finally_clause" => {
                let kw = text(n, ctx.source).split_whitespace().next().unwrap_or("return");
                let edits = finally_jump_move(n, p, ctx.source).unwrap_or_default();
                out.push(hit_fix(n, format!("`{kw}` in a `finally` block silently discards any exception being raised"), edits));
                return;
            }
            _ => {}
        }
        cur = p;
    }
}
/// The `return`, `break` or `continue` ending a `finally` block, moved to
/// right after its `try`: an exception now propagates instead of being
/// swallowed, which is the fix and a change. The `finally` goes when the
/// jump was all it held and a handler stays; otherwise `pass` takes its
/// place. Only for the block's last statement, directly in it.
fn finally_jump_move(n: Node<'_>, fin: Node<'_>, src: &str) -> Option<Vec<TextEdit>> {
    let block = n.parent().filter(|b| b.kind() == "block" && b.parent().is_some_and(|f| f.id() == fin.id()))?;
    let stmts = statements(block);
    if stmts.last().map(|l| l.id()) != Some(n.id()) || text(n, src).contains('\n') || !starts_line(src, n.start_byte()) {
        return None;
    }
    let try_ = fin.parent().filter(|t| t.kind() == "try_statement")?;
    let (_, try_end) = whole_stmt_lines(src, try_.start_byte(), try_.end_byte());
    if !src[try_.end_byte()..try_end].trim().is_empty() || !starts_line(src, try_.start_byte()) {
        return None;
    }
    let indent = indent_at(src, try_.start_byte());
    let mut edits = if stmts.len() == 1 && kids(try_).iter().any(|c| c.kind() == "except_clause") {
        let (a, b) = whole_stmt_lines(src, fin.start_byte(), fin.end_byte());
        vec![TextEdit::delete(a, b)]
    } else {
        crate::python_util::remove_stmt(n, src)?
    };
    edits.push(TextEdit::insert(try_end, format!("{indent}{}\n", text(n, src))));
    Some(edits)
}

py_rule!(JumpStatementInFinally, "py/jump-statement-in-finally", ["return_statement", "break_statement", "continue_statement"], false, jump_statement_in_finally);

/// The exception expression of an `except` clause (without `as`).
fn handler_type(h: Node<'_>) -> Option<Node<'_>> {
    let first = *kids(h).first()?;
    match first.kind() {
        "block" => None,
        "as_pattern" => first.named_child(0),
        _ => Some(first),
    }
}

fn redundant_tuple_in_exception_handler(n: Node<'_>, ctx: &NativeContext<'_>, out: &mut Vec<NativeFinding>) {
    let Some(t) = handler_type(n) else { return };
    if t.kind() != "tuple" {
        return;
    }
    let items = kids(t);
    if let [only] = items[..]
        && only.kind() != "list_splat"
    {
        out.push(hit_fix(t, "A one-element tuple in `except` is redundant", vec![TextEdit::new(t.start_byte(), t.end_byte(), text(only, ctx.source))]));
    }
}
py_rule!(RedundantTupleInExceptionHandler, "py/redundant-tuple-in-exception-handler", ["except_clause"], false, redundant_tuple_in_exception_handler);

fn norm(n: Node<'_>, src: &str) -> String {
    text(n, src).split_whitespace().collect()
}

fn duplicate_handler_exception(n: Node<'_>, ctx: &NativeContext<'_>, out: &mut Vec<NativeFinding>) {
    let src = ctx.source;
    let Some(t) = handler_type(n).filter(|t| t.kind() == "tuple") else { return };
    let items = kids(t);
    if items.iter().any(|i| i.kind() == "list_splat") {
        return;
    }
    let mut seen: Vec<String> = Vec::new();
    let mut keep: Vec<&str> = Vec::new();
    let mut dups = Vec::new();
    for i in &items {
        let k = norm(*i, src);
        if seen.contains(&k) {
            dups.push(text(*i, src).to_owned());
        } else {
            seen.push(k);
            keep.push(text(*i, src));
        }
    }
    if dups.is_empty() {
        return;
    }
    let repl = if keep.len() == 1 { keep[0].to_owned() } else { format!("({})", keep.join(", ")) };
    out.push(hit_fix(t, format!("`{}` is listed more than once in this handler", dups[0]), vec![TextEdit::new(t.start_byte(), t.end_byte(), repl)]));
}
py_rule!(DuplicateHandlerException, "py/duplicate-handler-exception", ["except_clause"], false, duplicate_handler_exception);

fn useless_comparison(n: Node<'_>, ctx: &NativeContext<'_>, out: &mut Vec<NativeFinding>) {
    if let Some(e) = n.named_child(0)
        && n.named_child_count() == 1
        && e.kind() == "comparison_operator"
    {
        // An assignment (`==` written for `=`), an assert, or nothing:
        // each changes what runs.
        let src = ctx.source;
        let mut choices = Vec::new();
        let ops: Vec<Node> = children(e).into_iter().filter(|c| !c.is_named()).collect();
        let operands = kids(e);
        if let ([op], [l, _]) = (&ops[..], &operands[..])
            && text(*op, src) == "=="
            && matches!(l.kind(), "identifier" | "attribute" | "subscript")
        {
            choices.push(crate::choice("assign", false, vec![TextEdit::new(op.start_byte(), op.end_byte(), "=")]));
        }
        if starts_line(src, n.start_byte()) {
            choices.push(crate::choice("assert", false, vec![TextEdit::insert(n.start_byte(), "assert ")]));
        }
        if let Some(del) = crate::python_util::remove_stmt(n, src) {
            choices.push(crate::choice("delete", false, del));
        }
        out.push(hit_fix(e, "This comparison's result is thrown away; did you mean `=` or `assert`?", crate::choice_edits(choices)));
    }
}
py_rule!(UselessComparison, "py/useless-comparison", ["expression_statement"], false, useless_comparison);

fn raise_literal(n: Node<'_>, ctx: &NativeContext<'_>, out: &mut Vec<NativeFinding>) {
    if let Some(e) = kids(n).first().map(|e| unparen(*e))
        && matches!(e.kind(), "string" | "concatenated_string" | "integer" | "float" | "true" | "false")
    {
        // Wrapped in `RuntimeError`: it raised `TypeError` before, so a
        // handler for that no longer catches it.
        let edits = vec![TextEdit::new(e.start_byte(), e.end_byte(), format!("RuntimeError({})", text(e, ctx.source)))];
        out.push(hit_fix(e, "Only exceptions can be raised; raising a literal is a `TypeError`", edits));
    }
}
py_rule!(RaiseLiteral, "py/raise-literal", ["raise_statement"], false, raise_literal);

fn assert_raises_exception(n: Node<'_>, ctx: &NativeContext<'_>, out: &mut Vec<NativeFinding>) {
    let Some(m) = model(ctx) else { return };
    let src = ctx.source;
    let Some(v) = n.child_by_field_name("value") else { return };
    let call = if v.kind() == "as_pattern" { v.named_child(0) } else { Some(v) };
    let Some(call) = call.filter(|c| c.kind() == "call") else { return };
    let Some(f) = call.child_by_field_name("function") else { return };
    let ft = text(f, src);
    let args = call_args(call, src);
    let Some(first) = args.positional.first() else { return };
    let blind = names_one_of(*first, m, src, &["builtins.Exception", "builtins.BaseException"]);
    if !blind {
        return;
    }
    let is_unittest = f.kind() == "attribute" && f.child_by_field_name("attribute").is_some_and(|a| text(a, src) == "assertRaises");
    let is_pytest = ft == "pytest.raises" || qualified_name(f, m, src).as_deref() == Some("pytest.raises");
    if (is_unittest && args.positional.len() == 1) || (is_pytest && args.keyword("match").is_none()) {
        out.push(hit(call, format!("`{}` passes for any error at all; assert the specific exception", text(*first, src))));
    }
}
py_rule!(AssertRaisesException, "py/assert-raises-exception", ["with_item"], true, assert_raises_exception);

fn attribute_chain(n: Node<'_>) -> bool {
    match n.kind() {
        "identifier" => true,
        "attribute" => n.child_by_field_name("object").is_some_and(attribute_chain),
        _ => false,
    }
}

fn useless_expression(n: Node<'_>, _ctx: &NativeContext<'_>, out: &mut Vec<NativeFinding>) {
    let parts = kids(n);
    if parts.len() > 1 {
        // `a.b, c.d` on its own: a tuple statement.
        if parts.iter().all(|c| is_pure(*c) || attribute_chain(*c)) {
            out.push(NativeFinding { start: n.start_byte(), end: n.end_byte(), message: "This expression does nothing; assign it, use it, or remove it".into(), edits: Vec::new() });
        }
        return;
    }
    let Some(e) = parts.first().copied() else { return };
    let inner = unparen(e);
    let flagged = match inner.kind() {
        "string" | "concatenated_string" | "ellipsis" | "comparison_operator" => false,
        "attribute" => attribute_chain(inner),
        "tuple" | "expression_list" => kids(inner).iter().all(|c| is_pure(*c) || attribute_chain(*c)),
        "binary_operator" => {
            let lit = |x: Option<Node<'_>>| x.is_some_and(|x| matches!(unparen(x).kind(), "integer" | "float"));
            lit(inner.child_by_field_name("left")) && lit(inner.child_by_field_name("right"))
        }
        _ => is_pure(inner),
    };
    if flagged {
        // Deleted, or returned when it ends a function; an attribute read
        // can run a property, so neither is automatic.
        let src = _ctx.source;
        let mut choices = Vec::new();
        if let Some(del) = crate::python_util::remove_stmt(n, src) {
            choices.push(crate::choice("delete", false, del));
        }
        let ends_function = n.parent().filter(|b| b.kind() == "block").is_some_and(|b| {
            b.parent().is_some_and(|d| d.kind() == "function_definition") && statements(b).last().map(|l| l.id()) == Some(n.id())
        });
        if ends_function {
            choices.push(crate::choice("return", false, vec![TextEdit::insert(n.start_byte(), "return ")]));
        }
        out.push(hit_fix(e, "This expression does nothing; assign it, use it, or remove it", crate::choice_edits(choices)));
    }
}
py_rule!(UselessExpression, "py/useless-expression", ["expression_statement"], false, useless_expression);

/// The class a function is defined directly in, if it is a method.
fn method_class(def: Node<'_>) -> Option<Node<'_>> {
    let mut p = def.parent()?;
    if p.kind() == "decorated_definition" {
        p = p.parent()?;
    }
    if p.kind() != "block" {
        return None;
    }
    p.parent().filter(|c| c.kind() == "class_definition")
}

fn cached_instance_method(n: Node<'_>, ctx: &NativeContext<'_>, out: &mut Vec<NativeFinding>) {
    let Some(m) = model(ctx) else { return };
    if method_class(n).is_none() {
        return;
    }
    let decs = decorators(n);
    let static_or_class = decs.iter().any(|d| {
        let t = decorator_target(*d);
        names_one_of(t, m, ctx.source, &["builtins.staticmethod", "builtins.classmethod"]) || matches!(text(t, ctx.source), "staticmethod" | "classmethod")
    });
    if static_or_class {
        return;
    }
    let first = decs.first().copied();
    for d in decs {
        if names_one_of(decorator_target(d), m, ctx.source, &["functools.lru_cache", "functools.cache"]) {
            // A method that never reads `self` becomes a `staticmethod`: the
            // cache is then shared by every instance, and a subclass's
            // override no longer replaces it for calls through the base.
            let src = ctx.source;
            let edits = (|| {
                let params = n.child_by_field_name("parameters")?;
                let p0 = *kids(params).first()?;
                if p0.kind() != "identifier" || text(params, src).contains('\n') {
                    return None;
                }
                let me = text(p0, src);
                let body = n.child_by_field_name("body").map(|b| text(b, src))?;
                if body.split(|c: char| !(c.is_alphanumeric() || c == '_')).any(|w| w == me) || ["locals(", "vars(", "eval(", "exec(", "super("].iter().any(|w| body.contains(w)) {
                    return None;
                }
                // The `@` of the first decorator.
                let at = src[..first?.start_byte() + 1].rfind('@')?;
                Some(vec![TextEdit::insert(at, format!("@staticmethod\n{}", indent_at(src, at))), crate::util::remove_list_item(p0, src)])
            })()
            .unwrap_or_default();
            out.push(hit_fix(d, "Caching a method keeps every `self` alive in the cache; cache a function or a `staticmethod` instead", edits));
        }
    }
}
py_rule!(CachedInstanceMethod, "py/cached-instance-method", ["function_definition"], true, cached_instance_method);

/// Identifiers loaded in an expression, not entering nested scopes.
fn loaded_names<'t>(n: Node<'t>, out: &mut Vec<Node<'t>>) {
    match n.kind() {
        "identifier" => out.push(n),
        "lambda" | "list_comprehension" | "set_comprehension" | "dictionary_comprehension" | "generator_expression" => {}
        "attribute" => {
            if let Some(o) = n.child_by_field_name("object") {
                loaded_names(o, out);
            }
        }
        "keyword_argument" => {
            if let Some(v) = n.child_by_field_name("value") {
                loaded_names(v, out);
            }
        }
        _ => {
            for c in kids(n) {
                loaded_names(c, out);
            }
        }
    }
}

fn loop_variable_overrides_iterator(n: Node<'_>, ctx: &NativeContext<'_>, out: &mut Vec<NativeFinding>) {
    let (Some(left), Some(right)) = (n.child_by_field_name("left"), n.child_by_field_name("right")) else { return };
    let mut targets = Vec::new();
    target_names(left, &mut targets);
    let mut used = Vec::new();
    loaded_names(right, &mut used);
    let used: BTreeSet<&str> = used.iter().map(|u| text(*u, ctx.source)).collect();
    for t in targets {
        let name = text(t, ctx.source);
        if used.contains(name) {
            // Renamed in the loop: the singular of the name, else
            // `<name>_item` (`auto` where `loop_rename` proves it).
            let new = match name.strip_suffix('s') {
                Some(one) if one.len() > 1 && !one.ends_with('s') => one.to_owned(),
                _ => format!("{name}_item"),
            };
            let edits = model(ctx).and_then(|m| m.declared_at(t.start_byte()).map(|sym| crate::python_pyflakes::loop_rename(n, m, sym, &new, ctx.source))).unwrap_or_default();
            out.push(hit_fix(t, format!("The loop variable `{name}` replaces the value being iterated over"), edits));
        }
    }
}
py_rule!(LoopVariableOverridesIterator, "py/loop-variable-overrides-iterator", ["for_statement"], true, loop_variable_overrides_iterator);

fn fstring_docstring(n: Node<'_>, ctx: &NativeContext<'_>, out: &mut Vec<NativeFinding>) {
    let body = if n.kind() == "module" { Some(n) } else { n.child_by_field_name("body") };
    let Some(body) = body else { return };
    let Some(first) = statements(body).first().copied() else { return };
    if first.kind() == "expression_statement"
        && let Some(s) = first.named_child(0)
        && is_string(s)
        && is_fstring(s, ctx.source)
    {
        // The `f` dropped and `{{ }}` undoubled: the text becomes the
        // docstring, placeholders as written.
        let t = text(s, ctx.source);
        let plen = t.find(['"', '\'']).unwrap_or(0);
        let (prefix, body) = t.split_at(plen);
        let q = &body[..1];
        let interpolated_quote = kids(s).iter().filter(|c| c.kind() == "interpolation").any(|c| text(*c, ctx.source).contains(q));
        let edits = if kids(s).iter().any(|c| c.kind() == "interpolation" && text(*c, ctx.source).contains('\n')) || interpolated_quote {
            Vec::new()
        } else {
            vec![TextEdit::new(s.start_byte(), s.end_byte(), format!("{}{}", prefix.replace(['f', 'F'], ""), body.replace("{{", "{").replace("}}", "}")))]
        };
        out.push(hit_fix(s, "An f-string is not a docstring; Python leaves `__doc__` empty", edits));
    }
}
py_rule!(FStringDocstring, "py/f-string-docstring", ["module", "function_definition", "class_definition"], false, fstring_docstring);

fn useless_contextlib_suppress(n: Node<'_>, ctx: &NativeContext<'_>, out: &mut Vec<NativeFinding>) {
    let Some(m) = model(ctx) else { return };
    let Some(v) = n.child_by_field_name("value") else { return };
    let call = if v.kind() == "as_pattern" { v.named_child(0) } else { Some(v) };
    let Some(call) = call.filter(|c| c.kind() == "call") else { return };
    if call.child_by_field_name("function").is_some_and(|f| names_one_of(f, m, ctx.source, &["contextlib.suppress"])) {
        let a = call_args(call, ctx.source);
        if a.positional.is_empty() && a.keywords.is_empty() && !a.starred {
            // The `with` line goes and its body is dedented: it suppressed
            // nothing, but the exception the author forgot is gone from view.
            let src = ctx.source;
            let edits = (|| {
                let clause = n.parent().filter(|c| c.kind() == "with_clause" && c.named_child_count() == 1)?;
                let with = clause.parent().filter(|w| w.kind() == "with_statement")?;
                let body = with.child_by_field_name("body")?;
                if v.kind() == "as_pattern" || !starts_line(src, with.start_byte()) || src[clause.end_byte()..body.start_byte()].trim() != ":" || !starts_line(src, body.start_byte()) {
                    return None;
                }
                let by = indent_at(src, body.start_byte()).len().checked_sub(indent_at(src, with.start_byte()).len())?;
                let from = src[..with.start_byte()].rfind('\n').map_or(0, |i| i + 1);
                Some(vec![TextEdit::new(from, body.end_byte(), dedented(src, body.start_byte(), body.end_byte(), by)?)])
            })()
            .unwrap_or_default();
            out.push(hit_fix(call, "`contextlib.suppress()` with no exceptions suppresses nothing", edits));
        }
    }
}
py_rule!(UselessContextlibSuppress, "py/useless-contextlib-suppress", ["with_item"], true, useless_contextlib_suppress);

/// Names a loop (re)binds on each iteration, outside nested scopes.
fn loop_bound_names(n: Node<'_>, src: &str, out: &mut BTreeSet<String>) {
    match n.kind() {
        "function_definition" | "class_definition" | "lambda" => {
            if let Some(name) = n.child_by_field_name("name") {
                out.insert(text(name, src).to_owned());
            }
        }
        "assignment" | "augmented_assignment" | "for_statement" | "for_in_clause" => {
            if let Some(l) = n.child_by_field_name("left") {
                let mut names = Vec::new();
                target_names(l, &mut names);
                out.extend(names.iter().map(|x| text(*x, src).to_owned()));
            }
            for c in kids(n) {
                loop_bound_names(c, src, out);
            }
        }
        "named_expression" => {
            if let Some(name) = n.child_by_field_name("name") {
                out.insert(text(name, src).to_owned());
            }
            for c in kids(n) {
                loop_bound_names(c, src, out);
            }
        }
        _ => {
            for c in kids(n) {
                loop_bound_names(c, src, out);
            }
        }
    }
}

/// Functions and lambdas inside a loop body, not inside other functions.
fn nested_functions<'t>(n: Node<'t>, out: &mut Vec<Node<'t>>) {
    for c in kids(n) {
        match c.kind() {
            "function_definition" | "lambda" => out.push(c),
            "class_definition" => {}
            _ => nested_functions(c, out),
        }
    }
}

/// Whether a function or lambda is used right away, so it sees the loop
/// variable's current value: called on the spot, or handed to `map`,
/// `filter`, `reduce` or a `key=` argument.
fn used_immediately(f: Node<'_>, ctx: &NativeContext<'_>) -> bool {
    let mut p = f.parent();
    while let Some(x) = p.filter(|x| x.kind() == "parenthesized_expression") {
        p = x.parent();
    }
    let Some(p) = p else { return false };
    match p.kind() {
        "call" => true,
        "keyword_argument" => p.child_by_field_name("name").is_some_and(|k| text(k, ctx.source) == "key"),
        "argument_list" => {
            let Some(call) = p.parent() else { return false };
            let Some(func) = call.child_by_field_name("function") else { return false };
            let simple = text(func, ctx.source);
            matches!(simple, "map" | "filter" | "reduce" | "functools.reduce")
                || model(ctx).is_some_and(|m| names_one_of(func, m, ctx.source, &["builtins.map", "builtins.filter", "functools.reduce"]))
        }
        _ => false,
    }
}

fn function_uses_loop_variable(n: Node<'_>, ctx: &NativeContext<'_>, out: &mut Vec<NativeFinding>) {
    let Some(m) = model(ctx) else { return };
    let src = ctx.source;
    let (scope_part, body): (Node, Node) = match n.kind() {
        "for_statement" | "while_statement" => match n.child_by_field_name("body") {
            Some(b) => (n, b),
            None => return,
        },
        _ => (n, n),
    };
    let mut bound = BTreeSet::new();
    loop_bound_names(scope_part, src, &mut bound);
    if n.kind() == "while_statement" {
        bound.clear();
        loop_bound_names(body, src, &mut bound);
    }
    if bound.is_empty() {
        return;
    }
    let mut funcs = Vec::new();
    nested_functions(body, &mut funcs);
    for f in funcs {
        if used_immediately(f, ctx) {
            continue;
        }
        let fscope = m.scope_at(f.child_by_field_name("body").map(|b| b.start_byte()).unwrap_or(f.start_byte()));
        let mut reported = BTreeSet::new();
        let first = out.len();
        for r in &m.references {
            if !(f.start_byte() <= r.start && r.start < f.end_byte() && r.read && bound.contains(&r.name)) {
                continue;
            }
            // Resolved outside the function (parameters and locals bind inside).
            let inside = r.symbol.is_some_and(|s| {
                let mut sc = Some(m.symbol(s).scope);
                while let Some(x) = sc {
                    if x == fscope {
                        return true;
                    }
                    sc = m.scopes[x].parent;
                }
                false
            });
            let in_default = f
                .child_by_field_name("parameters")
                .is_some_and(|p| p.start_byte() <= r.start && r.start < p.end_byte());
            if inside || in_default || m.scopes[m.symbol_scope(r)].kind == ScopeKind::Class {
                continue;
            }
            reported.insert(r.name.clone());
            out.push(NativeFinding {
                start: r.start,
                end: r.end,
                message: format!("This function reads the loop variable `{}` when it runs, not when it was defined", r.name),
                edits: Vec::new(),
            });
        }
        // The values bound when the function is made: keyword-only defaults
        // (`*, name=name`), on the function's first finding.
        if out.len() > first
            && let Some(e) = bind_early(f, &reported)
        {
            out[first].edits = e;
        }
    }
}

/// The edit adding `*, name=name, …` to a function's or lambda's
/// parameters; none when it already has `*`, `**` or `/`.
fn bind_early(f: Node<'_>, names: &BTreeSet<String>) -> Option<Vec<TextEdit>> {
    let defaults = names.iter().map(|n| format!("{n}={n}")).collect::<Vec<_>>().join(", ");
    match f.child_by_field_name("parameters") {
        Some(p) => {
            if kids(p).iter().any(|c| matches!(c.kind(), "list_splat_pattern" | "dictionary_splat_pattern" | "keyword_separator" | "positional_separator" | "comment")) {
                return None;
            }
            match kids(p).last() {
                Some(last) => Some(vec![TextEdit::insert(last.end_byte(), format!(", *, {defaults}"))]),
                None if f.kind() == "function_definition" => Some(vec![TextEdit::insert(p.start_byte() + 1, format!("*, {defaults}"))]),
                None => None,
            }
        }
        None if f.kind() == "lambda" => {
            let kw = children(f).into_iter().find(|c| c.kind() == "lambda")?;
            Some(vec![TextEdit::insert(kw.end_byte(), format!(" *, {defaults}"))])
        }
        None => None,
    }
}
py_rule!(FunctionUsesLoopVariable, "py/function-uses-loop-variable", ["for_statement", "while_statement", "list_comprehension", "set_comprehension", "dictionary_comprehension", "generator_expression"], true, function_uses_loop_variable);

trait SymbolScope {
    fn symbol_scope(&self, r: &snipe_semantic::Reference) -> usize;
}
impl SymbolScope for SemanticModel {
    fn symbol_scope(&self, r: &snipe_semantic::Reference) -> usize {
        r.symbol.map(|s| self.symbol(s).scope).unwrap_or(0)
    }
}

const ABSTRACT: &[&str] = &["abc.abstractmethod", "abc.abstractproperty", "abc.abstractclassmethod", "abc.abstractstaticmethod"];

fn is_abstract_base(n: Node<'_>, ctx: &NativeContext<'_>) -> bool {
    let Some(m) = model(ctx) else { return false };
    let Some(sup) = n.child_by_field_name("superclasses") else { return false };
    let items = kids(sup);
    if items.len() != 1 {
        return false;
    }
    let it = items[0];
    if it.kind() == "keyword_argument" {
        return it.child_by_field_name("name").is_some_and(|k| text(k, ctx.source) == "metaclass")
            && it.child_by_field_name("value").is_some_and(|v| names_one_of(v, m, ctx.source, &["abc.ABCMeta"]) || local_named(v, m, ctx.source, "ABCMeta"));
    }
    names_one_of(it, m, ctx.source, &["abc.ABC"]) || local_named(it, m, ctx.source, "ABC")
}

/// A name defined in this file with the given text (inside the `abc` module itself).
fn local_named(n: Node<'_>, m: &SemanticModel, src: &str, name: &str) -> bool {
    n.kind() == "identifier"
        && text(n, src) == name
        && m.reference_at(n.start_byte()).and_then(|r| r.symbol).is_some_and(|s| m.symbol(s).kind != snipe_semantic::SymbolKind::Import)
}

fn methods<'t>(class: Node<'t>) -> Vec<Node<'t>> {
    let Some(body) = class.child_by_field_name("body") else { return Vec::new() };
    statements(body)
        .into_iter()
        .filter_map(|s| match s.kind() {
            "function_definition" => Some(s),
            "decorated_definition" => s.child_by_field_name("definition").filter(|d| d.kind() == "function_definition"),
            _ => None,
        })
        .collect()
}

fn is_abstract_method(def: Node<'_>, ctx: &NativeContext<'_>) -> bool {
    let Some(m) = model(ctx) else { return false };
    decorators(def).into_iter().any(|d| {
        let t = decorator_target(d);
        names_one_of(t, m, ctx.source, ABSTRACT) || text(t, ctx.source).rsplit('.').next().is_some_and(|x| x.starts_with("abstract"))
    })
}

/// The module a node is in.
fn module_root(n: Node<'_>) -> Option<Node<'_>> {
    let mut cur = n;
    while let Some(p) = cur.parent() {
        cur = p;
    }
    (cur.kind() == "module").then_some(cur)
}

fn abstract_without_abstract_method(n: Node<'_>, ctx: &NativeContext<'_>, out: &mut Vec<NativeFinding>) {
    if !is_abstract_base(n, ctx) {
        return;
    }
    let has_abstract = methods(n).into_iter().any(|d| is_abstract_method(d, ctx));
    let has_annotation = n.child_by_field_name("body").is_some_and(|b| {
        statements(b).iter().any(|s| {
            s.kind() == "expression_statement"
                && s.named_child(0).is_some_and(|a| a.kind() == "assignment" && a.child_by_field_name("right").is_none())
        })
    });
    if !has_abstract && !has_annotation
        && let Some(name) = n.child_by_field_name("name")
    {
        let t = text(name, ctx.source);
        // Drop `ABC` (the class becomes a plain one), or mark one method
        // `@abstractmethod` (subclasses must define it); each changes what
        // can be instantiated, so none is the default.
        let src = ctx.source;
        let mut choices = Vec::new();
        if let Some(sup) = n.child_by_field_name("superclasses") {
            choices.push(crate::choice("drop ABC", false, vec![TextEdit::delete(sup.start_byte(), sup.end_byte())]));
        }
        if let (Some(m), Some(root)) = (model(ctx), module_root(n))
            && let Some((deco, import)) = imported_name(root, m, src, "abc", "abstractmethod")
        {
            for d in methods(n) {
                let Some(mn) = d.child_by_field_name("name") else { continue };
                if !starts_line(src, d.start_byte()) {
                    continue;
                }
                let mut edits = import.clone();
                edits.push(TextEdit::insert(d.start_byte(), format!("@{deco}\n{}", indent_at(src, d.start_byte()))));
                choices.push(crate::choice(format!("abstract {}", text(mn, src)), false, edits));
            }
        }
        out.push(hit_fix(name, format!("`{t}` is an abstract base class with no abstract methods; mark what subclasses must define, or drop `ABC`"), crate::choice_edits(choices)));
    }
}
py_rule!(AbstractBaseClassWithoutAbstractMethod, "py/abstract-base-class-without-abstract-method", ["class_definition"], true, abstract_without_abstract_method);

fn empty_method_without_abstract_decorator(n: Node<'_>, ctx: &NativeContext<'_>, out: &mut Vec<NativeFinding>) {
    if !is_abstract_base(n, ctx) {
        return;
    }
    let Some(m) = model(ctx) else { return };
    let class = n.child_by_field_name("name").map(|x| text(x, ctx.source)).unwrap_or("");
    for d in methods(n) {
        if is_abstract_method(d, ctx) {
            continue;
        }
        let overload = decorators(d).into_iter().any(|x| names_one_of(decorator_target(x), m, ctx.source, &["typing.overload", "typing_extensions.overload"]));
        if overload || d.child_by_field_name("body").is_none_or(|b| !is_empty_body(b)) {
            continue;
        }
        if let Some(name) = d.child_by_field_name("name") {
            let t = text(name, ctx.source);
            // `@abstractmethod` right above the `def` (imported when it isn't):
            // a subclass that doesn't define it can no longer be instantiated.
            let src = ctx.source;
            let edits = match module_root(n).and_then(|root| imported_name(root, m, src, "abc", "abstractmethod")) {
                Some((deco, mut edits)) if starts_line(src, d.start_byte()) => {
                    edits.push(TextEdit::insert(d.start_byte(), format!("@{deco}\n{}", indent_at(src, d.start_byte()))));
                    edits
                }
                _ => Vec::new(),
            };
            out.push(hit_fix(name, format!("`{class}.{t}` is empty in an abstract base class but not marked `@abstractmethod`"), edits));
        }
    }
}
py_rule!(EmptyMethodWithoutAbstractDecorator, "py/empty-method-without-abstract-decorator", ["class_definition"], true, empty_method_without_abstract_decorator);

fn handler_names<'t>(h: Node<'t>) -> Vec<Node<'t>> {
    match handler_type(h) {
        Some(t) if t.kind() == "tuple" => kids(t).into_iter().filter(|c| c.kind() != "list_splat").collect(),
        Some(t) => vec![t],
        None => Vec::new(),
    }
}

fn duplicate_try_block_exception(n: Node<'_>, ctx: &NativeContext<'_>, out: &mut Vec<NativeFinding>) {
    let src = ctx.source;
    let mut seen: BTreeSet<String> = BTreeSet::new();
    for h in kids(n).into_iter().filter(|c| c.kind() == "except_clause") {
        let names = handler_names(h);
        let group = text(h, src).starts_with("except*");
        let dead: Vec<bool> = names.iter().map(|x| seen.contains(&norm(*x, src))).collect();
        let mut here = BTreeSet::new();
        for (k, x) in names.iter().enumerate() {
            if dead[k] {
                // An earlier handler catches it first, so this one never runs
                // for it: it goes from the tuple, or the handler goes when
                // nothing else in it is live. A class named by a plain name
                // or attribute is the same object both times.
                let plain = attribute_chain(*x) && !group;
                let edits = if !plain {
                    Vec::new()
                } else if dead.iter().all(|d| *d) {
                    if k == 0 && starts_line(src, h.start_byte()) {
                        let (a, b) = whole_stmt_lines(src, h.start_byte(), h.end_byte());
                        vec![TextEdit::delete(a, b)]
                    } else {
                        Vec::new()
                    }
                } else {
                    vec![crate::util::remove_list_item(*x, src)]
                };
                out.push(hit_fix(*x, format!("`{}` is already caught by an earlier handler of this `try`", text(*x, src)), edits));
            }
            here.insert(norm(*x, src));
        }
        seen.extend(here);
    }
}
py_rule!(DuplicateTryBlockException, "py/duplicate-try-block-exception", ["try_statement"], false, duplicate_try_block_exception);

fn star_arg_after_keyword(n: Node<'_>, ctx: &NativeContext<'_>, out: &mut Vec<NativeFinding>) {
    let src = ctx.source;
    let items = kids(n);
    let late: Vec<usize> = (0..items.len()).filter(|&i| items[i].kind() == "list_splat" && items[..i].iter().any(|c| c.kind() == "keyword_argument")).collect();
    let first_kw = items.iter().position(|c| c.kind() == "keyword_argument");
    for &i in &late {
        let c = items[i];
        // Moved before the keywords: Python binds `*args` to positions
        // either way, and only the order the arguments run in changes,
        // which nothing sees when each is a name or a literal (`auto`).
        let edits = match first_kw.filter(|_| late.len() == 1 && !items.iter().any(|x| x.kind() == "comment")) {
            Some(k) => {
                let simple = |x: Node<'_>| matches!(x.kind(), "identifier" | "integer" | "float" | "string" | "true" | "false" | "none") && (x.kind() != "string" || is_pure(x));
                let quiet = c.named_child(0).is_some_and(simple) && items[k..i].iter().all(|x| x.child_by_field_name("value").is_some_and(simple));
                let edits = vec![crate::util::remove_list_item(c, src), TextEdit::insert(items[k].start_byte(), format!("{}, ", text(c, src)))];
                if quiet { edits } else { crate::as_suggestion(edits) }
            }
            None => Vec::new(),
        };
        out.push(hit_fix(c, "`*args` after a keyword argument fills the positions before it, which is confusing", edits));
    }
}
py_rule!(StarArgUnpackingAfterKeywordArg, "py/star-arg-unpacking-after-keyword-arg", ["argument_list"], false, star_arg_after_keyword);

fn no_explicit_stacklevel(n: Node<'_>, ctx: &NativeContext<'_>, out: &mut Vec<NativeFinding>) {
    let Some(m) = model(ctx) else { return };
    let Some(f) = n.child_by_field_name("function") else { return };
    if !names_one_of(f, m, ctx.source, &["warnings.warn"]) {
        return;
    }
    let a = call_args(n, ctx.source);
    if a.starred || a.positional.len() >= 3 || a.keyword("stacklevel").is_some() || a.keyword("skip_file_prefixes").is_some() {
        return;
    }
    let Some(list) = a.list else { return };
    let close = children(list).into_iter().rev().find(|c| c.kind() == ")");
    let last = kids(list).last().copied();
    let edits = match (close, last) {
        (Some(_), Some(l)) => vec![TextEdit::new(l.end_byte(), l.end_byte(), ", stacklevel=2")],
        _ => Vec::new(),
    };
    out.push(hit_fix(n, "Pass `stacklevel=` so the warning points at the caller, not at this line", edits));
}
py_rule!(NoExplicitStacklevel, "py/no-explicit-stacklevel", ["call"], true, no_explicit_stacklevel);

fn except_with_empty_tuple(n: Node<'_>, ctx: &NativeContext<'_>, out: &mut Vec<NativeFinding>) {
    if let Some(t) = handler_type(n)
        && t.kind() == "tuple"
        && kids(t).is_empty()
    {
        // The handler never runs, so it goes; the only handler of a `try`
        // without `finally` takes the `try` with it (its body, then its
        // `else`, dedented). It deletes code that signals a bug.
        let src = ctx.source;
        let edits = (|| {
            let try_ = n.parent().filter(|p| p.kind() == "try_statement")?;
            if !starts_line(src, n.start_byte()) || !starts_line(src, try_.start_byte()) {
                return None;
            }
            let parts = kids(try_);
            let others = parts.iter().any(|c| c.id() != n.id() && matches!(c.kind(), "except_clause" | "finally_clause"));
            if others {
                let (a, b) = whole_stmt_lines(src, n.start_byte(), n.end_byte());
                return Some(vec![TextEdit::delete(a, b)]);
            }
            let body = try_.child_by_field_name("body")?;
            let by = indent_at(src, body.start_byte()).len().checked_sub(indent_at(src, try_.start_byte()).len())?;
            let mut new = dedented(src, body.start_byte(), body.end_byte(), by)?;
            if let Some(e) = parts.iter().find(|c| c.kind() == "else_clause").and_then(|e| e.child_by_field_name("body")) {
                new = format!("{new}\n{}", dedented(src, e.start_byte(), e.end_byte(), by)?);
            }
            let from = src[..try_.start_byte()].rfind('\n').map_or(0, |i| i + 1);
            Some(vec![TextEdit::new(from, try_.end_byte(), new)])
        })()
        .unwrap_or_default();
        out.push(hit_fix(t, "`except ():` catches nothing", edits));
    }
}
py_rule!(ExceptWithEmptyTuple, "py/except-with-empty-tuple", ["except_clause"], false, except_with_empty_tuple);

fn except_with_non_exception_classes(n: Node<'_>, ctx: &NativeContext<'_>, out: &mut Vec<NativeFinding>) {
    let Some(t) = handler_type(n) else { return };
    let src = ctx.source;
    let mut items = Vec::new();
    flatten_handler(t, &mut items);
    let classes = items.iter().filter(|x| matches!(x.kind(), "identifier" | "attribute")).count();
    for x in items {
        if !matches!(x.kind(), "identifier" | "attribute" | "call" | "subscript" | "list_splat" | "conditional_expression" | "boolean_operator") {
            // A string naming a builtin exception is that exception; another
            // literal in a tuple with classes goes. Any exception reaching the
            // handler raised TypeError before, so either changes what it catches.
            let named = string_value(x, src).filter(|v| {
                snipe_semantic::PYTHON_BUILTINS.contains(&v.as_str()) && (v.ends_with("Error") || v.ends_with("Exception") || v.ends_with("Warning") || v.ends_with("Exit") || v == "KeyboardInterrupt" || v == "StopIteration")
            });
            let in_tuple = x.parent().is_some_and(|p| p.kind() == "tuple" && p.id() == unparen(t).id());
            let edits = match named {
                Some(v) => vec![TextEdit::new(x.start_byte(), x.end_byte(), v)],
                None if in_tuple && classes > 0 => vec![crate::util::remove_list_item(x, src)],
                None => Vec::new(),
            };
            out.push(hit_fix(x, "`except` takes exception classes or tuples of them", edits));
        }
    }
}

fn flatten_handler<'t>(n: Node<'t>, out: &mut Vec<Node<'t>>) {
    let n = unparen(n);
    match n.kind() {
        "tuple" => {
            for c in kids(n) {
                flatten_handler(c, out);
            }
        }
        "list_splat" => {
            if let Some(inner) = n.named_child(0).filter(|i| matches!(i.kind(), "tuple" | "list")) {
                for c in kids(inner) {
                    flatten_handler(c, out);
                }
            } else {
                out.push(n);
            }
        }
        _ => out.push(n),
    }
}
py_rule!(ExceptWithNonExceptionClasses, "py/except-with-non-exception-classes", ["except_clause"], false, except_with_non_exception_classes);

fn in_nested_loop(r: usize, body: Node<'_>) -> bool {
    let Some(mut cur) = body.descendant_for_byte_range(r, r) else { return false };
    // The iterable of a `for` (and of a comprehension's first `for`) is
    // evaluated once, before the loop runs.
    let mut evaluated_once = false;
    while let Some(p) = cur.parent() {
        if p.id() == body.id() {
            return false;
        }
        match p.kind() {
            "for_statement" => {
                if p.child_by_field_name("right") != Some(cur) {
                    return true;
                }
            }
            "for_in_clause" => {
                let first = p.parent().and_then(|c| kids(c).into_iter().find(|k| k.kind() == "for_in_clause"));
                evaluated_once = p.child_by_field_name("right") == Some(cur) && first.is_some_and(|f| f.id() == p.id());
            }
            "while_statement" => return true,
            "list_comprehension" | "set_comprehension" | "dictionary_comprehension" | "generator_expression" => {
                if !evaluated_once {
                    return true;
                }
                evaluated_once = false;
            }
            _ => {}
        }
        cur = p;
    }
    false
}

fn reuse_of_groupby_generator(n: Node<'_>, ctx: &NativeContext<'_>, out: &mut Vec<NativeFinding>) {
    let Some(m) = model(ctx) else { return };
    let (Some(left), Some(right), Some(body)) = (n.child_by_field_name("left"), n.child_by_field_name("right"), n.child_by_field_name("body")) else {
        return;
    };
    if right.kind() != "call" || !right.child_by_field_name("function").is_some_and(|f| names_one_of(f, m, ctx.source, &["itertools.groupby"])) {
        return;
    }
    let names: Vec<Node> = kids(unparen(left));
    if names.len() != 2 || names[1].kind() != "identifier" {
        return;
    }
    let group = names[1];
    // Already listed first in the body: the fix is there.
    let g = text(group, ctx.source);
    if statements(body).first().is_some_and(|s0| text(*s0, ctx.source).split_whitespace().collect::<String>() == format!("{g}=list({g})")) {
        return;
    }
    let Some(sym) = m.declared_at(group.start_byte()) else { return };
    let mut reads: Vec<usize> = m.symbol(sym).refs.iter().map(|&r| &m.references[r]).filter(|r| r.read && body.start_byte() <= r.start && r.start < body.end_byte()).map(|r| r.start).collect();
    reads.sort();
    let mut counted: Vec<usize> = Vec::new();
    let first = out.len();
    for r in reads {
        let node = body.descendant_for_byte_range(r, r);
        let again = counted.iter().any(|&c| match (node, body.descendant_for_byte_range(c, c)) {
            (Some(a), Some(b)) => !different_forks(b, a),
            _ => true,
        });
        if (in_nested_loop(r, body) || again)
            && let Some(nd) = node
        {
            out.push(hit(nd, format!("The group `{}` from `itertools.groupby()` is an iterator; using it again yields nothing", text(group, ctx.source))));
        }
        counted.push(r);
    }
    // `group = list(group)` first in the loop: later uses see the items, not
    // an exhausted iterator. On the first finding.
    let src = ctx.source;
    if out.len() > first
        && let Some(s0) = statements(body).first().filter(|s0| starts_line(src, s0.start_byte()))
    {
        let g = text(group, src);
        out[first].edits = vec![TextEdit::insert(s0.start_byte(), format!("{g} = list({g})\n{}", indent_at(src, s0.start_byte())))];
    }
}
py_rule!(ReuseOfGroupbyGenerator, "py/reuse-of-groupby-generator", ["for_statement"], true, reuse_of_groupby_generator);

fn unintentional_type_annotation(n: Node<'_>, ctx: &NativeContext<'_>, out: &mut Vec<NativeFinding>) {
    let Some(a) = n.named_child(0).filter(|a| a.kind() == "assignment") else { return };
    if a.child_by_field_name("right").is_some() || a.child_by_field_name("type").is_none() {
        return;
    }
    let suspicious = a.child_by_field_name("left").is_some_and(|l| {
        let base = match l.kind() {
            "attribute" => l.child_by_field_name("object"),
            "subscript" => l.child_by_field_name("value"),
            _ => None,
        };
        base.is_some_and(|b| b.kind() == "identifier" && (l.kind() == "subscript" || text(b, ctx.source) != "self"))
    });
    if suspicious {
        // `:` becomes `=`: the no-op annotation becomes the assignment meant.
        let edits = match (a.child_by_field_name("left"), a.child_by_field_name("type")) {
            (Some(l), Some(t)) if ctx.source[l.end_byte()..t.start_byte()].trim() == ":" => vec![TextEdit::new(l.end_byte(), t.start_byte(), " = ")],
            _ => Vec::new(),
        };
        out.push(hit_fix(a, "This annotates an attribute or item without assigning it; did you mean `=`?", edits));
    }
}
py_rule!(UnintentionalTypeAnnotation, "py/unintentional-type-annotation", ["expression_statement"], false, unintentional_type_annotation);

fn set_literal_key(n: Node<'_>, src: &str) -> Option<String> {
    let n = unparen(n);
    match n.kind() {
        "string" | "concatenated_string" if !is_fstring(n, src) => Some(format!("s{}", text(n, src))),
        "integer" | "float" | "true" | "false" | "none" => Some(format!("n{}", text(n, src))),
        _ => None,
    }
}

fn duplicate_value(n: Node<'_>, ctx: &NativeContext<'_>, out: &mut Vec<NativeFinding>) {
    let src = ctx.source;
    let mut seen: BTreeMap<String, ()> = BTreeMap::new();
    for it in kids(n) {
        let Some(k) = set_literal_key(it, src) else { continue };
        if seen.insert(k, ()).is_some() {
            let edits = match (it.prev_sibling().filter(|c| c.kind() == ","), it.next_sibling().filter(|c| c.kind() == ",")) {
                (Some(prev), _) => vec![TextEdit::new(prev.start_byte(), it.end_byte(), "")],
                (None, Some(next)) => vec![TextEdit::new(it.start_byte(), next.end_byte(), "")],
                _ => Vec::new(),
            };
            out.push(hit_fix(it, format!("`{}` is already in this set", text(it, src)), edits));
        }
    }
}
py_rule!(DuplicateValue, "py/duplicate-set-value", ["set"], false, duplicate_value);

fn re_sub_positional_args(n: Node<'_>, ctx: &NativeContext<'_>, out: &mut Vec<NativeFinding>) {
    let Some(m) = model(ctx) else { return };
    let Some(f) = n.child_by_field_name("function") else { return };
    let Some(q) = qualified_name(f, m, ctx.source) else { return };
    let (max, params) = match q.as_str() {
        "re.sub" | "re.subn" => (3, "`count` and `flags`"),
        "re.split" => (2, "`maxsplit` and `flags`"),
        _ => return,
    };
    let a = call_args(n, ctx.source);
    if a.positional.len() > max && !a.starred {
        // The positions as keywords, by the real signature (`auto`: the same
        // binding). A flag in the `count`/`maxsplit` place is the bug this
        // rule is for: the choices are what Python does today and `flags=`.
        let src = ctx.source;
        let names: &[&str] = if max == 3 { &["count", "flags"] } else { &["maxsplit", "flags"] };
        let extra = &a.positional[max..];
        let clash = extra.len() > 2 || names.iter().take(extra.len()).any(|k| a.keyword(k).is_some());
        let flag = |x: Node<'_>| {
            let t = text(x, src);
            t.contains("RegexFlag")
                || t.split('|').all(|p| {
                    let p = p.trim().trim_start_matches("re.");
                    matches!(p, "I" | "IGNORECASE" | "M" | "MULTILINE" | "S" | "DOTALL" | "X" | "VERBOSE" | "A" | "ASCII" | "L" | "LOCALE" | "U" | "UNICODE" | "T" | "TEMPLATE" | "DEBUG" | "NOFLAG")
                })
        };
        let edits = if clash {
            Vec::new()
        } else if extra.len() == 1 && flag(extra[0]) && a.keyword("flags").is_none() {
            crate::choice_edits(vec![
                crate::choice("flags", false, vec![TextEdit::insert(extra[0].start_byte(), "flags=")]),
                crate::choice(names[0], false, vec![TextEdit::insert(extra[0].start_byte(), format!("{}=", names[0]))]),
            ])
        } else {
            extra.iter().zip(names).map(|(x, k)| TextEdit::insert(x.start_byte(), format!("{k}="))).collect()
        };
        out.push(hit_fix(n, format!("Pass {params} to `{q}` by keyword; their positions are easy to mix up"), edits));
    }
}
py_rule!(ReSubPositionalArgs, "py/re-sub-positional-args", ["call"], true, re_sub_positional_args);

fn static_key_dict_comprehension(n: Node<'_>, ctx: &NativeContext<'_>, out: &mut Vec<NativeFinding>) {
    let src = ctx.source;
    let Some(pair) = n.child_by_field_name("body").filter(|b| b.kind() == "pair") else { return };
    let Some(key) = pair.child_by_field_name("key") else { return };
    let mut bound = BTreeSet::new();
    let mut order: Vec<String> = Vec::new();
    for c in kids(n) {
        if c.kind() == "for_in_clause"
            && let Some(l) = c.child_by_field_name("left")
        {
            let mut names = Vec::new();
            target_names(l, &mut names);
            for x in names {
                if bound.insert(text(x, src).to_owned()) {
                    order.push(text(x, src).to_owned());
                }
            }
        }
    }
    let k = unparen(key);
    let static_key = match k.kind() {
        "string" | "concatenated_string" => !is_fstring(k, src) || {
            let mut names = Vec::new();
            loaded_names(k, &mut names);
            names.iter().all(|x| !bound.contains(text(*x, src)))
        },
        "integer" | "float" | "true" | "false" | "none" => true,
        "identifier" | "attribute" if attribute_chain(k) => {
            let mut names = Vec::new();
            loaded_names(k, &mut names);
            names.iter().all(|x| !bound.contains(text(*x, src)))
        }
        _ => false,
    };
    if static_key {
        // One choice per loop target: it becomes the key, and the dict gets
        // an entry per item.
        let choices = order.iter().map(|nm| crate::choice(nm.clone(), false, vec![TextEdit::new(key.start_byte(), key.end_byte(), nm.clone())])).collect();
        out.push(hit_fix(key, format!("Every item gets the same key `{}`, so the dict ends up with one entry", text(key, src)), crate::choice_edits(choices)));
    }
}
py_rule!(StaticKeyDictComprehension, "py/static-key-dict-comprehension", ["dictionary_comprehension"], false, static_key_dict_comprehension);

fn raise_without_from_inside_except(n: Node<'_>, ctx: &NativeContext<'_>, out: &mut Vec<NativeFinding>) {
    let src = ctx.source;
    let Some(exc) = kids(n).first().copied() else { return };
    if n.child_by_field_name("cause").is_some() {
        return;
    }
    let mut cur = n;
    let mut handler = None;
    while let Some(p) = cur.parent() {
        match p.kind() {
            "function_definition" | "lambda" | "class_definition" => return,
            "except_clause" => {
                handler = Some(p);
                break;
            }
            "finally_clause" | "else_clause" if p.parent().is_some_and(|g| g.kind() == "try_statement") => return,
            // Raised inside a nested `try`: that `try`'s own handlers deal with it.
            "try_statement" if p.child_by_field_name("body") == Some(cur) => return,
            _ => {}
        }
        cur = p;
    }
    let Some(h) = handler else { return };
    let bound = kids(h)
        .first()
        .filter(|f| f.kind() == "as_pattern")
        .and_then(|f| f.child_by_field_name("alias"))
        .map(|a| text(a, src).trim().to_owned());
    if exc.kind() == "identifier" && bound.as_deref() == Some(text(exc, src)) {
        return;
    }
    // `from err` keeps the caught error as the cause (binding it `as err`
    // when the handler doesn't), `from None` hides it; either changes the
    // traceback, so neither is the default.
    let mut choices = Vec::new();
    let end = n.end_byte();
    if !text(n, src).contains('\n') {
        match bound {
            Some(b) => choices.push(crate::choice("from err", false, vec![TextEdit::insert(end, format!(" from {b}"))])),
            None => {
                let ty = handler_type(h);
                let scope = crate::python_util::enclosing_def(h).unwrap_or(h);
                let taken = text(scope, src).split(|c: char| !(c.is_alphanumeric() || c == '_')).any(|w| w == "err");
                if let Some(ty) = ty.filter(|t| !taken && src[t.end_byte()..].trim_start().starts_with(':')) {
                    choices.push(crate::choice("from err", false, vec![TextEdit::insert(ty.end_byte(), " as err"), TextEdit::insert(end, " from err")]));
                }
            }
        }
        choices.push(crate::choice("from None", false, vec![TextEdit::insert(end, " from None")]));
    }
    out.push(hit_fix(n, "Inside `except`, write `raise … from err` (or `from None`) so the original error is kept or deliberately hidden", crate::choice_edits(choices)));
}
py_rule!(RaiseWithoutFromInsideExcept, "py/raise-without-from-inside-except", ["raise_statement"], false, raise_without_from_inside_except);

/// Whether the rule's `target_version` option (the oldest Python the code
/// supports) is at least `min`. Unset means yes.
fn targets_at_least(ctx: &NativeContext<'_>, min: (u32, u32)) -> bool {
    let Some(v) = ctx.options.get("target_version").and_then(|v| v.as_str()) else { return true };
    let v = v.trim_start_matches("py");
    let mut parts = v.split('.');
    let major: u32 = parts.next().and_then(|x| x.parse().ok()).unwrap_or(3);
    let minor: u32 = parts.next().and_then(|x| x.parse().ok()).unwrap_or(0);
    (major, minor) >= min
}

fn add_strict(n: Node<'_>, ctx: &NativeContext<'_>, out: &mut Vec<NativeFinding>, name: &str, min_args: usize, min: (u32, u32)) {
    let Some(m) = model(ctx) else { return };
    let Some(f) = n.child_by_field_name("function") else { return };
    if !targets_at_least(ctx, min) || !names_one_of(f, m, ctx.source, &[name]) {
        return;
    }
    let a = call_args(n, ctx.source);
    let splats = a.list.map(|l| kids(l).iter().filter(|c| c.kind() == "list_splat").count()).unwrap_or(0);
    let has_kw_splat = a.list.is_some_and(|l| kids(l).iter().any(|c| c.kind() == "dictionary_splat"));
    if has_kw_splat || a.positional.len() + splats < min_args || a.keyword("strict").is_some() {
        return;
    }
    let infinite = a.positional.iter().any(|p| {
        p.kind() == "call"
            && p.child_by_field_name("function").is_some_and(|pf| {
                names_one_of(pf, m, ctx.source, &["itertools.count", "itertools.cycle"])
                    || (names_one_of(pf, m, ctx.source, &["itertools.repeat"]) && call_args(*p, ctx.source).positional.len() == 1)
            })
    });
    if infinite {
        return;
    }
    let Some(last) = a.list.and_then(|l| kids(l).last().copied()) else { return };
    let short = name.rsplit('.').next().unwrap_or(name);
    out.push(hit_fix(
        n,
        format!("Pass `strict=` to `{short}()`: `strict=True` to catch inputs of different lengths, `strict=False` to keep today's behaviour"),
        vec![TextEdit::new(last.end_byte(), last.end_byte(), ", strict=False")],
    ));
}

fn zip_without_strict(n: Node<'_>, ctx: &NativeContext<'_>, out: &mut Vec<NativeFinding>) {
    add_strict(n, ctx, out, "builtins.zip", 1, (3, 10))
}
fn batched_without_strict(n: Node<'_>, ctx: &NativeContext<'_>, out: &mut Vec<NativeFinding>) {
    add_strict(n, ctx, out, "itertools.batched", 1, (3, 13))
}
fn map_without_strict(n: Node<'_>, ctx: &NativeContext<'_>, out: &mut Vec<NativeFinding>) {
    add_strict(n, ctx, out, "builtins.map", 3, (3, 14))
}
py_rule!(ZipWithoutExplicitStrict, "py/zip-without-explicit-strict", ["call"], true, zip_without_strict);
py_rule!(BatchedWithoutExplicitStrict, "py/batched-without-explicit-strict", ["call"], true, batched_without_strict);
py_rule!(MapWithoutExplicitStrict, "py/map-without-explicit-strict", ["call"], true, map_without_strict);

#[cfg(test)]
mod tests {
    use crate::run;
    use snipe_core::Language;

    fn spans(rule: &dyn crate::NativeRule, src: &str) -> Vec<String> {
        run(rule, Language::Python, src).iter().map(|f| src[f.start..f.end].to_owned()).collect()
    }

    #[test]
    fn cached_method_becomes_static() {
        let src = "import functools\n\n\nclass Store:\n    @functools.lru_cache\n    def get(self, key):\n        return key.upper()\n";
        let found = run(&super::CachedInstanceMethod, Language::Python, src);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].edits.len(), 2, "{:?}", found[0].edits);
        let fixed = "import functools\n\n\nclass Store:\n    @staticmethod\n    @functools.lru_cache\n    def get(key):\n        return key.upper()\n";
        assert!(run(&super::CachedInstanceMethod, Language::Python, fixed).is_empty());
    }

    #[test]
    fn loop_variable_closures() {
        let src = "for i in range(3):\n    fs = lambda: i\n    def inner():\n        return i\n    g(lambda: i)\n    sorted(z, key=lambda t: t[i])\n    h = lambda i=i: i\n";
        assert_eq!(spans(&super::FunctionUsesLoopVariable, src), ["i", "i", "i"]);
    }

    #[test]
    fn defaults() {
        let src = "import re\ndef f(a=[], b=set(), c=foo(), d=tuple(), e=re.compile('x'), f=lambda: bar()):\n    pass\n";
        assert_eq!(spans(&super::MutableArgumentDefault, src), ["[]", "set()"]);
        assert_eq!(spans(&super::FunctionCallInDefaultArgument, src), ["foo()"]);
    }

    #[test]
    fn abstract_classes() {
        let src = "from abc import ABC, abstractmethod\nclass A(ABC):\n    def m(self): pass\nclass B(ABC):\n    x: int\nclass C(ABC):\n    @abstractmethod\n    def m(self): ...\n    def e(self): pass\n";
        assert_eq!(spans(&super::AbstractBaseClassWithoutAbstractMethod, src), ["A"]);
        assert_eq!(spans(&super::EmptyMethodWithoutAbstractDecorator, src), ["m", "e"]);
    }
}
