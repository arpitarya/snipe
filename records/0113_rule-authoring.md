---
type: Standing Record
kind: component
name: SR-RULE-AUTHORING
title: "SR-RULE-AUTHORING (0113) — writing rules: by hand or with an agent skill, and always debuggable and testable"
description: "Defines the two ways a rule is written — by hand with scaffold and debug commands, or by an AI agent through the snipe-author-rule skill — and the debugging tools and four test levels every rule must pass whichever way it was written."
status: accepted
date: 2026-10-18
feature: "rule authoring, debugging and testing"
owns:
  - crates/snipe-test
  - crates/snipe-cli/tests/promotion.rs
  - scripts/corpus.py
  - scripts/corpus.json
  - scripts/ported-rule-demand.py
  - fixtures/port-rule
  - crates/snipe-cli/tests/port_rule.rs
laws: [L0, L3, L4, L5]
timestamp: 2026-11-05T12:00:00Z
content_sha: ""
---

# SR-RULE-AUTHORING — writing rules: by hand or with an agent skill, and always debuggable and testable

## §1 — For humans

**The decision in one line.** A rule can be written **by hand** or **by an AI agent through a skill**. Either way it lands as the same Markdown file ([SR-RULE-FORMAT](0112_rule-format.md)), and it's **accepted only by the deterministic test runner**, never by the agent's own judgement ([L5](0007_LAW-5-no-model-in-the-engine.md)).

| Path | Start | Iterate | Done when |
|---|---|---|---|
| By hand | `snipe new-rule <id> --lang …` | `snipe tree`, `snipe match --explain`, `snipe test --watch` | `snipe test <id>` is green and a human reviews the PR |
| With an agent | "make a rule that …" triggers the `snipe-author-rule` skill (or its subagent) | the agent uses the same commands, through the CLI or MCP | the same: `snipe test <id>` green, then human review |

```mermaid
flowchart LR
    H["by hand: new-rule"] --> R["rule.md + cases.md"]
    A["agent: snipe-author-rule skill"] --> R
    R --> D["debug: tree · match --explain · fix --trace"]
    D --> T["snipe test: examples · cases · invariants · corpus"]
    T -->|green| PR["human review"]
```

<details>
<summary><b>ASCII twin</b></summary>

```text
   by hand (new-rule) --+
                        +--> rule.md + cases.md --> debug (tree, match --explain, fix --trace)
   agent (skill)     ---+                       --> snipe test --green--> human review
```

</details>

---

## §2 — For agents

### Context

The decider asked that rules can be written manually or by an AI agent with a skill, and be debuggable and testable. The commands and test levels were described in chat but not owned by any record.

### Decision

