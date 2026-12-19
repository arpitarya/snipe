//! The JavaScript flow walk of SR-CODE-PATH-GRAPH: one function's own code,
//! in execution order, carrying whatever state a rule asks for (W-204).
//!
//! It is a walk, not a stored graph (decision 2): branches join, loops are
//! walked twice (the second pass starts from the join of the entry and the
//! first pass's end, so a state set late in the body reaches its start),
//! `try` hands its `catch` the join of the states at every point in the
//! block that can throw (a call, a `new`, an `await`, a `throw`), and
//! `return`, `throw`, `break` and `continue` end their path. Short-circuit
//! operators and `?:` are branches. Nested functions, arrow functions and
//! classes are evaluated elsewhere and are not walked: each is its own walk.
//! Nothing is followed across calls (decision 1). It decides nothing about
//! a condition's value except a literal `true` loop condition.
//!
//! A rule implements [`JsFlow`]: the walk tells it about each call as it
//! happens and each suspension (`await`, `yield`), and the rule changes its
//! state. The walk runs only when the rule asks (decision 3, L8).

use tree_sitter::Node;

/// What a rule carries along the walk.
pub trait JsFlow {
    type State: Clone;

    /// Two paths meet: fold `other` into `into`.
    fn join(&self, into: &mut Self::State, other: &Self::State);

    /// A call or `new`, once its callee and arguments are evaluated.
    /// Returning `false` ends the path (`process.exit()`).
    fn call(&mut self, _call: Node<'_>, _state: &mut Self::State) -> bool {
        true
    }

    /// An `await` or a `yield`, once its operand is evaluated.
    fn suspend(&mut self, _at: Node<'_>, _state: &mut Self::State) {}
}

/// Walk `body`, a function's body (a statement block or an arrow function's
/// expression), from `entry`. The state at the function's normal end, or
/// `None` when no path falls off its end.
pub fn walk<F: JsFlow>(flow: &mut F, body: Node<'_>, src: &str, entry: F::State) -> Option<F::State> {
    let mut w = Walker { flow, src, throws: Vec::new(), jumps: Vec::new() };
    let mut s = Some(entry);
    if body.kind() == "statement_block" {
        w.stmt(body, &mut s);
    } else {
        w.expr(body, &mut s);
    }
    s
}

/// The `break`s and `continue`s of one loop or `switch`.
struct Jumps<S> {
    is_loop: bool,
    breaks: Vec<S>,
    continues: Vec<S>,
}

struct Walker<'f, 's, F: JsFlow> {
    flow: &'f mut F,
    src: &'s str,
    /// For each enclosing `try`, the states where its block can throw.
    throws: Vec<Vec<F::State>>,
    jumps: Vec<Jumps<F::State>>,
}

fn is_nested_scope(kind: &str) -> bool {
    matches!(
        kind,
        "function_declaration"
            | "function_expression"
            | "function"
            | "arrow_function"
            | "generator_function"
            | "generator_function_declaration"
            | "method_definition"
            | "class"
            | "class_declaration"
            | "abstract_class_declaration"
    )
}

impl<F: JsFlow> Walker<'_, '_, F> {
    fn join_into(&self, into: &mut Option<F::State>, other: Option<F::State>) {
        match (into.as_mut(), other) {
            (_, None) => {}
            (None, Some(o)) => *into = Some(o),
            (Some(i), Some(o)) => self.flow.join(i, &o),
        }
    }

    fn join_all(&self, states: impl IntoIterator<Item = F::State>) -> Option<F::State> {
        let mut out = None;
        for s in states {
            self.join_into(&mut out, Some(s));
        }
        out
    }

    /// A point where the code can throw: the innermost `try` sees this state.
    fn may_throw(&mut self, s: &Option<F::State>) {
        if let (Some(t), Some(s)) = (self.throws.last_mut(), s) {
            t.push(s.clone());
        }
    }

    fn stmts(&mut self, n: Node<'_>, s: &mut Option<F::State>) {
        let mut c = n.walk();
        for child in n.named_children(&mut c) {
            if s.is_none() {
                return;
            }
            self.stmt(child, s);
        }
    }

