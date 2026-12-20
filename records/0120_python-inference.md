---
type: Standing Record
kind: component
name: SR-PY-INFERENCE
title: "SR-PY-INFERENCE (0120) — Python rules that need more than syntax: four lazy layers over the per-file model, no type checker"
description: "How snipe answers the Python rules whose question is not about syntax — scope facts, definite assignment, an in-file class hierarchy, the type of a value a literal or an annotation gives — without a type checker: queries on the per-file semantic model, a flow pass on one scope, a class table built from the tree, and literal typing; each lazy, each only when a rule asks; the rows that need a real checker stay open with their question. Built (W-174, 2026-11-08 and 2026-11-09): the scope-facts and flow layers, the class table with an attribute table, and the literal-typing rows; 37 of 38 rows, the last awaiting a re-rule."
status: accepted
date: 2026-11-08
feature: "Python scope, flow, class-hierarchy and value-type rules"
owns:
  - crates/snipe-native/src/py_scope.rs
  - crates/snipe-native/src/py_flow.rs
  - crates/snipe-native/src/py_classes.rs
  - crates/snipe-native/src/py_values.rs
laws: [L0, L2, L3, L4, L5, L8, L11]
timestamp: 2026-11-08T00:00:00Z
content_sha: ""
ratifies: "W-174 (2026-11-08): the plan was the item's own — the proposal, then the cheapest layer first; the one question for the decider, a type checker as the project's own tool, is decision 8."
---

# SR-PY-INFERENCE — Python rules that need more than syntax: four lazy layers over the per-file model, no type checker

## §1 — For humans

**The decision in one line.** [SR-TYPES](0117_types.md) gives TypeScript rules a type program. Python has none, and snipe ships none. The Python rules that need more than syntax are answered in **four layers, cheapest first, each built only when a rule that needs it is on**: questions about *scope* (answered by the per-file model), about *flow* (is this name bound on every path to this read), about an *in-file class hierarchy*, and about the type of a *literal or an annotated name*. A row that needs what only a real type checker knows stays unbuilt, with its exact question written down.

**Why not a checker.** A Python type checker is a large dependency, not the project's own tool the way a project's TypeScript is, and [L11](0013_LAW-11-dependencies.md) lets no dependency in without the decider. The four layers answer, honestly and with a stated narrowness, more than half of the 38 rows the first Python round could not write; the rest wait on one ruling (decision 8).

```mermaid
flowchart LR
    R["a py/* native rule"] --> Q{"which question?"}
    Q -->|"scope"| M["per-file model<br/>(lookup, nonlocal, class scope)"]
    Q -->|"flow"| F["python_flow on one scope<br/>(definite assignment)"]
    Q -->|"class hierarchy"| C["class table from the tree<br/>(in-file C3 MRO)"]
    Q -->|"literal / annotation type"| V["literal typing in one file"]
    Q -->|"a call's return, an imported class"| X["stays open: a checker, or the graph"]
    M --> O["a finding, or none"]
    F --> O
    C --> O
    V --> O
```

<details>
<summary><b>ASCII twin</b></summary>

```text
   py/* native rule --> scope? ---------> per-file model            --\
                    --> flow? ----------> python_flow (one scope)    ---+--> finding
                    --> hierarchy? -----> class table, in-file MRO   ---|
                    --> literal type? --> literal typing, one file   --/
                    --> a call's return, an imported class --> stays open (decision 8)
```

</details>

---

## §2 — For agents

### Context

[SR-TYPES](0117_types.md) asks a TypeScript the project already has. Python offers no such thing: the per-file model of [SR-SEMANTIC-MODEL](0123_semantic-model.md) knows which binding a name resolves to, not what a value is, which class derives from which, what a call returns, or whether a name is bound on this path. Round one of the Ruff and Pylint port (W-139) therefore left 38 rows unwritten rather than fake them from syntax, and filed them as [W-174](../archive/open/W-174-python-inference.md), each with its question. Upstream behaviour is Ruff 0.16.9 (source and fixtures, MIT) and Pylint 4.1.3 (behaviour from its functional tests only, never its code; [L2](0004_LAW-2-foss-dependencies.md)).

### Decision

1. **Scope.** Python rules in the `python` pack whose question is none of syntax, the model's name resolution, or an adapter's. They are native rules ([SR-ARCHITECTURE](0108_architecture.md) decision 15b), `stability: preview` and in no preset until corpus counts and promotion say otherwise ([SR-RULE-AUTHORING](0113_rule-authoring.md)).
2. **Four layers, each answering one question group; a rule uses the cheapest that answers its question.**

   | group | layer | where | what it knows |
   |---|---|---|---|
   | scope facts | queries on the per-file model | `snipe-semantic` `SemanticModel::lookup`, `nonlocal_bound`, `scope_starting_at` | which binding a name read at a byte offset finds (own scope only before that offset, enclosing functions and the module whole, class scopes skipped); whether an enclosing function binds a `nonlocal` name; the scope of a `def` or `class` |
   | flow | `snipe_semantic::python_flow`, a pass over **one** module or function ([SR-PY-FLOW](0124_python-flow.md)) | `crates/snipe-semantic/src/py_flow.rs` | for each read of a name the scope binds: bound on every path, on some paths (and whether an `if` or a possibly-empty loop made the difference), or on none |
   | class hierarchy | a class table the rule builds from the tree | `crates/snipe-native/src/py_classes.rs` | the classes of **this file**, their bases by name, their methods and decorators, the C3 linearization over them; a base the file imports is opaque |
   | value type | literal typing | `crates/snipe-native/src/py_values.rs` | the type a literal, a `dict()`/`set()` call, a comprehension or an annotation (`dict[...]`, `set[...]`) gives a name bound once in its scope |

