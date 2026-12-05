---
type: Handoff
name: W-158
description: "Arpit, 2026-10-30: one file for every rule's exceptions — .snipeignore, today limited to the two test-coverage rules, extended to any rule, each line with a reason and an expiry or forever."
item: W-158
filed: 2026-10-30
filed_by: "Arpit (Claude app, Opus 5.5)"
updated: 2026-11-05
updated_by: "Claude Code (Opus 5.5)"
ball: done
---

# W-158 — `.snipeignore` holds the exceptions for every rule, not just test coverage

## At a glance

| step | what we do | what it gives us | state |
|---|---|---|---|
| 1 | Let each `.snipeignore` line name the rules it exempts | one file lists every exception in the repo | ✅ 2026-10-31 |
| 2 | Keep today's checks for every line: a reason, `expires=` or `forever`, `on_touch`, stale and incomplete lines flagged | no silent, endless exception | ✅ 2026-10-31 |
| 3 | The decider rules on reasons for `"off"` and scope exceptions in `snipe.toml` | the config's exceptions held to the same bar | ✅ ruled 2026-11-05 — A (below) |
| 4 | Build the ruling: `reason` on a rule entry set to `"off"` (in `[rules]` or a scope), `[rules] require_reason` (default `false`); SR-CONFIG decision 11c | an `"off"` that says why | ✅ 2026-11-05 |

**Ruled 2026-11-05 — option A. Arpit (voice):** *"Go with the recommendation."*; then (text) *"file it."* A rule entry that sets `severity = "off"` — in `[rules]` or in a `[scope.<name>]` — may carry `reason = "<text>"` (`"py/no-print" = { severity = "off", reason = "CLI tool: print is the output" }`); `[rules] require_reason` (default `false`, so no config breaks) makes it mandatory. Recorded as [SR-CONFIG](../../records/0110_config.md) decision 11c. **Next (agent):** build it — the schema, the loader, the finding when `require_reason` is on, `config --print` showing the reason.

**Arpit, 2026-10-30 (voice):** *"There could be one file where we can list all of these down."* After hearing the 10-26 design: *"Perfect, then we are good."*

**Model:** Sonnet: SR-BASELINE decision 12 already defines the line, its checks and its tests. This widens the scope from two rules to any rule.

## Goal

`.snipeignore` is the one file for file- and function-level exceptions to **any** rule. Every line carries the rules, a reason, and an expiry or `forever`. Every line is listed by `snipe exceptions`.

## Definition of done

| DoD | what | state |
|---|---|---|
| 1 · rule ids on the line | a line is `<target> <rule-id>[,<rule-id>…] [keys]: <reason>`. The target is a glob or `<path>#<qualified name>`; a rule id may be a namespace (`js/*`). `#` opens a comment only at line start | ✅ 2026-10-31 |
| 2 · old lines | a line with no rule id keeps meaning `graph/untested-function` and `graph/function-coverage` for one minor release, with one warning naming the new spelling (as `[[overrides]]` → `[scope.<name>]`) | ✅ 2026-10-31 |
| 3 · same bar | `snipe/incomplete-ignore` and `snipe/stale-ignore` cover every line. An unknown rule id is incomplete and exempts nothing. `require_expiry`/`require_on_touch` move from `[coverage.ignore]` to a section that is no longer coverage's (name it in SR-CONFIG); the old keys stay aliases for one minor release | ✅ 2026-10-31 |
| 4 · `on_touch` for any rule | `on_touch=error|warn|keep` and `on_touch_scope=file|function` behave as for coverage. `function` needs a JS, TS or Python function, otherwise it's a load error naming the line | ✅ 2026-10-31 |
| 5 · listed and served | `snipe exceptions` and MCP `list_exceptions` list each line once per rule, kind `snipeignore`; the LSP shows an exempted finding as the baseline's are shown (SR-EDITOR) | ✅ 2026-10-31 |
| 6 · tests | `ignore_file.rs` and a CLI test on real repos: a lint rule, a format-free rule, a namespace, a function target, stale and incomplete lines, an old-spelling line | ✅ 2026-10-31 |

