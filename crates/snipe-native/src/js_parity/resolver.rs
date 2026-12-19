//! W-204: eslint-plugin-unicorn's `no-multiple-promise-resolver-calls`,
//! read from its documentation (never copied, L2) and written on the
//! JavaScript flow walk of SR-CODE-PATH-GRAPH (`snipe_semantic::js_flow`).
//!
//! Only an inline, non-generator executor passed as the only argument to
//! `new Promise(…)`, `Promise` the unshadowed global, is checked, and only
//! direct calls to its first two parameters (`resolve`, `reject`, whatever
//! their names). Along every path the walk carries whether one of them may
//! already have been called; a call reached when one may have been is
//! reported. A loop is walked twice, so a call in a loop that may run again
//! is reported. A call to the global `process.exit()` ends its path. A
//! `catch` starts from every point in its `try` that can throw, so
//! `resolve(mayThrow())` then `reject(error)` in the `catch` passes (the
//! throw comes before `resolve`), and `resolve(v); mayThrow();` does not.
//! Calls inside nested functions (a callback) are not followed.

use super::values::is_global;
use super::{JS, span};
use crate::util::{named_children, text};
use crate::{NativeContext, NativeFinding, NativeRule};
use snipe_core::Language;
use snipe_lang::SyntaxNode;
use snipe_semantic::SemanticModel;
use snipe_semantic::js_flow::{self, JsFlow};
use std::collections::BTreeSet;
use tree_sitter::Node;

struct Settle<'a> {
    src: &'a str,
    model: &'a SemanticModel,
    /// The executor's two resolver parameters, by name.
    resolvers: Vec<String>,
    /// The resolver calls reported, by start byte.
    found: BTreeSet<(usize, usize)>,
}

impl JsFlow for Settle<'_> {
    /// Whether a resolver may already have been called on this path.
    type State = bool;

    fn join(&self, into: &mut bool, other: &bool) {
        *into |= *other;
    }

    fn call(&mut self, call: Node<'_>, settled: &mut bool) -> bool {
        let Some(f) = call.child_by_field_name("function") else { return true };
        if f.kind() == "identifier" && self.resolvers.iter().any(|r| r == text(f, self.src)) && self.model.reference_at(f.start_byte()).is_some_and(|r| r.symbol.is_some()) {
            if *settled {
                self.found.insert((call.start_byte(), call.end_byte()));
            }
            *settled = true;
            return true;
        }
        // `process.exit()` ends the path.
        if f.kind() == "member_expression"
            && f.child_by_field_name("property").is_some_and(|p| text(p, self.src) == "exit")
            && f.child_by_field_name("object").is_some_and(|o| is_global(self.model, o, "process", self.src))
        {
            return false;
        }
        true
    }
}

/// The executor of `new Promise(executor)`: an inline arrow function or
/// non-generator function expression, the only argument.
fn executor<'t>(m: &SemanticModel, n: Node<'t>, src: &str) -> Option<Node<'t>> {
    let ctor = n.child_by_field_name("constructor")?;
    if !is_global(m, ctor, "Promise", src) {
        return None;
    }
    let args = named_children(n.child_by_field_name("arguments")?);
    let [only] = args[..] else { return None };
    matches!(only.kind(), "arrow_function" | "function_expression" | "function").then_some(only)
}

/// The executor's first two parameters that are plain identifiers.
fn resolver_names(f: Node<'_>, src: &str) -> Vec<String> {
    if let Some(p) = f.child_by_field_name("parameter") {
        return if p.kind() == "identifier" { vec![text(p, src).to_owned()] } else { Vec::new() };
    }
    let Some(params) = f.child_by_field_name("parameters") else { return Vec::new() };
    named_children(params)
        .into_iter()
        .filter(|p| p.kind() != "comment")
        .take(2)
        .filter_map(|p| {
            // TypeScript wraps a parameter: `required_parameter` → `pattern`.
            let id = if p.kind() == "identifier" { Some(p) } else { p.child_by_field_name("pattern").filter(|x| x.kind() == "identifier") };
            id.map(|i| text(i, src).to_owned())
        })
        .collect()
}

pub struct NoMultiplePromiseResolverCalls;

impl NativeRule for NoMultiplePromiseResolverCalls {
    fn id(&self) -> &'static str {
        "js/no-multiple-promise-resolver-calls"
    }
    fn languages(&self) -> &'static [Language] {
        JS
    }
    fn kinds(&self) -> &'static [&'static str] {
        &["new_expression"]
    }
    fn needs_semantic(&self) -> bool {
        true
    }
    fn check(&self, node: SyntaxNode<'_>, ctx: &NativeContext<'_>, out: &mut Vec<NativeFinding>) {
        let Some(m) = ctx.semantic else { return };
        let n = node.get_inner_node();
        let Some(f) = executor(m, n, ctx.source) else { return };
        let resolvers = resolver_names(f, ctx.source);
        let Some(body) = f.child_by_field_name("body") else { return };
        if resolvers.is_empty() {
            return;
        }
        let mut flow = Settle { src: ctx.source, model: m, resolvers, found: BTreeSet::new() };
        js_flow::walk(&mut flow, body, ctx.source, false);
        for (start, end) in flow.found {
            let name = ctx.source.get(start..end).and_then(|s| s.split('(').next()).unwrap_or("resolve");
            out.push(span(start, end, format!("`{name}()` is called after the promise may already be settled on this path"), Vec::new()));
        }
    }
}