    fn stmt(&mut self, n: Node<'_>, s: &mut Option<F::State>) {
        if s.is_none() {
            return;
        }
        match n.kind() {
            "statement_block" | "program" | "else_clause" => self.stmts(n, s),
            "expression_statement" | "lexical_declaration" | "variable_declaration" => self.expr_children(n, s),
            "if_statement" => {
                if let Some(c) = n.child_by_field_name("condition") {
                    self.expr(c, s);
                }
                let mut other = s.clone();
                if let Some(t) = n.child_by_field_name("consequence") {
                    self.stmt(t, s);
                }
                if let Some(e) = n.child_by_field_name("alternative") {
                    self.stmt(e, &mut other);
                }
                self.join_into(s, other);
            }
            "for_statement" => {
                if let Some(i) = n.child_by_field_name("initializer") {
                    self.stmt_or_expr(i, s);
                }
                let cond = n.child_by_field_name("condition");
                let always = cond.is_none_or(|c| matches!(self.text(c).trim_end_matches(';').trim(), "" | ";" | "true"));
                self.looped(n.child_by_field_name("body"), cond, n.child_by_field_name("increment"), false, always, s);
            }
            "for_in_statement" => {
                if let Some(r) = n.child_by_field_name("right") {
                    self.expr(r, s);
                }
                self.looped(n.child_by_field_name("body"), None, None, false, false, s);
            }
            "while_statement" => {
                let cond = n.child_by_field_name("condition");
                let always = cond.is_some_and(|c| self.text(c).trim_matches(|ch| ch == '(' || ch == ')' || ch == ' ') == "true");
                self.looped(n.child_by_field_name("body"), cond, None, false, always, s);
            }
            "do_statement" => {
                let cond = n.child_by_field_name("condition");
                let always = cond.is_some_and(|c| self.text(c).trim_matches(|ch| ch == '(' || ch == ')' || ch == ' ') == "true");
                self.looped(n.child_by_field_name("body"), cond, None, true, always, s);
            }
            "return_statement" => {
                self.expr_children(n, s);
                *s = None;
            }
            "throw_statement" => {
                self.expr_children(n, s);
                self.may_throw(s);
                *s = None;
            }
            "break_statement" => {
                if let (Some(j), Some(st)) = (self.jumps.last_mut(), s.take()) {
                    j.breaks.push(st);
                }
            }
            "continue_statement" => {
                if let (Some(j), Some(st)) = (self.jumps.iter_mut().rev().find(|j| j.is_loop), s.take()) {
                    j.continues.push(st);
                }
            }
            "try_statement" => self.try_statement(n, s),
            "switch_statement" => self.switch_statement(n, s),
            "labeled_statement" => {
                if let Some(b) = n.child_by_field_name("body") {
                    self.stmt(b, s);
                }
            }
            k if is_nested_scope(k) => {}
            "export_statement" => {
                if let Some(d) = n.child_by_field_name("declaration") {
                    self.stmt(d, s);
                }
            }
            "empty_statement" | "debugger_statement" | "comment" | "import_statement" => {}
            _ => self.expr_children(n, s),
        }
    }

    fn stmt_or_expr(&mut self, n: Node<'_>, s: &mut Option<F::State>) {
        if matches!(n.kind(), "lexical_declaration" | "variable_declaration" | "expression_statement" | "empty_statement") {
            self.stmt(n, s);
        } else {
            self.expr(n, s);
        }
    }

    /// A loop, walked twice. `always`: the condition never ends it.
    fn looped(&mut self, body: Option<Node<'_>>, cond: Option<Node<'_>>, update: Option<Node<'_>>, do_while: bool, always: bool, s: &mut Option<F::State>) {
        let entry = s.clone();
        let mut start = entry.clone();
        let mut exits: Vec<F::State> = Vec::new();
        for _ in 0..2 {
            let mut cur = start.clone();
            if !do_while {
                if let Some(c) = cond {
                    self.stmt_or_expr(c, &mut cur);
                }
                if !always {
                    exits.extend(cur.clone());
                }
            }
            self.jumps.push(Jumps { is_loop: true, breaks: Vec::new(), continues: Vec::new() });
            if let Some(b) = body {
                self.stmt(b, &mut cur);
            }
            let j = self.jumps.pop().expect("pushed above");
            for c in j.continues {
                self.join_into(&mut cur, Some(c));
            }
            if do_while {
                if let Some(c) = cond {
                    self.expr(c, &mut cur);
                }
                if !always {
                    exits.extend(cur.clone());
                }
            } else if let Some(u) = update {
                self.expr(u, &mut cur);
            }
            exits.extend(j.breaks);
            let mut next = entry.clone();
            self.join_into(&mut next, cur);
            start = next;
        }
        *s = self.join_all(exits);
    }

