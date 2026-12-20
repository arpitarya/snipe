---
type: Handoff
name: W-202
description: "Arpit, 2026-12-16 (Cowork voice): build L13: every diagnostic flags only the smallest span; the formatter reports per region with a region fix; no whole-file range is emitted."
item: W-202
filed: 2026-12-16
filed_by: "Arpit (Cowork voice, Opus 5.5)"
updated: 2026-12-20
updated_by: "Claude Code (Opus 5.5)"
ball: agent
---

# W-202 — Highlight only what is wrong (L13)

## At a glance

| step | what we do | what it gives us | state |
|---|---|---|---|
| 1 | The engine refuses to emit a range covering a whole file; `scope: file` rules anchor at line 1 with an empty range | no more whole-file squiggles | ✅ |
| 2 | `format/unformatted` emits one diagnostic per diff hunk, on that hunk's lines | each messy region flagged alone | ✅ |
| 3 | The editor offers "Format this region" and "Format file" on each one | fix one spot or all | ✅ |
| 4 | Audit every rule for ranges wider than their match; tighten them | the smallest span everywhere | ✅ 2026-12-20: every first-party rule passes (807 warnings → 0) |
| 5 | `snipe test` checks ranges against `Do`/`Don't` differences (decision 8) | regressions fail CI | ✅ 2026-12-20: a failure, not a warning; `laws.rs` covers it |

**Arpit, 2026-12-16 (voice):** *"I don't want the whole file to be flagged. I just want particular lines or just a smallest section whatever has the error to be highlighted."* Then: *"Create work items so that L9 and L10 can be implemented for all the laws."*

**Model:** Opus.

## Goal

[SR-LAW-13](../../records/0015_LAW-13-flag-the-smallest-span.md) decisions 1–8 built and enforced.

## Definition of done

| DoD | what | state |
|---|---|---|
| 1 · engine | whole-file ranges refused (exit 2); `scope: file` in the rule schema | ✅ `file_wide: true` stands in for `scope: file` (that key already means something); ruled 2026-12-18 |
| 2 · formatter | hunks from `snipe-format`'s diff; one finding each; region fix verified under L4 decision 9 | ✅ |
| 3 · editor | two code actions per region in `snipe-lsp`; `crates/snipe-lsp/tests/server.rs` covers them | ✅ |
| 4 · audit | rules reporting a wider range than their match listed and fixed | ✅ every first-party rule passes the range check |
| 5 · tests | `snipe test` range checks; a `laws.rs` case for L13 | ✅ the range check fails; `l13_snipe_test_fails_a_finding_wider_than_the_change` |

## Blockers

None: both decisions ruled 2026-12-18 (below). W-200 (closed 2026-12-16) was the other half.

## What the audit found (2026-12-16)

