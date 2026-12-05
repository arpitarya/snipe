---
name: snipe-fix
description: Fix snipe findings until the check is clean. Use when the user says "fix lint errors", "fix the snipe errors", "snipe is failing", "make the check pass", or when a snipe hook, a CI job or a snipe report has listed violations to resolve. Applies auto fixes, shows suggest fixes as diffs and applies them only once accepted, works through manual fixes step by step, and re-checks until clean. This is also the skill that carries every manual fix a rule does not assign to a more specific skill.
---

# snipe-fix — from findings to a clean check

Every snipe finding says how to fix it, in one of three classes: `auto`,
`suggest` or `manual`. Your job is to apply each class correctly and let
snipe — not you — decide when the code is clean.

## 1. Get the findings

Scope the work to what was asked:

- the files a hook or the user named, or
- the files changed on this branch, or
- the whole project when the user asks for that.

Run, with those paths:

- **MCP:** `check_paths` `{"paths": [...]}` (empty `paths` = the project).
- **CLI:** `snipe check <paths> --format json`.

If a report was pasted (a hook message, a CI log, a SARIF file), still re-run
the check locally: the report may be stale, and the local JSON carries the
edits and steps you need. For a CI failure, the `snipe-ci-triage` skill
reproduces it with the same flags first.

Group the diagnostics by `fix.class`.

## 2. `auto` — apply them all

`fix_paths` `{"paths": [...]}` (CLI: `snipe fix <paths>`). snipe applies
every `auto` fix, re-parses, verifies the file still parses, and loops to a
fixpoint; it never leaves a file broken. Read the `fixed[]` list it returns so
you can tell the user what changed. Do not re-do these edits by hand.

## 3. `suggest` — show, ask, then apply

A suggestion is mechanical but may change behaviour (for example `==` to
`===`). For each one:

1. Show the user the change as a diff: the file, the line, the old text and
   the replacement from `fix.edits` (byte offsets into the current file).
   Say which rule asks for it and why (`explain_rule` if needed).
2. Apply only what the user accepts.
   - All suggestions in a set of files accepted: `fix_paths`
     `{"paths": [...], "unsafe": true}` (CLI: `snipe fix --unsafe <paths>`).
   - Only some accepted: apply those edits yourself, exactly as given.
3. A rejected suggestion stays a finding. Tell the user; if they say the
   current code is intended, switch to `snipe-suppress`.

To preview without writing, add `"dry_run": true` (CLI: `--dry-run`).

## 4. `manual` — follow the steps exactly

Each manual diagnostic has `fix.steps`, numbered. For each one:

1. Call `explain_rule` `{"id": "<rule>"}` (CLI: `snipe explain <id>`) and
   read the summary, the **Why**, the steps and the Do/Don't examples.
2. If `explain_rule`'s `fix.skill` names a skill other than `snipe-fix`,
   follow that skill for this finding.
3. Do the steps in order, changing only what they require. When a step needs a
   decision only the user can make (a name, an API choice), ask.
4. Re-check that file before moving to the next finding.

**Tests for new code** (`graph/untested-function`, `graph/function-coverage`):
a test needs judgment, so snipe never writes one.

- Write a unit test that imports the function (or its module, if it is not
  exported) and calls it, in the test file the message names. A string such
  as `mock.patch("pkg.mod.f")` does not count as reaching `f`.
- For coverage, add cases for the lines the report shows as missed,
  regenerate the lcov report, and re-check with `--coverage <report>`.
- Exempting a function is the user's call: a `.snipeignore` line needs a
  reason, and `expires=` with `on_touch=`, or `forever`. Ask before adding one.

## A vulnerable dependency — `deps/vulnerable`

The finding names the version to move to. Apply its edit (a `suggest` fix:
show the diff first) or make the same change by hand: the range in the
manifest, or the override the message names for a transitive package. Then run
the install the message names (`npm install`, `uv lock`, …) so the lockfile
follows; never edit a lockfile by hand. With no clean version, tell the user:
replace the package, remove it, or add a dated `[deps] ignore` entry naming
the advisory — never an undated one.

## 5. Re-check until clean

Run the same check as in step 1. New findings can appear after a fix (a
moved block exposes another rule); handle them the same way. Stop when:

- no `error` or `warn` remains in scope, or
- what remains is only rejected suggestions or findings the user chose to
  keep — list them, with rule ids, in your summary.

If the same finding survives two honest attempts, stop and report it with the
rule id and what you tried; a rule that seems wrong is a job for
`snipe-debug-rule`, not for a workaround.

## Never

- **Never disable, loosen, eject or delete a rule**, and never change
  `snipe.toml` severities to make the check pass.
- **Never add a `snipe-ignore` comment to clear a finding** unless the user
  said the code is intended — then use `snipe-suppress`, with a reason.
- **Never apply a `suggest` fix the user has not accepted.**
- **Never declare the code clean yourself.** Only a clean snipe run does.
- **Never edit generated agent files**; they come from `snipe sync-agents`.