3. **The flow pass (`python_flow`)** is [SR-PY-FLOW](0124_python-flow.md)'s: how it walks a scope, what ends a path, what it will not decide. This record names it as the second layer and owns the rules that read it (decision 7).
4. **The class table.** Built by the rule from the file's `class_definition` nodes the first time a class rule fires on the file. Bases are looked up by name among the file's module-level classes; a base the file imports, a call, or a subscript makes the class's ancestry *open*, and a rule that needs the whole ancestry skips it. Cross-file bases resolve through the project graph ([SR-MODULE-GRAPH](0122_module-graph.md)): not built; the rows that need them stay open (decision 7). A parameter list is read the way the grammar nests it: `*args: T` and `**kwargs: T` are a `typed_parameter` wrapping the splat, and count as the variadic, never as a positional parameter (the first corpus run found Flask's `**kwargs: t.Any` read as one).
5. **Cost ([L8](0010_LAW-8-performance-budgets.md)).** Nothing here runs unless a rule that needs it is on. The model gains **methods only** — no field is filled while building it, so `check_cold_10k` is unchanged when none of these rules is on. The flow pass runs per scope when one of the three rules that read it fires on that scope; a rule that needs the class table builds it from the tree on that file. The rules are `preview`, so no default run turns them on. The first measured cost is recorded in W-139 once the corpus has run.
6. **No dependency.** The layers use `tree-sitter` and the per-file model already in the workspace. No type checker, no stub package, no network ([L5](0007_LAW-5-no-model-in-the-engine.md)).
7. **The rows, by layer.** Built (W-174): scope facts — `nonlocal-without-binding` (PLE0117), `builtin-attribute-shadowing` (A003), `missing-f-string-syntax` (RUF027), `used-dummy-variable` (RUF052), `unused-private-member`; flow — `used-before-assignment`, `possibly-used-before-assignment`, `undefined-loop-variable`, `possibly-unused-variable`, `looping-through-iterator`, `contextmanager-generator-missing-cleanup`; class hierarchy, in-file — the rows listed in W-174's item; value type — the rows listed there. **Second pass (W-174b, 2026-11-09):** `signature-differs`, `access-member-before-definition` (the class table gains each method's `self.x` reads and assignments, in source order), `non-iterator-returned`, `not-async-context-manager`, `redefined-variable-type` (literal typing plus a per-scope flow join: a branch starts from the state before it, and after it a name holds what the last branch that assigned it gave it), `invalid-format-index` and `missing-format-attribute` (a `str.format` field read against a literal's shape and the attribute table of CPython's builtin types). **Left, with the question each needs:** a class from another file (`arguments-differ` and the other override rows against a base the file imports; `abstract-class-instantiated` and `super-init-not-called` for an imported base) — *what are this class's bases' methods*, which the project graph's class facts would answer; a call's return or a receiver's type (`ASYNC212` on a client that is not built in the same scope; every row above answers only what the file itself states, so a value from a call to other code is unknown and never reported); `boolean-datetime` is not a question of inference: Pylint reports it only below Python 3.5, so under the 3.9+ floor it cannot fire — re-rule it `not-applicable` (the decider's, W-174); a rule whose dedupe with an existing rule is unclear is linked, not duplicated (Pylint's `assigning-non-slot` is `py/non-slot-assignment`).
8. **The question for the decider.** Should Python rows that need a call's return or an imported class's shape be answered by **the project's own type checker, found and asked like the project's TypeScript** ([SR-TYPES](0117_types.md) decision 5: snipe installs and pins nothing, so [L11](0013_LAW-11-dependencies.md) decision 2 reads it as no dependency)? That means choosing which one (`ty`, pyright, mypy), a versioned protocol, and the CLI/LSP surface it needs; it would be its own work item and its own record, and nothing here assumes it. Until the decider rules, those rows stay open.
   **Ruled 2026-12-18** (Arpit, voice, on W-177's [proposal](../work/proposals/python-type-checker.md): *"Whatever you proposed sounds good."*): **class facts from the project graph, no type checker.** The graph's `PyClass` gains methods, parameters and decorators, and the class rows follow an imported base through it (W-205). The call-return rows stay open; asking the project's checker is parked in [compare](../work/compare/python-type-checker.compare.md) until ty or pyright offers a structured, versioned type query.
   **Built in part 2026-12-19 (W-205 step 1):** `snipe_graph::PyClass` carries `metaclass`, `decorators` and `methods` (`PyMethod`: name, `async`, decorators, `PyParam`s with their kind and whether each has a default); `FACTS_VERSION` is `graph-facts-10`. The class rows do not read them yet (step 2).
   **Built 2026-12-20 (W-205 steps 2–3):** the class rows read an imported base. With the rule option `follow_imports` on (`py/project` sets it on 16 rows, at `py/pylint`'s level), `py_classes.rs` reads each module a `from m import Name` names through the file context, so the cache records the read and a change to the base re-checks the subclass; takes its graph facts (`graph-facts-11` adds `opaque`, `subscripted`, `assigns` and each method's `self_stores`); and follows re-exports and the imported class's own imported bases, up to 16 files. A base it cannot follow (a star import, `import m` then `m.Base`, a module outside the project, a call) leaves the ancestry open and the rule silent. `__slots__` and `__match_args__` are not in the facts. `method-hidden` reads no ancestry; its ancestor case is B-087.
   **Built 2026-12-20 (W-202):** `py/contextmanager-generator-missing-cleanup` flags the `with` clause, `py/modified-iterating-set` the iterated set, `py/consider-using-namedtuple-or-dataclass` the assignment's target — the smallest span ([SR-LAW-13](0015_LAW-13-flag-the-smallest-span.md)); what each infers is unchanged.

### Consequences

- 37 of the 38 rows have an answer in a layer; each rule page states what it does not read, so a finding is never more than the page says.
- Flow rules are heuristic where Pylint infers (a constant `if` condition, an iterator assigned through a helper): they under-report there and, in `try`/`except`, report the common real bug (a name bound only in the `try` body read in the handler).
- The class table's in-file limit is the main gap: until the project graph carries class facts, a class whose base is imported is invisible to the override rows. Naming that fact is the next step of this record.

### Alternatives considered

- **Embed or call a Python type checker now:** rejected without the decider (decision 8, [L11](0013_LAW-11-dependencies.md)).
- **Extend the model's build to record attribute accesses, flow and class bases for every Python file:** rejected — it would add to `check_cold_10k` for every run, rules or not ([L8](0010_LAW-8-performance-budgets.md)).
- **Port Pylint's astroid inference:** rejected — it is Pylint's code ([L2](0004_LAW-2-foss-dependencies.md)) and a type program in all but name.
- **Fake the rows from syntax (a name read before an assignment in text order):** rejected by W-139's own hazard — a rule that needs flow waits for flow.

### Reference (required)

- [`crates/snipe-semantic/src/py_flow.rs`](../crates/snipe-semantic/src/py_flow.rs) and [`crates/snipe-native/src/py_flow.rs`](../crates/snipe-native/src/py_flow.rs): the pass and the rules that read it; `cargo test -p snipe-native` and `snipe test packs/python` hold their cases.
- [`archive/open/W-174-python-inference.md`](../archive/open/W-174-python-inference.md): the 38 rows, each with its question, and what each slice built.

### Veto condition

**Reopen this decision if:** a layer runs without a rule that needs it being on; a rule of these layers is `stable` without the corpus counts and promotion that [SR-RULE-AUTHORING](0113_rule-authoring.md) asks; or a type checker, stub package or network call enters the engine for them.

**How to check it:** `grep -L 'stability: preview' packs/python/rules/py/{used-before-assignment,nonlocal-without-binding,looping-through-iterator}.md` prints nothing; `cargo tree -p snipe-semantic -e normal` lists no type checker; `snipe bench` `check_cold_10k` is unchanged with the pack's default presets (the rules are in none).

---

## References

*Every source this record cites, gathered in one place. An archived document is never listed here.*

**Records** — [SR-TYPES](0117_types.md) · [SR-SEMANTIC-MODEL](0123_semantic-model.md) · [SR-PY-FLOW](0124_python-flow.md) · [SR-ARCHITECTURE](0108_architecture.md) · [SR-MODULE-GRAPH](0122_module-graph.md) · [SR-RULE-AUTHORING](0113_rule-authoring.md) · [SR-LAW-2](0004_LAW-2-foss-dependencies.md) · [SR-LAW-5](0007_LAW-5-no-model-in-the-engine.md) · [SR-LAW-8](0010_LAW-8-performance-budgets.md) · [SR-LAW-11](0013_LAW-11-dependencies.md)

**Code**

- [`crates/snipe-native/src/py_scope.rs`](../crates/snipe-native/src/py_scope.rs) · [`py_flow.rs`](../crates/snipe-native/src/py_flow.rs) · [`py_classes.rs`](../crates/snipe-native/src/py_classes.rs) · [`py_values.rs`](../crates/snipe-native/src/py_values.rs)

**Project docs**

- [`archive/open/W-174-python-inference.md`](../archive/open/W-174-python-inference.md)
