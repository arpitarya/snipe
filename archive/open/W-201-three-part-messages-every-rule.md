---
type: Handoff
name: W-201
description: "Arpit, 2026-12-16 (Cowork voice): rewrite every rule's message into L12's three parts, across all packs, then remove the migration switch."
item: W-201
filed: 2026-12-16
filed_by: "Arpit (Cowork voice, Opus 5.5)"
updated: 2026-12-19
updated_by: "Claude Code (Opus 5.5)"
ball: agent
---

# W-201 — Every rule's message rewritten for L12

## At a glance

| step | what we do | what it gives us | state |
|---|---|---|---|
| 1 | List every rule's message: 1,952 `message:` lines in `packs/*/rules` today, plus native rules | the size of the job | ✅ 1,952 pattern/graph/target rules + 1,023 `native:` rules (their text is built in Rust) |
| 2 | Rewrite them pack by pack into `what`, `why`, `after_fix`, each proven by `snipe test` | every message explains itself | ✅ the 1,952 done 2026-12-18; the 1,023 native rules 2026-12-19 |
| 3 | Remove W-200's migration switch; a plain-string `message:` no longer loads | the law is total | ✅ switched off 2026-12-18; the constant and the `Plain` form deleted 2026-12-19 |

**Arpit, 2026-12-16 (voice):** *"Create work items so that L9 and L10 can be implemented for all the laws."*

**Model:** Sonnet, one pack per session; Opus reviews a sample of each pack.

## Goal

Every first-party rule in all 27 packs, and every native and engine rule, carries an L12 message.

## Definition of done

| DoD | what | state |
|---|---|---|
| 1 · packs | all packs pass `snipe test` with W-200's checks on | ✅ 2,974 rules · 62,077 checks · 0 failed (2026-12-18) |
| 2 · natives | `crates/snipe-native` messages in three parts | ✅ 2026-12-19: 1,023 rules carry `why`/`after_fix`; the Rust text is `what` |
| 3 · switch | migration switch gone; SR-LAW-12's veto command prints nothing | ✅ 2026-12-19: the constant and `Message::Plain` are gone from the source |

## Blockers

None. W-200 (the schema and the checks) closed 2026-12-16. The loader takes both forms until step 3; `snipe test` checks only the three-part rules, so each pack it converts is proven as it goes. Count first: the packs hold 2,973 rule files, not 1,952 `message:` lines (a rule can carry more than one).

## Record affected

No SR affected beyond SR-LAW-12's consequence line.

## Hazards

- `why` must not be the rule title reworded. Write it from the rule's docs, not from its name.
- A mechanical rewrite will pass the empty checks and fail the spirit; review samples.

## What was done (2026-12-18)

Sonnet agents, one slice of about 65 rules each (30 slices), then a check by `snipe test` over every pack folder. 312 rules had no capture to name the spot; each got `(line $$LINE)`, a new built-in (SR-RULE-FORMAT decision 3b) that prints the line the match starts on and never the matched text, so a secret is not echoed. 200 rules had a capture added to their `match:` (on a node the pattern already named, or one new `has:` clause), so `what` could name the spot; every example still passes. Nine `ts/` type rules (`await-thenable`, `no-floating-promises`, …) are not exercised here (no TypeScript 7.1 on this machine; `snipe test` runs 0 checks on them), so their text and captures are unproven until W-105.

## What is left: the 1,023 native rules (DoD 2)

A `native:` rule builds its text in Rust (`NativeFinding.message`), so it has no `message:` block; its finding is one plain string with no `why` or `after_fix`. Proposed, not built: a native rule's `message:` block carries `why` and `after_fix` (templates with no captures; `$$LINE` allowed), the native's own text stays `what`, the loader refuses a native rule without both, and `snipe test` runs the same checks on it. The `what` strings that are constant in Rust then need the line or a name in them (234 construction sites in `crates/snipe-native/src`). This is a rule-format change (SR-RULE-FORMAT decision 3) and about 1,023 `why`/`after_fix` pairs to write, one pack folder per agent. `spell/inconsistent-term` builds its whole sentence in `crates/snipe-native/src/spell.rs` and ignores its file's `message:`.

## What was done (2026-12-19) — closed

Built the design above, in one change (Claude Code, Opus 5.5):

- **Loader** (`crates/snipe-rules/src/rule.rs`): `Message` is `Parts { what, why, after_fix }` or `Native { why, after_fix }`; `Plain` and `PLAIN_MESSAGES_ALLOWED` are deleted. A `native:` rule with no `message:`, a plain string, a missing part or a `what` does not load (SR-RULE-FORMAT decision 3).
- **Engine** (`crates/snipe-engine/src/lint.rs`, `project.rs`): a native finding's text becomes `what`, joined with the file's `why` and `after_fix`; `ts/type-error`'s `TS<code>: …` the same.
- **Messages**: all 1,023 native rules got a `message:` block. `why` is the rule's own **Why:** paragraph (its first sentence where the paragraph runs long); `after_fix` is written per rule.
- **`snipe test`** now runs L12's checks on native rules too. Five natives printed the same `what` for different findings and now name the spot: `js/max-lines` (the first line past the limit), `js/jsdoc-type-formatting` (the type), `js/prefer-get-or-insert-computed` (the value), `react/no-context` (the call as written), `react/error-boundaries` (the wrapped JSX or `use(…)`).
- **Proof**: every pack folder passes `snipe test` (0 failed); `cargo test` passes for `snipe-rules`, `snipe-native`, `snipe-engine`, `snipe-lsp` and `snipe-cli`. One test fails before and after this change, unrelated: `snipe-cli --test targets` `with_no_target_the_fix_is_suggest_and_says_which_line_makes_it_auto` (on this machine).
