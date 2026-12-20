---
type: Proposal
title: Python rows across files — class facts in the project graph, no type checker
description: "W-177's proposal (Cowork, Opus 5.5, 2026-12-16): answer SR-PY-INFERENCE decision 8; ruled 2026-12-18 — option B, built as W-205; the type-checker option parked in work/compare/."
status: graduated
timestamp: 2026-12-18T08:45:00+05:30
---

# Python type checker or graph facts — W-177's proposal

**Ruled 2026-12-18** (Arpit, voice): *"Let's file this as work item. Whatever you proposed sounds good."* → **option B**, built as [W-205](../../archive/open/W-205-python-class-facts.md); option C parked with a reopen-trigger in [python-type-checker.compare.md](../compare/python-type-checker.compare.md).

## §1 — The gap is two problems

| half | rows | what they need |
|---|---|---|
| an imported class's shape | the 13 class-hierarchy rows (`inconsistent-mro`, `bad-super-call`, `non-parent-init-called`, `super-init-not-called`, `subclassed-final-class`, `overridden-final-method`, `invalid-enum-extension`, `abstract-class-instantiated`, `abstract-method`, `method-hidden`, `invalid-overridden-method`, `arguments-differ`, `arguments-renamed`) plus `signature-differs`, `access-member-before-definition`, `non-iterator-returned`, `not-async-context-manager` | the bases, methods, signatures and decorators of a class another file defines |
| a call's return | the value-type rows (`redefined-variable-type`, the format rows, the literal-typing rows) where the value comes from another file's function | the inferred return type |

## §2 — What exists already

- The graph has carried `PyClass { name, span, top, bases }` and the `python: { classes: ancestors }` query since W-185 (2026-11-19), after W-177 was filed. **Missing: methods, parameters, decorators.**
- `snipe-engine` already passes per-file rules' questions about other files (`Asked`, `crates/snipe-engine/src/watch.rs`).

## §3 — The type checkers (read 2026-12-16)

- **ty 1.0** shipped 2026-12-01 (Astral) as stable and recommended for production. As far as could be found, ty and pyright show types to other tools only through the language server (hover text), with no versioned query protocol.
- **mypy's daemon** has one: `dmypy inspect file.py:line:col` (`--show type|attrs|definition`).
- The three disagree on edge cases, and many projects run none.

## §4 — Options

| | shape | answers | cost |
|---|---|---|---|
| A | leave the rows open | nothing | none |
| **B** | add methods (name, parameters, decorators) and class decorators to the graph's `PyClass`; `py_classes.rs` follows an imported base through the graph | the class half | a facts bump; only with `py/project` on; no dependency; deterministic |
| C | ask the project's own checker, found like the project's TypeScript (SR-TYPES decision 5) | the call-return half too | a whole-project check per run (L8); one adapter per checker; answers differ by checker; nothing for a project with none |

## §5 — Recommendation (ruled)

**B now; C parked** until ty or pyright ships a structured, versioned type-query API. SR-PY-INFERENCE decision 8 answered: *class facts from the project graph, no type checker*.