1. **Hand-written.** `snipe new-rule` scaffolds the template ([SR-RULE-FORMAT](0112_rule-format.md) decision 8), and the author iterates with the debugging tools (decision 3) until `snipe test` is green.
2. **Agent-written.**
   - The `snipe-author-rule` skill, and its context-isolated subagent `snipe-rule-author` ([SR-AGENT-SURFACES](0102_agent-surfaces.md)), follows a fixed loop:
     1. Write a failing Don't example from the convention described.
     2. Inspect its tree (`snipe tree`, MCP `dump_tree`).
     3. Write the matcher.
     4. Choose the fix class ([L4](0006_LAW-4-every-rule-has-a-fix.md)).
     5. Write a Do/Don't pair for every declared language ([L3](0005_LAW-3-languages.md)).
     6. Add edge cases.
     7. Run `snipe test` until green.
   - The agent proposes; the test runner decides; a human merges. An agent never marks its own rule as passing ([L5](0007_LAW-5-no-model-in-the-engine.md) decision 6).
   - **Ported from another tool** (W-140, 2026-10-30, on Arpit's ask of that day: *"this is a rule that is in ESLint, or this is a rule that is there in PyLint, and any tool, and I want it in snipe. So write a rule for it."*). The `snipe-port-rule` skill and its subagent `snipe-rule-porter` ([SR-AGENT-SURFACES](0102_agent-surfaces.md) decision 11) run this loop with the source rule as its input, after checking no rule's `ported_from:` already names it. The source's documentation and tests are **read, never run** ([L5](0007_LAW-5-no-model-in-the-engine.md)); its invalid cases become the Don'ts, its valid cases the Dos, its edge cases the `.cases.md` — **written fresh**, never pasted from a copyleft source such as Pylint (GPL-2.0, [L2](0004_LAW-2-foss-dependencies.md)); its autofix suggests `auto` or `suggest`, none means `manual`. The rule is a project rule (`snipe new-rule`'s template, a project namespace), `ported_from: [<tool>/<rule>]`, `stability: preview`, and counts only when `snipe test` is green; its `**Why:**` says to delete it once a first-party pack ships the same `ported_from:`. Three ports are kept green in CI as the loop's evidence: ESLint `no-nested-ternary`, Pylint `global-statement` and stylelint `declaration-no-important`, in `fixtures/port-rule/` (`crates/snipe-cli/tests/port_rule.rs`).
     - **Who wants which port** is counted by `scripts/ported-rule-demand.py`, maintainer-run with `gh`, never in CI or the engine: public `.snipe/rules/` files by `ported_from:` (`gh search code`) and the issues the skill's opt-in share prompt opens on `arpitarya/snipe` (title `port: <tool>/<rule>`, label `ported-rule`); one row per source rule with repositories, issues and first seen, `--format json` for the same as data, `--from-json` and `--self-test` offline. The most wanted are candidates for the first-party packs (W-139).
   - **From review comments** (W-133, 2026-10-30). The `snipe-rules-from-reviews` skill ([SR-AGENT-SURFACES](0102_agent-surfaces.md) decision 10) hands each rule the decider approved to this loop, with the review evidence as its input: the reviewers' point, restated as one sentence, is the convention; the diff hunks they commented on are the first Don't examples, and the code as merged after the comment, where it changed, the first Do. The loop is unchanged: `snipe test` green, `stability: preview`, then today's violations frozen with `snipe baseline add --rule <id>` so only new code must obey. The rule file's `**Why:**` may link the pull requests; it names no reviewer.
3. **Debuggable.** Every tool is available both in the CLI and over MCP:

   | Question | Command |
   |---|---|
   | Is this rule active for this file, and from which source? | `snipe rules --why <id> --for <file>` |
   | What does the code look like to the engine? | `snipe tree <file> [--line n]` · `snipe tree --lang ts -e "<code>"` |
   | Which clause matched or failed, and what was captured? | `snipe match <id> <file> --explain` |
   | What did the fix do, and why was it accepted or rejected? | `snipe fix --dry-run --trace <file>` |
   | Why is this symbol "unused"? | `snipe graph why-unused <symbol>` · `snipe graph refs <symbol>` |
   | Which rule is slow? | `snipe check --timings` |
   | Engine internals | `SNIPE_LOG=debug` |

4. **Testable at four levels.** `snipe test [id] [--case <title>] [--watch]` runs them. The rule set it builds holds the one rule under test and no preset, so no preset's `git/*` settings ([SR-CONFIG](0110_config.md) decision 11b) reach it (`RuleSet::engine_settings` is empty): A rule that reads a data package is tested against the checkout's `data-packages/` table (`EngineOptions::data_packages`, set by `snipe-test`; W-175).

   | Level | Source | Checks |
   |---|---|---|
   | examples | the rule's `## Examples` (a fence may carry `options=<json>`, SR-RULE-FORMAT decision 5: the example runs with those options, and the compiled rule set is kept per options; a fence may also carry `python=3.10`, which runs the example and its cases under that Python target for a rule gated by `finding_target:`, SR-RULE-FORMAT decision 2d, W-183) | Don't fires · Do passes · fix(Don't) = Do (or Fixed) · fixpoint, for each language · tokens(Don't) ≠ tokens(Do) and tokens(Fixed): a Don't with the same token stream as a Do or Fixed makes the rule a layout rule, refused with the message *"a layout rule: it has the same tokens as the Do (line N), so the two differ only in layout, and layout belongs to the formatter (SR-FORMATTER decision 3)"*; a Don't the formatter (default options) lays out identically to a Do or Fixed whose tokens differ draws a warning naming the engine and B-045, never a failure ([SR-FORMATTER](0105_formatter.md) decision 3) |
   | cases | `<name>.cases.md` | exact diagnostics (`line:col rule`) and exact fixed output, per case |
   | invariants | frontmatter `invariant:` plus the built-ins | still parses · only the fix's range changed · deterministic · isolated across languages · rule-specific (e.g. `exports-unchanged`) |
   | corpus | `snipe test --corpus` (snipe's CI) | real pinned repos: invariants hold, every fix re-parses and is a fixpoint, finding counts are snapshotted |

   A project rule's multi-file example (a `files` fence of `// path` sections, [SR-MODULE-GRAPH](0122_module-graph.md) decision 6) is split by `snipe-test` into a virtual repo and checked as a set of files.

   A snippet checked as a set of files runs with its fence's `options=` too, as a one-file snippet does (W-130, 2026-10-30: the flag rules' examples name their accessors so).

   A file-scope rule's snippet whose first line names a file (`// path`, `# path` or `<!-- path -->`) is checked as a set of files too, so a native rule that reads the files around it (path, bytes, neighbours: [SR-ARCHITECTURE](0108_architecture.md) decision 15b) is tested on a virtual repo; "still parses" then counts each file in its own language. *(W-21, 2026-10-22.)* A header may end `+x` (`# run.py +x`): the file then has the executable bit, which a text cannot say; any other file of the snippet has none, and a snippet with no header has no bit to read (`FileContext::is_executable` is `None`). *(W-184, 2026-11-15.)*

   A type rule ([SR-TYPES](0117_types.md)) is checked at the examples, cases and corpus levels only when a type program can answer: the TypeScript `SNIPE_TYPESCRIPT` names, with Node on `PATH`; without one it is reported as a warning, never a pass or a failure (W-105). A rule that reads a provider's class table (its native rule names a provider; [SR-RULE-PACKS](0101_rule-packs.md) decision 19) is the same: checked only when `SNIPE_PROVIDER_ROOT` names a folder whose `node_modules` holds the provider and what it asks (`fixtures/tailwind`), otherwise a `not checked` warning (W-145).

   - **A multi-file example may name a plain-text config file** (W-132; [L3](0005_LAW-3-languages.md) decision 10): a `// CODEOWNERS` section (any name in `snipe_core::TEXT_CONFIG_FILES`) is a file of the virtual repo, so a rule that reads one can be tested; the file is never linted.
5. **Bugs become cases first.** A false positive or negative is fixed by adding the failing case, then changing the rule. The `snipe-debug-rule` skill enforces that order.
6. **Lifecycle.** A new rule starts `stability: preview` and becomes `stable` after a corpus run with no unexpressible false positives ([SR-RULE-PACKS](0101_rule-packs.md) decision 9).
   - **6a. The promotion criterion — RATIFIED 2026-10-27 as proposed** (the decider, 2026-10-27 (voice docket): *"Ratify."*; W-100). Decision 6 names no number and no evidence of a false positive; these four values are its measure, and `scripts/corpus.py promote --write` applies them. A preview rule passes when, on the corpus run that has just held its count:
     1. **Breadth:** at least **3** of its pack's pinned repos hold a file it reads (its `languages:` by extension, within its `files:` and outside its `exclude:`), and those repos hold at least **10** such files (`min_repos`, `min_files`).
     2. **No false positive:** a rule with findings has a review in `scripts/corpus.json`'s `promotion.reviewed` — a person's verdict on every finding, `false_positives = 0` — taken at the count the corpus gives now (a moved count voids it); a rule with **0** findings passes this clause (`zero_findings_is_evidence`: zero findings is zero false positives, but no proof the rule fires).
     3. **Its fix:** level 4 held — every fix it made on the corpus re-parses, is a fixpoint and keeps its `invariant:` (already a failure of the run).
     4. **Time:** its `since:` has shipped in at least **1** published release as preview (`min_releases_in_preview`).
     - The values live in `promotion.criterion`; the decider's ruling is written to `promotion.ratified` as its date and words. `promote --write --run <CI run URL>` then sets `stability: stable` on each passing rule and records the run in `promotion.promoted` — the rule's promotion history. Each promotion batch is a minor release ([SR-RULE-PACKS](0101_rule-packs.md) decision 9): a stable rule runs without `preview = true`.
     - **Agreement with the source tool** (the rule's `ported_from:` tool run over the same corpus) is the stronger evidence for clause 2 and replaces the human review once that tool runs in CI, which needs its ratification under [L11](0013_LAW-11-dependencies.md) — the same ruling as W-99's bench.
     - **On the 2026-10-27 corpus at these values:** 326 of the 620 preview rules in the 14 corpus packs pass, every one through a zero-finding count; 190 rules with findings wait for a review; stencil (one corpus repo) and the rules since 0.3.0 pass nothing. With `zero_findings_is_evidence = false`, none passes until a review lands.

### Consequences

- **`on_edit` changes no test** (W-166): `snipe test` applies every `auto` fix as `snipe fix` does, whatever the rule's `on_edit` ([SR-RULE-FORMAT](0112_rule-format.md) decision 2b).
- **Every rule carries tests by construction,** so writing one takes longer than a bare pattern.
- **Agent-written rules are only as good as their examples;** human review of the examples is the real gate.
- **Level 4 today:** `snipe test [target] --corpus <dir>` runs levels 1–3 and then every rule over every file under `<dir>` the engine reads: two runs agree, and each fix still parses, is a fixpoint and keeps the rule's `invariant:`. `--snapshot <file>` compares each rule's finding count with a `[findings]` TOML table, and a count that moved or is missing fails; `--update-snapshot` writes it. A pack's counts live in `packs/<pack>/corpus.toml`, and `crates/snipe-cli/tests/promotion.rs` refuses a pack rule marked `stable` whose id has no count there (decision 6), in every folder under `packs/` — as many as `FIRST_PARTY_PACKS` names, nine since 2026-10-24. **SCSS is in the corpus since 2026-10-27 (W-62):** Bootstrap 5.3.8 (`25aa8cc`, MIT) runs the `css` and `scss` packs and djangoproject.com the `scss` pack too, so fifteen packs have a corpus (`css-modules` waits on W-63's repository). **The spell pack is in the corpus since 2026-10-28 (W-103):** eleven of the fourteen repositories run `spell` (SR-SPELL decision 9 *the pinned corpus*), so sixteen packs have a corpus. The rules run on as many threads as the machine has, one rule per task, reported in the rules' order (W-126, 2026-11-08: one thread took 12.5 minutes on `python` here and ran past CI's 15).
- **Built (W-100, 2026-10-27): the promotion report.** `scripts/corpus.py promote [--pack P] [--rules]` reads each preview rule's front matter, its count in `packs/<pack>/corpus.toml`, the fetched repos and `scripts/corpus.json`'s `promotion` block, and prints per pack how many rules pass decision 6a and why each other one is held; `--self-test` checks the block and the verdict. CI's `corpus` job writes that report to its summary after the counts hold. The criterion is ratified (2026-10-27). **The first batch is promoted (W-100, 2026-10-28):** `promote --pack css --write --run https://github.com/arpitarya/snipe/actions/runs/40622778075` set `stability: stable` on the 42 `css` rules that pass, every one through a zero-finding count, and recorded each with that run in `promotion.promoted`; the other 30 `css` rules have findings no one has reviewed and stay `preview`.
- **Built (W-20, 2026-10-24):** the pinned corpus (`scripts/corpus.json`: 11 repositories at full commits, every one of the nine packs covered), the CI job that checks them out and runs `--corpus`, and each pack's `packs/<pack>/corpus.toml` snapshot. The corpus row's "the repo still builds and passes its own tests after fixes" was dropped by the decider, 2026-10-24 (W-20): CI installs no corpus repo's dependencies, which [L2](0004_LAW-2-foss-dependencies.md) decision 4 would bring into scope; level 4's re-parse, fixpoint and invariant checks stand. Until then the gate stops a `stable` rule without a count, and a count is only as good as the run that wrote it. No pack rule was `stable` until W-100's first batch (2026-10-28, above). `corpus.py fetch --repo <name>` checks out only the named repos — the `perf` job's three ([L8](0010_LAW-8-performance-budgets.md) decision 2).
  - **The four security packs joined the corpus with empty snapshots (W-53, 2026-10-25):** `security-js` on `full-stack-fastapi-template`, `html5-boilerplate` and `bulletproof-react`; `security-ts` on `full-stack-fastapi-template`, `ionic-framework` and `bulletproof-react`; `security-html` on `flask`, `html5-boilerplate` and `djangoproject.com`; `security-python` on `flask`, `starlette`, `full-stack-fastapi-template` and `djangoproject.com`. A pack folder with no rules yet passes `snipe test` with `0 rules · 0 checks · 0 failed`; a project or an id with none is still a usage error.
  - **`tanstack-query` joined the corpus (W-42, 2026-10-25):** `full-stack-fastapi-template`, `bulletproof-react` and TanStack Query's own repository (examples, docs and tests, MIT) run its rules, so the pack's new rules are counted before any enters `tanstack-query/recommended`. 13 repositories; `redux-toolkit` has no corpus yet.

- **Choices in `snipe test` (W-156, 2026-11-05; [L4](0006_LAW-4-every-rule-has-a-fix.md) decision 11).** A rule with labelled choices is proved per choice: each `Don't` is fixed with that choice (`fix --unsafe` with `FixOptions::choice`) and compared with its `#### Fixed (<label>)` block, then checked as a fixpoint that parses; a choice with no such block fails. The port-rule fixture's `manual` rules name their exception.

- **The tester runs each rule at its own rung (W-156, 2026-11-05).** `snipe test` builds the rule's config with no lowered `fix` ([SR-CONFIG](0110_config.md) decision 11d), so an example proves the rule's own class.
- **2026-11-15 (W-183):** a fence takes `python=<version>`, the Python target of the example (the tester has no `pyproject.toml`).
- **2026-11-08 (W-172):** `snipe test` reads a rule's cases on demand; results are unchanged.

- **Built 2026-12-16.** `snipe test` fails an empty or unfilled part, a `why` equal to the title or `what`, and a `what` that is the same for `Don't` examples that differ ([L12](0014_LAW-12-every-message-explains-itself.md) decision 6); it warns (not yet fails, W-202) on a finding outside the lines its `Do` changes ([L13](0015_LAW-13-flag-the-smallest-span.md) decision 8). (W-200 closed, W-202 built, 2026-12-16)

- **Built 2026-12-18.** The `snipe test` unit tests' rules and the `port-rule` fixtures carry the three parts of [L12](0014_LAW-12-every-message-explains-itself.md). (W-201, 2026-12-18)
- **Built 2026-12-19.** `snipe test` runs [L12](0014_LAW-12-every-message-explains-itself.md)'s message checks on native rules too. (W-201, 2026-12-19)
- **Built 2026-12-19.** `snipe test`'s range check finds the lines that differ by a line-level longest common subsequence, so a `Do` that only adds lines passes ([L13](0015_LAW-13-flag-the-smallest-span.md) decision 8); still a warning. (W-202, 2026-12-19)
- **Built 2026-12-20.** `snipe test`'s range check passes a finding on one line wherever it is ([L13](0015_LAW-13-flag-the-smallest-span.md) decision 8, Arpit's ruling; W-202).
- **Built 2026-12-20 (W-202 closed).** The L13 range check is a failure, not a warning: a `Don't` finding outside the lines that differ from its `Do` fails the rule ([L13](0015_LAW-13-flag-the-smallest-span.md) decision 8).

