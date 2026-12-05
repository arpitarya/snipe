//! `js/no-useless-assignment`: a value stored in a variable that nothing
//! reads. Two cases a straight-line reading can prove:
//!
//! - **overwritten:** a value assigned, then assigned again by a statement
//!   in the same block before anything reads it;
//! - **never read:** an assignment after which no code reads the variable,
//!   outside any loop.
//!
//! A variable a nested function touches is skipped: its reads can happen at
//! any time.

use crate::util::is_function;
use crate::{NativeContext, NativeFinding, NativeRule};
use snipe_core::Language;
use snipe_lang::SyntaxNode;
use snipe_semantic::{ScopeKind, SymbolKind};
use tree_sitter::Node;

pub struct NoUselessAssignment;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Event {
    /// A store; `at` is when it takes effect (after its right side runs).
    Write { at: usize, start: usize, end: usize },
    Read { at: usize },
}

impl Event {
    fn at(&self) -> usize {
        match self {
            Event::Write { at, .. } | Event::Read { at } => *at,
        }
    }
}

/// The ancestors of `n`, nearest first. One walk down from `root`: asking each
/// ancestor for its parent walks down from the root once per ancestor, which
/// is what this rule spent most of its time on.
fn ancestors<'t>(root: Node<'t>, n: Node<'t>) -> Vec<Node<'t>> {
    let mut chain = Vec::new();
    let mut at = root;
    while at.id() != n.id() {
        chain.push(at);
        match at.child_with_descendant(n) {
            Some(next) => at = next,
            None => return Vec::new(),
        }
    }
    chain.reverse();
    chain
}

fn uses_arguments(function: Node<'_>, src: &str) -> bool {
    let mut stack = vec![function];
    while let Some(n) = stack.pop() {
        if n.kind() == "identifier" && &src[n.byte_range()] == "arguments" {
            return true;
        }
        let mut c = n.walk();
        stack.extend(n.children(&mut c).filter(|x| !(is_function(x.kind()) && x.id() != function.id())));
    }
    false
}

fn block_of<'t>(chain: &[Node<'t>]) -> Option<Node<'t>> {
    chain.iter().copied().find(|a| matches!(a.kind(), "statement_block" | "program"))
}

const LOOPS: &[&str] = &["for_statement", "for_in_statement", "while_statement", "do_statement"];

/// The function-like node a node belongs to (or the program).
fn owner<'t>(chain: &[Node<'t>]) -> Option<Node<'t>> {
    chain.iter().copied().find(|a| is_function(a.kind()) || a.kind() == "arrow_function" || a.kind() == "program")
}

/// The statement a write sits in, if that statement is a plain assignment
/// `x = …;` directly in a block.
fn assignment_statement<'t>(chain: &[Node<'t>]) -> Option<Node<'t>> {
    chain.first().filter(|p| p.kind() == "assignment_expression")?;
    let stmt = chain.get(1).copied().filter(|p| p.kind() == "expression_statement")?;
    chain.get(2).filter(|b| matches!(b.kind(), "statement_block" | "program"))?;
    Some(stmt)
}

