---
type: Handoff
name: W-209
description: "Arpit, 2026-12-19 (voice): when rules are skipped because `preview` is off, snipe says `snipe/no-rules` (\"no rule pack is configured\") — wrong. It should say to set `preview = true`."
item: W-209
filed: 2026-12-19
filed_by: "Arpit (Claude project voice, Opus 5.5)"
updated: 2026-12-20
updated_by: "Claude project thread (Opus 5.5)"
ball: agent
---

# W-209 — Say "turn on preview", not "no rule packs", when preview rules are skipped

## At a glance

| step | what we do | what it gives us | state |
|---|---|---|---|
| 1 | When the presets turn on rules that are skipped only because they are `preview`, report that, with the count and the line to add (`preview = true`), instead of "no rule pack is configured" | a person whose packs are installed learns the one line that makes them run | ✅ |
| 2 | Also report it when *some* rules run but preview rules the presets asked for are skipped, which today makes no message at all | nobody thinks a file is clean when most of its rules never ran | ✅ |
| 3 | The same message in `check`, `fix`, `watch` and the editor (LSP), and tests for each case | the editor and the CLI agree (SR-EDITOR decision 3) | ✅ |

**Arpit, 2026-12-19 (voice, via the project chat):** *"So the item where preview set to true and rules pack are not installed. That is a bug. It should say that okay, you need to turn on preview. To get it."*

**Model:** Opus.

## What was seen

Found while writing tested config examples for each repo shape, against the **published 0.7.0** packages from npm and PyPI:

- A fresh folder with the real `node_modules` (`snipelint` 0.7.0 + `@snipelint/rules-js`), `snipe.toml` = `extends = ["snipe:js/recommended"]`, and `a.js` holding `debugger;` and `console.log(1);`. `snipe check a.js` printed only `snipe.toml:1:1 snipe/no-rules No rule pack and no local rule is configured … Run snipe init to install the rule packs`. The packs **were** installed: `snipe rules --why js/no-debugger` says `enabled by: snipe:js/recommended`.
- The rule file says `stability: preview`. Adding `preview = true` made the same run report `js/no-debugger` and `js/no-console`.
- In 0.7.0, nearly every pack rule is `preview`: in the npm packs, every rule in rules-js, -ts, -react, -nextjs, -node, -testing, -security-js, -security-ts, -tailwind, -data and -deps; 111 of 153 in rules-css.
- With the presets of a React app (they include some stable `css/*` rules), `check` reported **no message at all**, and the JS rules silently did not run.

## Where it comes from

- `crates/snipe-rules/src/ruleset.rs` `has_rules()`: true only if some rule is not `preview_blocked`.
- `crates/snipe-engine/src/lint.rs` `no_rules()` builds the one message; it is called from `lib.rs` (`check_source_in`, `check_document_with`), `fix.rs` and `watch.rs`.
- Preview gating is [SR-RULE-PACKS](../../records/0101_rule-packs.md) decision 9; `snipe/no-rules` is that record's decision 6.

## Definition of done

| DoD | what | state |
|---|---|---|
| 1 · message | packs installed, all rules preview → a finding that names the count of skipped preview rules and says to add `preview = true`; `snipe/no-rules` keeps its wording only when no pack and no local rule is loaded | ✅ |
| 2 · partial | some rules run, presets ask for skipped preview rules → the same note, once per run | ✅ |
| 3 · L12 | the message has the three parts of [L12](../../records/0014_LAW-12-every-message-explains-itself.md): what's off, why, what happens after the fix | ✅ |
| 4 · surfaces | `check`, `fix`, `watch`, the LSP; tests in `snipe-engine` and the LSP parity test | ✅ |
| 5 · records | SR-RULE-PACKS decisions 6 and 9 say what is reported; IMPLEMENTATION row | ✅ |

## Blockers

None. A new engine rule id (or keeping `snipe/no-rules` with a second wording) is the agent's choice, written into SR-RULE-PACKS in the same change.

## Record affected

[SR-RULE-PACKS](../../records/0101_rule-packs.md) decisions 6 and 9.

## Hazards

- **A bigger question, not in this item:** `snipe init`'s template (`templates/init/snipe.toml`) writes no `preview = true`, so a fresh `init` on 0.7.0 lints almost nothing. Whether `init` should write it, or rules should be promoted to `stable`, is the decider's call (SR-RULE-PACKS decision 9). This item only makes the gap visible.
- Count a preview rule turned on by name in `[rules]` as well as one from a preset. Never fire when `preview = true` is set.

## What was done (2026-12-20)

- **A new engine rule, `snipe/preview-off`** (info, `manual` — the `value` exception: turning preview on is the project's choice). It goes on the config file, once per run, and replaces `snipe/no-rules` whenever packs are loaded but preview rules the config turns on are skipped. Example: *"161 rules your config turns on are preview and did not run (`js/constructor-super`, `js/for-direction`, `js/getter-return` and 158 more); add `preview = true` to run them."* Its `why` says whether no rule ran or only the others did. Its `after_fix` says the next run checks against those rules and no file changes (L12).
- **Counted:** a blocked preview rule a preset turns on, or one `[rules]` names with a severity other than `off` (`RuleSet::preview_skipped`). Under `--rule`, only the named ones. Never with `preview = true`.
- **Surfaces:** `check`, `fix`, `watch` and the editor all go through `lint::rules_notice`. Tests: `crates/snipe-cli/tests/preview_off.rs`, 4 cases.
- `snipe/no-rules` keeps its wording, only when no pack and no local rule is loaded.
- **Left for the decider (the hazard above):** whether `snipe init` should write `preview = true`, or the rules should move to `stable`. This item only makes the gap visible. **Closed 2026-12-20.**