### Alternatives considered

- **Let the agent judge its own rule:** rejected by [L5](0007_LAW-5-no-model-in-the-engine.md).
- **A separate test framework per language:** rejected. One runner, one format, every language.

### Reference (required)

- [SR-RULE-FORMAT](0112_rule-format.md): the file the tools act on.
- [SR-AGENT-SURFACES](0102_agent-surfaces.md): the authoring and debugging skills.
- [ESLint RuleTester](https://eslint.org/docs/latest/integrate/nodejs-api#ruletester): prior art for valid/invalid cases.

### Veto condition

**Reopen this decision if:** a rule can reach `stable` without passing all four levels, or an agent-written rule merges without a green `snipe test`.

**How to check it:** `cargo test -p snipe-cli --test promotion` (level 4 runs, and no `stable` pack rule lacks a corpus count); the CI job that runs all four levels over the pinned corpus is still owed (`W-20`).

---

## References

*Every source this record cites, gathered in one place. An archived document is never listed here.*

**Records** — [SR-RULE-PACKS](0101_rule-packs.md) · [SR-AGENT-SURFACES](0102_agent-surfaces.md) · [SR-FORMATTER](0105_formatter.md) · [SR-RULE-FORMAT](0112_rule-format.md)

**Project docs** — [`docs/DESIGN.md`](../docs/DESIGN.md)