impl NativeRule for NoUselessAssignment {
    fn id(&self) -> &'static str {
        "js/no-useless-assignment"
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
        let root = node.get_inner_node();
        for s in &model.symbols {
            if !matches!(s.kind, SymbolKind::Let | SymbolKind::Var | SymbolKind::Param) || s.exported || s.refs.is_empty() {
                continue;
            }
            if model.scopes[s.scope].kind == ScopeKind::Module {
                continue;
            }
            let Some(&(ds, de)) = s.decls.first() else { continue };
            let Some(decl) = root.descendant_for_byte_range(ds, de) else { continue };
            let decl_chain = ancestors(root, decl);
            let home = owner(&decl_chain);
            // In sloppy code `arguments` aliases the parameters, so a store to
            // one can be read through it.
            if s.kind == SymbolKind::Param && home.is_some_and(|h| uses_arguments(h, ctx.source)) {
                continue;
            }
            let mut events = Vec::new();
            let mut captured = false;
            // The declaration's initialiser is the first store.
            if let Some(d) = decl_chain.first().filter(|p| p.kind() == "variable_declarator" && p.child_by_field_name("value").is_some()) {
                events.push(Event::Write { at: d.end_byte(), start: ds, end: de });
            }
            for &r in &s.refs {
                let reference = &model.references[r];
                let Some(n) = root.descendant_for_byte_range(reference.start, reference.end) else { continue };
                let chain = ancestors(root, n);
                if owner(&chain) != home {
                    captured = true;
                    break;
                }
                if reference.read {
                    events.push(Event::Read { at: reference.start });
                }
                if reference.write {
                    let at = chain.first().filter(|p| p.kind() == "assignment_expression").map(|p| p.end_byte()).unwrap_or(reference.end);
                    events.push(Event::Write { at, start: reference.start, end: reference.end });
                }
            }
            if captured {
                continue;
            }
            events.sort_by_key(|e| e.at());
            for (i, e) in events.iter().enumerate() {
                let Event::Write { start, end, .. } = *e else { continue };
                let Some(ident) = root.descendant_for_byte_range(start, end) else { continue };
                let chain = ancestors(root, ident);
                let within = || chain.iter().copied().take_while(|a| Some(*a) != home);
                let in_loop = within().any(|a| LOOPS.contains(&a.kind()));
                let in_try = within().any(|a| matches!(a.kind(), "try_statement" | "catch_clause"));
                if in_loop || in_try {
                    continue;
                }
                let next = events.get(i + 1);
                // An initialiser nothing reads is `no-unused-vars`'s to report.
                let never_read = next.is_none() && start != ds;
                let overwritten = match next {
                    Some(Event::Write { start: ns, end: ne, .. }) => {
                        let Some(nid) = root.descendant_for_byte_range(*ns, *ne) else { continue };
                        // The overwrite must be unconditional: a plain statement in
                        // the same block as this store.
                        let next_chain = ancestors(root, nid);
                        assignment_statement(&next_chain).is_some() && block_of(&next_chain) == block_of(&chain)
                    }
                    _ => false,
                };
                if overwritten || never_read {
                    let why = if overwritten { "is overwritten before anything reads it" } else { "is never read" };
                    // A literal initialiser overwritten before any read goes:
                    // `let sum = 0;` becomes `let sum;`.
                    let edits = (overwritten && start == ds)
                        .then(|| chain.first().copied().filter(|p| p.kind() == "variable_declarator"))
                        .flatten()
                        .and_then(|d| {
                            let v = d.child_by_field_name("value")?;
                            let literal = matches!(v.kind(), "number" | "string" | "true" | "false" | "null" | "undefined")
                                || (matches!(v.kind(), "array" | "object") && v.named_child_count() == 0)
                                || (v.kind() == "template_string" && v.named_child_count() == 0);
                            let from = d.child_by_field_name("type").map_or(ident.end_byte(), |t| t.end_byte());
                            literal.then(|| vec![snipe_core::TextEdit::delete(from, v.end_byte())])
                        })
                        .unwrap_or_default();
                    out.push(NativeFinding { start, end, message: format!("The value assigned to `{}` here {why}", s.name), edits });
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(src: &str) -> Vec<String> {
        crate::run(&NoUselessAssignment, Language::Javascript, src).into_iter().map(|f| f.message).collect()
    }

    #[test]
    fn dead_stores() {
        assert_eq!(found("function f() {\n  let x = 0;\n  x = compute();\n  return x;\n}"), ["The value assigned to `x` here is overwritten before anything reads it"]);
        assert_eq!(found("function f(a) {\n  let y = a;\n  use(y);\n  y = 2;\n}"), ["The value assigned to `y` here is never read"]);
    }

    #[test]
    fn live_stores() {
        assert!(found("function f(c) {\n  let x = 0;\n  if (c) { x = 1; }\n  return x;\n}").is_empty());
        assert!(found("function f() {\n  let x = 0;\n  x = x + 1;\n  return x;\n}").is_empty());
        assert!(found("function f(items) {\n  let last;\n  for (const i of items) { last = i; }\n  return last;\n}").is_empty());
        assert!(found("function f() {\n  let x = 1;\n  const g = () => x;\n  x = 2;\n  return g;\n}").is_empty());
        assert!(found("function f() {\n  let n = 0;\n  while (n < 3) { n = n + 1; }\n  return n;\n}").is_empty());
        assert!(found("function f(er) {\n  if (ok(er)) er = null;\n  cb.apply(this, arguments);\n}").is_empty());
    }
}