`snipe test` over all 27 packs: 0 failures, 853 range warnings on 324 rules (`js` 120, `py` 116, `testing` 21, `react` 15, the rest in 16 smaller namespaces) (decision 8's check — each `Don't` finding inside the lines that differ from its `Do`).

| kind | rules | what it is |
|---|---|---|
| **wider** | 205 (604 findings) | the finding covers a whole statement, loop, function or class, and the `Do` changes one line of it |
| **disjoint** | 119 | the finding sits on one line and the `Do` edits another (an import added at the top, a `@keyframes` defined first). Not too wide; decision 8's wording counts it, and it should not |

A `snipe` block names what to match and has no key that says which part of the match to flag, so a rule that matches a `for` statement flags the whole `for`. Tightening 205 rules without one means rewriting each rule's match so its root is the offending part (the `inside:` relation) and re-deriving every fix's targets: possible, and the larger and riskier job.

## Decisions for the decider

1. **`at: $CAPTURE` in the `snipe` block** (SR-RULE-FORMAT): the finding covers that capture's span; the match, the message and the fix are unchanged, so a rule is tightened by one added line. Without it, the 205 are rewritten one by one. *Recommended: add it.* Then the 205 are retuned (one pack per session), and `snipe test`'s range check turns from a warning into a failure, with decision 8 reworded so a finding on a line the `Do` leaves alone, because the `Do` adds a line elsewhere, passes.
2. **`file_wide: true`** (built, in SR-RULE-FORMAT and SR-LAW-13): L13 decision 3 says `scope: file`, but `scope:` already is the key for per-file against project rules, and `file` is its default. `file_wide: true` marks the three rules whose finding is the whole file (`js/no-barrel-files`, `js/no-restricted-syntax`, `py/unsorted-imports`); it draws an empty range at 1:1. *Recommended: keep it, and reword decision 3.*

**Arpit, 2026-12-18 (voice docket, Cowork):** on both — (1) `at: $CAPTURE`, the retune and the range check turned to a failure with decision 8 reworded; (2) `file_wide: true` kept and decision 3 reworded — *"Yes to both."* Written into [SR-RULE-FORMAT](../../records/0112_rule-format.md) decision 3g and [SR-LAW-13](../../records/0015_LAW-13-flag-the-smallest-span.md) decisions 3 and 8.

## Record affected

SR-LAW-13, SR-FORMATTER, SR-EDITOR, SR-RULE-FORMAT (`scope: file`).

## Hazards

- A hunk that can't be formatted alone (its layout depends on lines around it) offers only "Format file"; don't fake a region fix.
- Many small findings per file: check `perf` and the corpus counts.

## What was done (2026-12-19)

- **`at: $CAPTURE` built** (SR-RULE-FORMAT decision 3g): `crates/snipe-rules` parses it beside `match:` only, `crates/snipe-match` refuses a capture the match does not bind and gives `Match::flag()`, and the engine uses that span as the finding's range; the fix still replaces the match. Tests: `at_names_one_capture_beside_match_only`, `at_flags_the_capture_and_the_fix_keeps_the_match`.
- **Decision 8 reworded, built** (`crates/snipe-test`): the lines that differ are found by a longest common subsequence of lines, so a `Do` that only adds lines (an import, a definition first) passes. That took the warned `match:` rules from 205 to 175.
- **65 rules narrowed** by trying each capture of the rule as `at:` and keeping the first that clears every L13 warning with the rule's tests still green (`js` 30, `py` 14, `testing` 11, `ts` 3, `next` 2, `react` 2, `sec-js` 2, `node` 1).
- **Warnings: 807 → 474.** All 27 packs still pass `snipe test` with 0 failed.

## What is left (step 4)

| kind | rules | what it takes |
|---|---|---|
| `match:` on one comment or string token | 62 (the `js/jsdoc-*` text rules, most of them) | the problem is one line inside one token; no capture can name it. A way to flag a span inside a token (a regex group, or the line `$$LINE` names) is a design choice for the decider |
| `match:` with captures, none of which fits | 48 | a new capture on the offending node (a `has:` clause), one rule at a time |
| native | 87 | the range is set in Rust; each rule's `NativeFinding` start and end narrowed |
| graph | 3 | `json/package-deps-sorted`, `yaml/gha-action-schema`, `yaml/gha-workflow-schema` |

The check stays a warning until the list is empty (step 5).

## What was done (2026-12-20)

- **Arpit, 2026-12-20 (decision card):** *"Let one-line findings pass"* — a finding on one line passes the range check wherever it is (L13 decision 8). Built in `crates/snipe-test` (`range_checks`). With it and the 19 rules below, the warned rules went from 110 `match:`, 87 native and 3 graph to 82, 18 and 0.
- **19 more rules narrowed** with a new capture: a `has: {field: F, pattern: $AT_SPAN}` (or `nthChild: 1`) clause and `at: "$AT_SPAN"`, the first field that clears the check, each reviewed by hand (3 odd picks reverted, one retargeted): `css/no-self-nested-layer`, `css/use-layered-styles`, `css/use-named-layer`, `js/func-names`, `js/no-thenable`, `js/session-regeneration`, `py/cancel-scope-no-checkpoint`, `py/modified-iterating-dict`, `py/multi-line-summary-first-line`, `py/multi-line-summary-second-line`, `py/unused-async`, `py/using-constant-test`, `react/prefer-stateless-function`, `react/require-optimization`, `testing/playwright-prefer-ending-with-an-expect`, `testing/prefer-ending-with-an-expect`, `testing/valid-describe-callback`, `ts/explicit-module-boundary-types`, `py/bad-dunder-method-name`. Corpus counts unchanged (js, python, react, ts, css).
- **17 native rules narrowed** to the name, operand or line that is wrong: `react/hook-prefix`, `stencil/ban-exported-const-enums`, `js/consistent-function-style`, `py/too-many-public-methods`, `py/unbalanced-dict-unpacking`, `py/modified-iterating-set`, `py/consider-using-namedtuple-or-dataclass`, three ruff docstring checks (DOC202, DOC403, D209), `py/contextmanager-generator-missing-cleanup`, `tanstack-query/no-void-query-fn`, the tanstack-query property-order check, `css/named-grid-areas-no-invalid` (one finding per short row), `scss/selector-nest-combinators`, `js/template-indent`. Case positions re-pinned; corpus counts unchanged (js, python, react, stencil, tanstack-query, scss, css). Warnings 294 → 257; the one native left, `js/jsdoc-check-examples`, is in-token like the jsdoc rules.
- **Arpit, 2026-12-20 (decision card):** *"Add a regex span to at:"*. `at:` takes `{ capture: $NAME, regex: '…' }` (SR-RULE-FORMAT decision 3g), built in `snipe-rules` and `snipe-match`. The 31 JSDoc rules and `react/jsx-no-comment-textnodes` use it, each with the rule's own regex for the bad tag and its trailing context outside the group (tuned, then the six `-type` rules and `jsdoc-escape-inline-tags` reviewed by hand); `js/jsdoc-check-examples` flags the line of the example's first syntax error (`snipe_lang::first_syntax_error`). Warnings 257 → 134; every pack 0 failed; js and react corpus counts unchanged.
- **The last 50 `match:` rules** narrowed with `at:`'s `regex:` to the keyword (`else`, `async`, `except`, `default`, `export`), the tag line, or the call's first line, each pick reviewed against the rule (ten replaced by hand, e.g. `py/non-self-return-type` → `at: $R`, `py/docstring-tab-indentation` → the tabbed line, `js/no-identical-conditions` → the `else if` condition). Warnings 134 → 0; every pack 0 failed; js, python, react, ts, security-js and security-ts corpus counts unchanged.
- **Step 5 built:** `snipe test`'s range check is a failure (`crates/snipe-test` `range_checks`), with a `laws.rs` case. **Closed 2026-12-20.**
- **Not built, filed as B-088:** decision 8's second clause, "two separated differences produce two diagnostics" — a rule may rightly flag one problem whose `Do` edits two places (an import and a call), so it needs its own audit.
- **Warnings: 474 → 294** (before the natives). Left: 38 `match:` rules whose offending part is a keyword (`else`, `async`) no capture can name — ast-grep cannot capture an anonymous token — or a whole statement; 18 natives; the jsdoc in-token rules.
