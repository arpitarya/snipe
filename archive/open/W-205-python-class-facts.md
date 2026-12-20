---
type: Handoff
name: W-205
description: "Arpit, 2026-12-18 (Cowork voice): build W-177's option B — methods, parameters and decorators in the graph's Python class facts, so the class rows follow an imported base."
item: W-205
filed: 2026-12-18
filed_by: "Arpit (Cowork voice, Opus 5.5)"
updated: 2026-12-20
updated_by: "Claude Code (Opus 5.5)"
ball: done
---

# W-205 — Python class facts across files

## At a glance

| step | what we do | what it gives us | state |
|---|---|---|---|
| 1 | Extend `PyClass` (`crates/snipe-graph/src/facts.rs`) with methods (name, parameters with kinds and defaults, decorators) and class decorators; bump `FACTS_VERSION` | an imported class's shape | ✅ 2026-12-19 (`graph-facts-10`) |
| 2 | `py_classes.rs` follows an imported base through the graph (the per-file rule asks, as `Asked` already does) | the "not with an imported base" limit lifted | ✅ 2026-12-20 (`follow_imports`, `graph-facts-11`) |
| 3 | The 17 rows of [the proposal](../../work/proposals/python-type-checker.md) §1 re-pinned; each rule page updated | what each rule reads, stated | ✅ 2026-12-20 — 16 rows; `method-hidden` reads no ancestry (B-087) |

**Arpit, 2026-12-18 (voice):** *"Let's file this as work item. Whatever you proposed sounds good."*

**Model:** Opus.

## Goal

SR-PY-INFERENCE decision 8 built as ruled: class facts from the project graph, no type checker.

## Definition of done

| DoD | what | state |
|---|---|---|
| 1 · facts | the new fields, cached by content (L5); cold vs warm byte-identical | ✅ `a_class_carries_its_methods_parameters_and_decorators` (a facts value round-trips through the cache unchanged) |
| 2 · rules | the class rows follow imported bases only when `py/project` is on (L8: a default-preset cold check pays nothing) | ✅ the option is off unless set; off, `Imported::gather` returns before it reads anything |
| 3 · tests | `snipe test packs/python`; `cargo test -p snipe-graph -p snipe-native` | ✅ 915 rules, 8747 checks, 0 failed; 5 cross-file unit tests in `py_classes.rs`; a cross-file case and its no-option twin on each of the 16 pages |

## Blockers

None.

## Record affected

[SR-PY-INFERENCE](../../records/0120_python-inference.md) decision 8 (*As built*), [SR-MODULE-GRAPH](../../records/0122_module-graph.md) decision 12.

## Hazards

- A base reached through `*` imports, `__getattr__` or a call is not followed: the rule stays silent, never guesses.
- The call-return rows stay open ([compare](../../work/compare/python-type-checker.compare.md)).

## Step 1 built (2026-12-19)

`PyClass` in `crates/snipe-graph/src/facts.rs` gains `metaclass`, `decorators` and `methods`; each `PyMethod` has its name, `is_async`, decorators and `PyParam`s (name, kind — positional-only, positional, keyword-only, `*args`, `**kwargs`, a bare `*` or `/` — and whether it has a default). `FACTS_VERSION` → `graph-facts-10`. Test: `a_class_carries_its_methods_parameters_and_decorators`.

## Step 2, the plan

`py_classes.rs` builds a per-file `Table`. A class whose base is imported (`from pkg.mod import Base`) is *open* today. Step 2 resolves the import to its file the way the graph does, reads it through `FileContext::read` (so the cache records the question and a change to that file re-checks this one), runs `snipe_graph::extract` on it, and adds the base's `PyClass` to the table as a foreign class: its bases (followed again, to a depth limit), methods and decorators. Gate it on `py/project` (DoD 2) by an option the preset sets, so a default-preset check reads no other file. Then the 17 rows re-pinned, one at a time, each with a cross-file case.

## Step 2 and 3 built (2026-12-20) — closed

- **Facts** (`graph-facts-11`): `PyClass` also carries `opaque` (a base the graph cannot follow), `subscripted` and `assigns` (the names its body assigns: an enum's members); `PyMethod` carries `self_stores` (the attributes it sets on `self`). Test: `a_class_carries_its_assignments_self_stores_and_opaque_bases`.
- **Rules** (`crates/snipe-native/src/py_classes.rs`): with the rule option `follow_imports` on, `Imported::gather` reads each module a `from m import Name` names (a base, a call, a class pattern) through `FileContext::read`, so the cache records the read and a change to the base re-checks the subclass; takes its facts with `snipe_graph::extract`; and follows re-exports and the imported class's own imported bases, up to 16 files. The table holds the file's classes first, then the imported ones, with each file's own names; a base resolves in the file that names it. A finding is only ever on the file's own classes. `__slots__` and `__match_args__` are not in the facts, so a chain through an imported class stays unknown there.
- **Gate:** `py/project` sets `follow_imports` on the 16 rules, at `py/pylint`'s level (an options-only preset entry would turn a rule on at its default level, so the level is written out). A project that extends `py/project` alone now gets these 16 class rules too.
- **Pages:** each of the 16 says what it reads and declares the option; each `.cases.md` gained a cross-file case and its no-option twin. `pylint.csv` notes updated.
- **`method-hidden`** reads only the class's own methods, so an imported base changes nothing; Pylint's ancestor case is [B-087](../../work/BACKLOG.md).
