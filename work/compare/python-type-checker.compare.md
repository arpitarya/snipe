---
type: Compare
title: Ask the project's Python type checker, or not
description: "The fork W-177 closed on 2026-12-18: graph class facts now (W-205); the project's own checker parked until one offers a structured query API."
timestamp: 2026-12-18T08:45:00+05:30
---

> **Verdict:** decided 2026-12-18 (Arpit, voice: *"Whatever you proposed sounds good."*) · class facts in the project graph, no type checker · confidence: medium — ty 1.0 is new · **reopen-trigger:** ty or pyright ships a structured, versioned type-at-position query (CLI or protocol), not hover text.

## Context

SR-PY-INFERENCE decision 8: should Python rows needing a call's return or an imported class ask the project's own checker, as SR-TYPES asks the project's TypeScript? Detail: [proposal](../proposals/python-type-checker.md).

## Options

1. **Graph class facts** (picked) — W-205.
2. **The project's checker** — ty, pyright (hover over LSP only), mypy (`dmypy inspect`).
3. **Leave open.**

## Matrix

| | class half | call-return half | L5 same answer | L8 cost | L11 |
|---|---|---|---|---|---|
| graph facts | ✅ | ❌ | ✅ | only with `py/project` | none |
| project checker | ✅ | ✅ | ❌ differs by checker and by its presence | a project check per run | none installed, but one adapter each |
| leave open | ❌ | ❌ | ✅ | none | none |

## Consequences

The call-return rows stay open; each rule page says what it does not read.

## References

[SR-PY-INFERENCE](../../records/0120_python-inference.md) decision 8 · [SR-TYPES](../../records/0117_types.md) · [W-205](../../archive/open/W-205-python-class-facts.md)

## Reopen-trigger

ty or pyright ships a structured, versioned type-at-position query.
