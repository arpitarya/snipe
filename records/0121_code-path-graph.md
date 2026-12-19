---
type: Standing Record
kind: component
name: SR-CODE-PATH-GRAPH
title: "SR-CODE-PATH-GRAPH (0121) — a code-path graph for JavaScript: a per-function flow walk"
description: "The code-path graph for JavaScript — the routes through one function across await, loops and try — built as a per-function flow walk ported from the Python pass (W-189's option A, ruled 2026-12-18)."
status: accepted
date: 2026-11-09
feature: the JavaScript code-path graph
owns: []
laws: [L0, L5, L8]
timestamp: 2026-11-09T09:00:00Z
content_sha: ""
ratifies: "W-191 (2026-11-09): Arpit asked for the record now and its design from W-189. Accepted 2026-12-18 (Arpit, voice, on W-189's proposal): \"Whatever you proposed sounds good.\""
---

# SR-CODE-PATH-GRAPH — a code-path graph for JavaScript: a per-function flow walk

## §1 — For humans

**A code-path graph maps the routes through one function**: where control can
go at an `await`, around a loop, into a `catch`. Two JavaScript rules need
one — `js/require-atomic-updates` (a value read before an `await` and written
after it) and `js/no-multiple-promise-resolver-calls` (`resolve` or `reject`
reached twice). snipe has no such graph for JavaScript yet.

**Accepted 2026-12-18.** The shape is a flow walk over one function at a time,
ported from snipe's Python flow pass: no stored graph, only the state each
rule needs, computed when a rule asks ([proposal](../work/proposals/js-code-path-graph.md)).
W-204 builds it.

```mermaid
flowchart LR
    F["a JavaScript function"] --> G["its flow walk (one function)"]
    G --> R1["js/require-atomic-updates"]
    G --> R2["js/no-multiple-promise-resolver-calls"]
```

<details>
<summary><b>ASCII twin</b> — the same diagram, for terminals and diffs</summary>

```text
   a JavaScript function --> its flow walk (one function)    
                                 |--> js/require-atomic-updates
                                 '--> js/no-multiple-promise-resolver-calls
```

</details>

---

## §2 — For agents

### Context

The per-file semantic model answers which binding a name resolves to; it says
nothing about order of execution. Python has a flow pass for definite
assignment (SR-PY-INFERENCE); JavaScript has none. Two ported rows wait on one.

### Decision

1. **The shape: a flow walk per function** (decided 2026-12-18, W-189 option A).
   One function at a time, in execution order: branches join, loops are walked
   twice, `try`/`catch`/`finally` start from "maybe ran", `return`/`throw`/
   `break`/`continue` end a path; `await` and `yield` are suspension points.
   Nested functions and callbacks are their own walks. Nothing across calls.
2. **No stored graph.** The walk carries only what a rule asks — values read
   before a suspension; resolver calls so far — and keeps no basic blocks.
   A rule that needs reachability as such reopens this decision (option B,
   a real control-flow graph).
3. **It is built only when a rule that needs it is on** (L8), and gives the
   same answer with or without an agent (L5).

### Consequences

- W-189 owes the proposal; W-191 places this record under SR-PROJECT-GRAPH's
  overview of the graphs.

### As built (W-204, 2026-12-19)

- **The walk:** [`crates/snipe-semantic/src/js_flow.rs`](../crates/snipe-semantic/src/js_flow.rs), `snipe_semantic::js_flow::walk` and the `JsFlow` trait (`join`, `call`, `suspend`). A rule's state is its own type; the walk keeps no graph. A `catch` starts from the join of the states at every point in its `try` that can throw (a call or `new` once its arguments are evaluated, an `await`, a `throw`); a `try` with no `catch` hands those points to the enclosing one; `finally` runs after the block, or from those points when every path left it. A loop's condition literally `true` never ends it.
- **`js/no-multiple-promise-resolver-calls`** (preview, in no preset) runs on it from each `new Promise(executor)`, so the walk runs only while that rule is on (decision 3). On the pinned corpus (699 files) it finds 0.
- **`js/require-atomic-updates`** was built in 0.5.0 on its own walk ([`crates/snipe-native/src/js_parity/atomic.rs`](../crates/snipe-native/src/js_parity/atomic.rs), W-139), the same edges with its two sets; it stays there. Moving it onto `js_flow` changes no behaviour and is left until a third rule needs the walk.

### Alternatives considered

- **No record until the design is picked** — rejected by the decider
  (2026-11-09): the graph gets its record now.
- **A control-flow graph of basic blocks** (ESLint's code-path analysis,
  oxc's `oxc_cfg`) — not now: twice the work for two rules; `oxc_cfg` builds
  on another AST and would be dependencies (L11).
- **Across calls** — rejected: unbounded cost; ESLint is per function too.

### Reference (required)

- [`crates/snipe-semantic/src/py_flow.rs`](../crates/snipe-semantic/src/py_flow.rs) — the nearest thing snipe has: a flow pass over one Python scope.
- [`archive/open/W-189-js-code-path-graph-research.md`](../archive/open/W-189-js-code-path-graph-research.md) — the research (ruled 2026-12-18); the build is [W-204](../work/open/W-204-js-flow-walk.md).

### Veto condition

**Reopen this decision if:** the walk runs when no rule that needs it is on, either rule leaves `preview` without corpus counts, or a third rule needs reachability.

**How to check it:** `snipe bench` `check_cold_10k` is unchanged with default presets; `grep -L 'stability: preview' packs/js/rules/js/{require-atomic-updates,no-multiple-promise-resolver-calls}.md` prints nothing.

---

## References

*Every source this record cites, gathered in one place. An archived document is never listed here.*

**Records** — [SR-PY-INFERENCE](0120_python-inference.md) · [SR-PROJECT-GRAPH](0103_project-graph.md)

**Code**
- [`crates/snipe-semantic/src/js_flow.rs`](../crates/snipe-semantic/src/js_flow.rs)

- [`crates/snipe-semantic/src/py_flow.rs`](../crates/snipe-semantic/src/py_flow.rs)

**Project docs**

- [`archive/open/W-189-js-code-path-graph-research.md`](../archive/open/W-189-js-code-path-graph-research.md) · [`work/open/W-191-graph-records.md`](../work/open/W-191-graph-records.md)