    fn try_statement(&mut self, n: Node<'_>, s: &mut Option<F::State>) {
        let handler = n.child_by_field_name("handler");
        let finalizer = n.child_by_field_name("finalizer");
        self.throws.push(Vec::new());
        let mut out = s.clone();
        if let Some(b) = n.child_by_field_name("body") {
            self.stmt(b, &mut out);
        }
        let throws = self.throws.pop().expect("pushed above");
        match handler {
            Some(h) => {
                // The `catch` runs from wherever the block could throw.
                let mut caught = self.join_all(throws.iter().cloned());
                if caught.is_some()
                    && let Some(body) = h.child_by_field_name("body")
                {
                    self.stmt(body, &mut caught);
                }
                self.join_into(&mut out, caught);
            }
            None => {
                if let Some(outer) = self.throws.last_mut() {
                    outer.extend(throws.iter().cloned());
                }
            }
        }
        if let Some(f) = finalizer {
            match out {
                Some(_) => self.stmt(f, &mut out),
                None => {
                    // Every path left the block; `finally` still runs on the way out.
                    let mut gone = self.join_all(throws);
                    if gone.is_some() {
                        self.stmt(f, &mut gone);
                    }
                }
            }
        }
        *s = out;
    }

    fn switch_statement(&mut self, n: Node<'_>, s: &mut Option<F::State>) {
        if let Some(v) = n.child_by_field_name("value") {
            self.expr(v, s);
        }
        let Some(body) = n.child_by_field_name("body") else { return };
        let disc = s.clone();
        let mut fall: Option<F::State> = None;
        let mut has_default = false;
        self.jumps.push(Jumps { is_loop: false, breaks: Vec::new(), continues: Vec::new() });
        let mut c = body.walk();
        for case in body.named_children(&mut c) {
            if !matches!(case.kind(), "switch_case" | "switch_default") {
                continue;
            }
            has_default |= case.kind() == "switch_default";
            let mut cur = disc.clone();
            self.join_into(&mut cur, fall.take());
            if let Some(v) = case.child_by_field_name("value") {
                self.expr(v, &mut cur);
            }
            let mut cc = case.walk();
            for st in case.children_by_field_name("body", &mut cc) {
                self.stmt(st, &mut cur);
            }
            fall = cur;
        }
        let j = self.jumps.pop().expect("pushed above");
        let mut out = fall;
        for b in j.breaks {
            self.join_into(&mut out, Some(b));
        }
        if !has_default {
            self.join_into(&mut out, disc);
        }
        *s = out;
    }

    fn text(&self, n: Node<'_>) -> &str {
        n.utf8_text(self.src.as_bytes()).unwrap_or_default()
    }

    fn expr_children(&mut self, n: Node<'_>, s: &mut Option<F::State>) {
        let mut c = n.walk();
        for child in n.named_children(&mut c) {
            self.expr(child, s);
        }
    }