## Built (2026-10-31)

- **Parser** (`crates/snipe-baseline/src/ignore_file.rs`): rule ids and `ns/*` after the target; a line with none is the old spelling (`LEGACY_RULES`).
- **Engine** (`crates/snipe-engine/src/snipeignore.rs`, new): load with id checks (unknown id, empty namespace, `snipe/` id → incomplete; a function target outside JS/TS/Python → load error naming the line); one warning for old-spelling lines; the exemption stage in `check`, `fix`, watch and `check_snippet`, before the baseline; `fix` applies no fix to an exempted finding; the line findings (incomplete, unreadable, expiring/expired, stale — a glob is stale against every file under the root) now run whenever the file exists; exceptions rows per named rule. `new_code.rs` reads the same lines per test rule.
- **Config**: `[snipeignore]` (SR-BASELINE, SR-CONFIG §1, schema, root only); `[coverage.ignore]` read with a deprecation warning; both at once is exit 2.
- **Editor**: `data.ignored` from the LSP, a `.snipeignore` chip and meta line on the card; the VS Code extension draws `ignored` as it draws `baseline`.
- **Judged when building:** no `info` finding for a broad line (`** js/*`) — it is listed by `snipe exceptions` with its reason and expiry like any other line (SR-BASELINE decision 12).

## Built (2026-11-05) — step 4

- **Config** (`crates/snipe-config`): `reason` on `RuleSetting::Full` (an empty one is none; on an entry that is not `"off"` it is exit 2); `[rules] require_reason` read out of `[rules]` at load (`RawConfig.require_reason`), root only, a non-bool or a placement elsewhere exit 2; `Config::offs_without_reason` lists every unexplained `"off"` in the project's own files — `[rules]`, scopes, `[[overrides]]`, profiles and their scopes — with its line; a preset's entries are not the project's. Scope merge keeps the reason of the entry that set the severity. `snipe.schema.json`: `reason`, and `rootRules` with `require_reason`.
- **Engine**: `snipe/off-without-reason` (`error`, `manual`, exception `Authored`) on the entry's line in `check` (and watch) and `fix` (`off_reason.rs`); `config --print` prints `rules.require_reason` and `rules."<id>".reason` with the entry that set it.
- **Judged when building:** a finding, not exit 2 — as `[exceptions] require_expiry` and `.snipeignore`'s reasons are; the run still reports everything else.
- **Tests:** `crates/snipe-cli/tests/config_reason.rs` (3), `resolve::tests::an_off_without_a_reason_is_listed_only_when_required`, the schema tests.

## Open question — the decider (ruled 2026-11-05, option A)

**Reasons in `snipe.toml`.** An inline `snipe-ignore` and a `.snipeignore` line must give a reason. A rule set to `"off"` in `[rules]` or in a scope needs none. Recommended: a `reason` key on a rule entry that turns a rule off (`"py/no-print" = { severity = "off", reason = "CLI tool: print is the output" }`), with `[rules] require_reason` (default `false`, so no existing config breaks) to make it mandatory. Rule on it, or leave `snipe.toml` as it is.

## Blockers

None for DoD 1–6. The open question holds only itself.

## Record affected

SR-BASELINE decision 12 (rewritten from "the test rules of new code" to every rule; it says "a general per-rule ignore file is a separate decision", and this is that decision); SR-CONFIG (where `require_*` lives); SR-LINTER decision 6 (the inline comment stays, and the file is its file-level twin).

## Hazards

- **The baseline is not this.** The baseline grandfathers counts with a deadline. `.snipeignore` exempts named targets. Keep both, and keep them distinct in `snipe exceptions`.
- **A broad glob plus a broad rule** (`** js/*`) is a silent off-switch. Consider an `info` finding for a line that exempts more than N files (open, judge when building).

## Reference

- [SR-BASELINE](../../records/0104_baseline-and-deprecations.md) decision 12: the file today.
- `crates/snipe-baseline/src/ignore_file.rs`: the parser and checks.
- `crates/snipe-cli/tests/tests_for_new_code.rs`: today's tests.