    fn expr(&mut self, n: Node<'_>, s: &mut Option<F::State>) {
        if s.is_none() {
            return;
        }
        match n.kind() {
            k if is_nested_scope(k) => {}
            "call_expression" | "new_expression" => {
                let callee = n.child_by_field_name("function").or_else(|| n.child_by_field_name("constructor"));
                if let Some(f) = callee {
                    self.expr(f, s);
                }
                if let Some(a) = n.child_by_field_name("arguments") {
                    self.expr_children(a, s);
                }
                self.may_throw(s);
                if let Some(st) = s.as_mut()
                    && !self.flow.call(n, st)
                {
                    *s = None;
                }
            }
            "await_expression" | "yield_expression" => {
                self.expr_children(n, s);
                if let Some(st) = s.as_mut() {
                    self.flow.suspend(n, st);
                }
                if n.kind() == "await_expression" {
                    self.may_throw(s);
                }
            }
            "binary_expression" if matches!(n.child_by_field_name("operator").map(|o| o.kind()), Some("&&" | "||" | "??")) => {
                if let Some(l) = n.child_by_field_name("left") {
                    self.expr(l, s);
                }
                let mut right = s.clone();
                if let Some(r) = n.child_by_field_name("right") {
                    self.expr(r, &mut right);
                }
                self.join_into(s, right);
            }
            "augmented_assignment_expression" if matches!(n.child_by_field_name("operator").map(|o| o.kind()), Some("&&=" | "||=" | "??=")) => {
                if let Some(l) = n.child_by_field_name("left") {
                    self.expr(l, s);
                }
                let mut right = s.clone();
                if let Some(r) = n.child_by_field_name("right") {
                    self.expr(r, &mut right);
                }
                self.join_into(s, right);
            }
            "ternary_expression" => {
                if let Some(c) = n.child_by_field_name("condition") {
                    self.expr(c, s);
                }
                let mut other = s.clone();
                if let Some(t) = n.child_by_field_name("consequence") {
                    self.expr(t, s);
                }
                if let Some(a) = n.child_by_field_name("alternative") {
                    self.expr(a, &mut other);
                }
                self.join_into(s, other);
            }
            _ => self.expr_children(n, s),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use snipe_core::Language;

    /// Records, for each call to `mark()`, whether another may have run
    /// before it on some path, and counts suspensions on the way.
    struct Marks<'s> {
        src: &'s str,
        seen: Vec<(String, bool)>,
    }

    impl JsFlow for Marks<'_> {
        type State = bool;
        fn join(&self, into: &mut bool, other: &bool) {
            *into |= *other;
        }
        fn call(&mut self, call: Node<'_>, s: &mut bool) -> bool {
            let f = call.child_by_field_name("function").map(|f| f.utf8_text(self.src.as_bytes()).unwrap_or_default());
            let args = call.child_by_field_name("arguments").map(|a| a.utf8_text(self.src.as_bytes()).unwrap_or_default().to_owned());
            match f {
                Some("mark") => {
                    self.seen.push((args.unwrap_or_default(), *s));
                    *s = true;
                }
                Some("stop") => return false,
                _ => {}
            }
            true
        }
    }

    fn walk_of(body: &str) -> Vec<(String, bool)> {
        let src = format!("function f() {{\n{body}\n}}\n");
        let root = snipe_lang::parse(Language::Javascript, &src);
        let f = root.root().get_inner_node().named_child(0).unwrap();
        let mut marks = Marks { src: &src, seen: Vec::new() };
        walk(&mut marks, f.child_by_field_name("body").unwrap(), &src, false);
        marks.seen.dedup();
        marks.seen
    }

    fn after(body: &str) -> Vec<bool> {
        walk_of(body).into_iter().map(|(_, s)| s).collect()
    }

    #[test]
    fn branches_join_and_exits_end_a_path() {
        assert_eq!(after("if (a) { mark(1); } mark(2);"), [false, true]);
        assert_eq!(after("if (a) { mark(1); return; } mark(2);"), [false, false]);
        assert_eq!(after("if (a) { mark(1); } else { mark(2); }"), [false, false]);
        assert_eq!(after("a ? mark(1) : mark(2); mark(3);"), [false, false, true]);
        assert_eq!(after("a && mark(1); mark(2);"), [false, true]);
        assert_eq!(after("if (a) { mark(1); stop(); } mark(2);"), [false, false]);
    }

    #[test]
    fn loops_are_walked_twice() {
        assert_eq!(walk_of("for (const x of xs) { mark(1); }"), [("(1)".to_owned(), false), ("(1)".to_owned(), true)]);
        assert_eq!(after("while (a) { if (b) { mark(1); break; } } mark(2);"), [false, true]);
        assert_eq!(after("for (;;) { mark(1); return; }"), [false]);
    }

    #[test]
    fn a_catch_starts_where_the_block_can_throw() {
        // The throw in `g()` comes before `mark(1)`.
        assert_eq!(after("try { mark(g()); } catch (e) { mark(2); }"), [false, false]);
        assert_eq!(after("try { mark(1); g(); } catch (e) { mark(2); }"), [false, true]);
        // `mark(1)` itself can throw before it runs.
        assert_eq!(after("try { mark(1); } catch (e) { mark(2); }"), [false, false]);
        assert_eq!(after("try { mark(1); } finally { mark(2); }"), [false, true]);
    }

    #[test]
    fn switch_falls_through_and_nested_functions_are_skipped() {
        assert_eq!(after("switch (k) { case 1: mark(1); case 2: mark(2); break; default: mark(3); }"), [false, true, false]);
        assert_eq!(after("cb(() => mark(1)); mark(2);"), [false]);
    }
}
