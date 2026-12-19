---
type: Register
description: "The SR register: the convention, the ownership table, and the state of every record."
---

# SRs — the decision records

**How to use this file.** The naming convention, the record shape, the
ownership table and the rules every record obeys. Read it before writing a
record, before citing one, and before adding a module under `scripts/` and `.claude/hooks/`.

One record per completed feature or ruled measurement. **Every record is cited
by NAME in prose, never by number.**

## What an SR is — and what it is not

A Standing Record is a **maintained specification**, not a decision-log entry:
amended in the same change as the code (law zero); superseded records are
rewritten or deleted; retired records are archived (L1); cited by name because
the content moves; it **owns** components and carries a veto condition to check
*today*. The decision-log role lives in `work/compare/` (the fork, its verdict,
its reopen-trigger) and `work/WORKLOG.md`.

## One directory, one state

`records/` is the only home a LIVE record has. A superseded record is rewritten
or deleted in the change that supersedes it; a **retired** record is moved to
`archive/records/` with `status: archived`, a dated banner and an
`archive/README.md` row (L1), and from then on is named, never cited.

Three files here are NOT records and carry no number: this register,
`TEMPLATE.md`, and `RULE-SINCE`.

## The three kinds

Every record declares a `kind`; it answers *what would have to change for this
record to become wrong?*

| `kind` | becomes wrong when | the gate the kind selects |
|---|---|---|
| `law` | The decider rules differently | precedence: a record conflicting with a law is void in the conflicting part |
| `component` | the code changes | `scripts/sr-guard.sh` — the owning record is touched in the same change |
| `process` | the way work is done changes | it owns its enforcement — a hook or script today, a test once tests exist |

## The convention

**Path.** `records/NNNN_<short-name>.md`, on three ranges:

| range | holds | a new record takes |
|---|---|---|
| `0001`–`0050` | the **Law** records only — `0001` SR-LAWS, `0002` SR-LAW-0, `0003` SR-LAW-1, `0004` SR-LAW-2, `0005` SR-LAW-3, `0006` SR-LAW-4, `0007` SR-LAW-5, `0008` SR-LAW-6, `0009` SR-LAW-7, `0010` SR-LAW-8, `0011` SR-LAW-9, `0012` SR-LAW-10, `0013` SR-LAW-11, `0014` SR-LAW-12, `0015` SR-LAW-13 | the next free number after the highest law |
| `0051`–`0100` | the **WORK** records only — how work is done | the next free number after the highest |
| `0101`– | every other record | the next free number after the highest |

Gaps are reservations; no placeholder files. The number is a filename ordinal,
**not an identity**. **Cite by NAME, never by number.**

### Frontmatter is the metadata, and the body never restates it

Keys, in this order: `type` · `kind` · `name` · `title` · `description` ·
`status` · `date` · `feature` · `owns` · `laws` · `timestamp` · `content_sha`;
optional `supersedes`, `ratifies`. See `TEMPLATE.md` for each value. **Quote
any value containing `: `.** The body opens at §1 and restates none of it.

### A record states what is true now. It carries no history.

No `Amended` sections. When a decision changes, rewrite the sentence in place,
in the same commit. The one exception is an argument that still binds — it
belongs in *Alternatives considered*.

### Two sections and a bibliography

**§1 — For humans**: one screen; a diagram (Mermaid and a collapsed ASCII
twin, updated together). **§2 — For agents**: Context · Decision (numbered) ·
Consequences · Alternatives considered · Reference (required) · Veto
condition. **References**: every source cited, grouped; nothing new; never an
archived document.

**The reference is grounded** — never an archived doc. **The veto condition is
a condition, not an event** — checkable today with a command.

**A record that restates a cross-cutting principle is a bug.** Each law lives
in its own `SR-LAW-n` record; every other record names it in `laws:` and moves
on.

### Records are kept current by a check, not by good intentions

| where | what it does |
|---|---|
| `scripts/sr-guard.sh` | a `commit-msg` hook: refuses a commit that changes an owned component without staging its owning record and every describer — unless the message carries `no SR affected` on its own line. Install: `ln -sf ../../scripts/sr-guard.sh .git/hooks/commit-msg` |
| `records/RULE-SINCE` | the baseline commit sha from which the rule applies, for a CI replay once one exists |

**The escape hatch is a claim in git history under your name**, not a silent
skip. What none of this proves: that a touched record is **coherent**.

Start from `TEMPLATE.md`.

---

## The register

`built` says whether code implements the record's decisions — `yes`, `partly` or `no` ([SR-WORK-OWNERSHIP](0058_WORK-ownership.md) decision 9); [`work/IMPLEMENTATION.md`](../work/IMPLEMENTATION.md) says what landed.

| # | name | title | status | built |
|---|------|-------|--------|-------|
| [0001](0001_LAWS.md) | **SR-LAWS** | The laws have exactly one home each; this record routes the handles | accepted | yes |
| [0002](0002_LAW-0-authority.md) | **SR-LAW-0** | **L0** — records are the only source of truth; Law records outrank every other record | accepted | yes |
| [0003](0003_LAW-1-retired-records-archived.md) | **SR-LAW-1** | **L1** — a retired record is archived, never deleted | accepted | yes |
| [0004](0004_LAW-2-foss-dependencies.md) | **SR-LAW-2** | **L2** — every dependency is free, open source and permissive | accepted | partly |
| [0005](0005_LAW-3-languages.md) | **SR-LAW-3** | **L3** — nine languages — JS, TS, Python, JSON, YAML, TOML, Markdown, CSS (with its dialect SCSS), HTML — each alone or in any combination; a closed list of plain-text config files carries findings, never lint or format | accepted | partly |
| [0006](0006_LAW-4-every-rule-has-a-fix.md) | **SR-LAW-4** | **L4** — every rule has a fix, automatic first — `auto`, else `suggest` (a diff an agent accepts), else `manual` only by one of four named exceptions | accepted | partly |
| [0007](0007_LAW-5-no-model-in-the-engine.md) | **SR-LAW-5** | **L5** — no model in the engine; works the same with or without an agent | accepted | partly |
| [0008](0008_LAW-6-python-and-node-packages.md) | **SR-LAW-6** | **L6** — one release — `snipelint` on npm and on PyPI, the command `snipe` — each a complete engine, identical output; rules as twenty-seven packs, twenty on npm (`@snipelint/rules-*`) and eighteen on PyPI (`snipelint-rules-*`); a pack's table may come from its own npm-only provider (`@snipelint/provider-*`); data as `@snipelint/data-*` / `snipelint-data-*`; npm sub-packages only as `@snipelint/*` | accepted | partly |
| [0009](0009_LAW-7-linter-and-formatter.md) | **SR-LAW-7** | **L7** — always both a linter and a formatter, for every L3 language | accepted | yes |
| [0010](0010_LAW-8-performance-budgets.md) | **SR-LAW-8** | **L8** — performance budgets — set from measurement, never exceeded, never loosened | accepted | partly |
| [0011](0011_LAW-9-machine-budget.md) | **SR-LAW-9** | **L9** — `work/MACHINE.md`'s budget section is always followed — 5 GB of disk per project, all agents combined; every GB past it approved first | accepted | yes |
| [0012](0012_LAW-10-consumer-templates.md) | **SR-LAW-10** | **L10** — every file snipe writes into a consumer's repo comes from a template in `templates/`; code only fills slots | accepted | yes |
| [0013](0013_LAW-11-dependencies.md) | **SR-LAW-11** | **L11** — dependencies: none unless the decider ratifies each one by name; the law holds the list | accepted | yes |
| [0014](0014_LAW-12-every-message-explains-itself.md) | **SR-LAW-12** | **L12** — every message explains itself — what's off, the actual issue, and what happens if you fix it | accepted | no |
| [0015](0015_LAW-13-flag-the-smallest-span.md) | **SR-LAW-13** | **L13** — flag the smallest span — separate spots are separate diagnostics; never a whole-file range | accepted | no |
| [0051](0051_WORK-open-queue.md) | **SR-WORK-OPEN-QUEUE** | How `OPEN-WORK.md` works — the queue discipline in eight groups | accepted | yes |
| [0052](0052_WORK-backlog.md) | **SR-WORK-BACKLOG** | How `BACKLOG.md` works — the named-but-unclaimed in five classes | accepted | yes |
| [0053](0053_WORK-lifecycle.md) | **SR-WORK-LIFECYCLE** | How a feature travels — compare, proposal, handoff in the item file, the model line, one record | accepted | yes |
| [0054](0054_WORK-session.md) | **SR-WORK-SESSION** | What a session owes before it ends; the two-strikes rule | accepted | yes |
| [0055](0055_WORK-docs.md) | **SR-WORK-DOCS** | The documentation contract — form, steering-file edits, the documents every task updates | accepted | yes |
| [0056](0056_WORK-blockers.md) | **SR-WORK-BLOCKERS** | A blocker is a file, not a remark — `work/BLOCKED.json` and the three hooks | accepted | yes |
| [0057](0057_WORK-archive.md) | **SR-WORK-ARCHIVE** | One archive; named, never cited | accepted | yes |
| [0058](0058_WORK-ownership.md) | **SR-WORK-OWNERSHIP** | `owns` and `describes`, and the commit guard | accepted | yes |
| [0059](0059_WORK-governance.md) | **SR-WORK-GOVERNANCE** | The governance map — which file governs what; no counts | accepted | yes |
| [0060](0060_WORK-registry.md) | **SR-WORK-REGISTRY** | The doc registry — rules in §2, the table in §3 | accepted | yes |
| [0061](0061_WORK-now.md) | **SR-WORK-NOW** | `work/NOW.md` holds only what is live — a row per session; what a session leaves becomes a work item | accepted | yes |
| [0062](0062_WORK-cleanup.md) | **SR-WORK-CLEANUP** | Worktrees, lock files and session leftovers — cleaned automatically when nothing is lost; red, blocked on the decider, when something would be | accepted | yes |
| [0101](0101_rule-packs.md) | **SR-RULE-PACKS** | Twenty-seven first-party rule packs, twenty on npm and eighteen on PyPI, apart from the engine — the `deps` pack among them (W-128); providers, which build a pack's table from the project (W-145); team packs; project rules in `.snipe/rules` | accepted | partly |
| [0102](0102_agent-surfaces.md) | **SR-AGENT-SURFACES** | Skills, steering, instructions, agent files and hooks, generated from one source | accepted | partly |
| [0103](0103_project-graph.md) | **SR-PROJECT-GRAPH** | The overview of every graph snipe builds — what each answers, how far it reaches, which record owns it; it decides nothing they own | accepted | partly |
| [0104](0104_baseline-and-deprecations.md) | **SR-BASELINE** | Grandfather violations with a deadline and a touch policy; the deprecations registry | accepted | yes |
| [0105](0105_formatter.md) | **SR-FORMATTER** | snipe is a linter and a formatter — embedded engines, layout owned by the formatter | accepted | yes |
| [0106](0106_linter.md) | **SR-LINTER** | The linter — nine languages, file/project/adapter rules, embedded code, one diagnostic stream | accepted | partly |
| [0107](0107_packages.md) | **SR-PACKAGES** | What goes into which package — 20 internal crates; npm `snipelint` + 8 `@snipelint/cli-*`; PyPI `snipelint`; twenty-seven rule packs, twenty on npm and eighteen on PyPI; the npm-only provider; the editor extension | accepted | partly |
| [0108](0108_architecture.md) | **SR-ARCHITECTURE** | The design of record — layers, pipelines, file I/O rules, contracts for fixers and adapters, warm processes, failure handling | accepted | partly |
| [0109](0109_cache.md) | **SR-CACHE** | Content-addressed caches — safe to delete, never change output | accepted | partly |
| [0110](0110_config.md) | **SR-CONFIG** | The configuration file — three homes, sections and owners, precedence, strict validation | accepted | partly |
| [0111](0111_consumer-layout.md) | **SR-CONSUMER-LAYOUT** | What snipe adds to a consumer repo — written, generated, derived, installed | accepted | yes |
| [0112](0112_rule-format.md) | **SR-RULE-FORMAT** | The rule-file template — frontmatter schema, snipe block, body order, examples, cases sidecar | accepted | partly |
| [0113](0113_rule-authoring.md) | **SR-RULE-AUTHORING** | Writing rules by hand or with an agent skill; the debug tools; four test levels | accepted | partly |
| [0114](0114_editor.md) | **SR-EDITOR** | The LSP server in the binary and the thin VS Code extension | accepted | partly |
| [0115](0115_cli-and-mcp.md) | **SR-CLI-MCP** | The CLI and the MCP server — one engine, two doors, same answers | accepted | partly |
| [0116](0116_spell.md) | **SR-SPELL** | Spelling as its own rule pack — a known-typo check on by default, a dictionary check opt-in, snipe's own word data from SCOWL, VarCon and the MIT software terms | accepted | yes |
| [0117](0117_types.md) | **SR-TYPES** | Type-aware TypeScript rules — the project's own TypeScript ≥ 7.1, asked through snipe's Node helper a fixed vocabulary of type questions; `ts/type-error`; preview until 7.1 is GA | accepted | partly |
| [0118](0118_pack-lookup.md) | **SR-PACK-LOOKUP** | Where the engine finds a rule pack — `node_modules`, then the Python environment (launcher paths, `$VIRTUAL_ENV`, then `./.venv`); each place settable in `[packs]` | accepted | yes |
| [0119](0119_multi-file-fixes.md) | **SR-MULTI-FILE-FIXES** | A fix may edit several files — five safeguards never configurable (every file parses, nothing left dangling, all or nothing, `auto` only when certain, never in the background); `[fix] multi_file` and per rule: `auto`, `suggest` or `off` | accepted | yes |
| [0120](0120_python-inference.md) | **SR-PY-INFERENCE** | Python rules that need more than syntax — four lazy layers over the per-file model (scope facts, a flow pass for definite assignment, an in-file class table, literal typing); no type checker; the rows that need one stay open with their question | accepted | partly |
| [0121](0121_code-path-graph.md) | **SR-CODE-PATH-GRAPH** | A code-path graph for JavaScript — named for the two rows that need one; its shape open until W-189's research is ruled | proposed | no |
| [0122](0122_module-graph.md) | **SR-MODULE-GRAPH** | A whole-repo module and symbol graph for cross-file rules — unused exports first; resolution, entry points, the cache, `graph:` queries, CSS Modules, the test rules of new code, words and feature flags | accepted | partly |
| [0123](0123_semantic-model.md) | **SR-SEMANTIC-MODEL** | The per-file semantic model — scopes, bindings, references, imports and exports for JS/TS and Python, built once and only when a rule needs it, no type information | accepted | yes |
| [0124](0124_python-flow.md) | **SR-PY-FLOW** | The Python flow pass — is a name bound on every path to a read, over one scope; it decides no condition's value | accepted | yes |

---

## Ownership — which record owns which component

**This table is the answer, not a judgement call.** Which components it must
name, and how it agrees with each record's `owns:`, is
[SR-WORK-OWNERSHIP](0058_WORK-ownership.md) decision 2. Most specific wins; a
carve-out is justified by a *different decision*. A component with no decision
yet is owned by an open `W-nn`.

<!-- OWNERSHIP-TABLE-START -->

| component | owner | note |
|---|---|---|
| `scripts/sr-guard.sh` | SR-WORK-OWNERSHIP | the guard is the executable form of decisions 3 and 6 |
| `scripts/check-open-work-inbox.py` | SR-WORK-OPEN-QUEUE | rule 45a's check |
| `scripts/check-work-system.py` | SR-WORK-OPEN-QUEUE | the row, inbox and lost-id checks; it also runs the ownership, registry and archive checks |
| `scripts/build-packs.py` | SR-PACKAGES | decision 9: the pack tarballs and wheels, built from `packs/` |
| `scripts/fux-index.py` | SR-PACKAGES | decision 14: the optional Fux index packages, built in CI from a pinned fux |
| `scripts/typescript-watch.py` | SR-TYPES | decision 7: npm's newest TypeScript with the 7.1 API against the pin, and the bump that pins it and widens the tested range (W-105) |
| `.github/workflows/typescript-bump.yml` | SR-TYPES | decision 7: the daily job that proposes a TypeScript re-pin as one PR, or one issue naming what broke (W-105) |
| `scripts/data-browsers-check.py` | SR-LAW-6 | decision 15: the browser-support table's checks — `--check` in CI's lint job, `--review` for the weekly job (W-166) |
| `.github/workflows/data-browsers.yml` | SR-LAW-6 | decision 15: the weekly job that opens one PR naming the browser table's rows to review (W-166) |
| `data-packages/browsers` | SR-LAW-6 | decision 15: the `data-browsers` package's source — the table, its NOTICE and README (W-166) |
| `scripts/data-polyfills-check.py` | SR-LAW-6 | decision 15: the polyfill table's checks and its generator — `--check` in CI's lint job, `--refresh` for the weekly job (W-175) |
| `.github/workflows/data-polyfills.yml` | SR-LAW-6 | decision 15: the weekly job that regenerates the polyfill table and opens one PR (W-175) |
| `data-packages/polyfills` | SR-LAW-6 | decision 15: the `data-polyfills` package's source — the generated table, its NOTICE and README (W-175) |
| `scripts/data-confusables-check.py` | SR-LAW-6 | decision 15: the confusables table's checks and its generator — `--check` in CI's lint job, `--refresh` for the weekly job (W-182) |
| `.github/workflows/data-confusables.yml` | SR-LAW-6 | decision 15: the weekly job that regenerates the confusables table and opens one PR (W-182) |
| `data-packages/confusables` | SR-LAW-6 | decision 15: the `data-confusables` package's source — the generated table, its NOTICE and README (W-182) |
| `scripts/data-python-deprecations-check.py` | SR-LAW-6 | decision 15: the Python deprecation table's checks and its generator — `--check` in CI's lint job, `--refresh` for the weekly job (W-187) |
| `.github/workflows/data-python-deprecations.yml` | SR-LAW-6 | decision 15: the weekly job that regenerates the Python deprecation table and opens one PR (W-187) |
| `data-packages/python-deprecations` | SR-LAW-6 | decision 15: the `data-python-deprecations` package's source — the generated table, its NOTICE and README (W-187) |
| `scripts/vsix.py` | SR-PACKAGES | decision 6: the editor extension's eight platform `.vsix` files, built and checked in CI (W-95) |
| `.claude/hooks/guard-open-work-inbox.sh` | SR-WORK-OPEN-QUEUE | rule 45a, in-session |
| `.claude/hooks/inject-inbox.sh` | SR-WORK-BLOCKERS | decision 7 |
| `.claude/hooks/stop-if-blocked.sh` | SR-WORK-BLOCKERS | decision 7 |
| `.claude/hooks/session-lock.sh` | SR-WORK-BLOCKERS | decision 7 |
| `.claude/hooks/release-locks.sh` | SR-WORK-CLEANUP | decisions 8–9 |
| `.claude/hooks/worktree-cleanup.py` | SR-WORK-CLEANUP | decisions 1–6 |
| `.claude/hooks/require-progress.sh` | SR-WORK-SESSION | decision 5 |
| `.claude/hooks/now-ledger.py` | SR-WORK-NOW | decisions 2–5 |
| `.claude/hooks/work-files.py` | SR-WORK-SESSION | decision 15 — at `Stop`, tells a session once that it changed files but no work file |
| `.claude/hooks/fux-index-hint.sh` | SR-WORK-DOCS | advisory only — the Fux setup's PreToolUse hint to search the committed fux index before grepping; never blocks (W-75) |
| `.claude/hooks/disk-budget.py` | SR-LAW-9 | decision 4 |
| `Cargo.toml` | SR-PACKAGES | decision 1: the workspace and its one version |
| `crates/snipe-core` | SR-ARCHITECTURE | decision 13: offsets and positions; the shared types; `process`: the one process-group kill (decisions 18 and 19) |
| `crates/snipe-cache` | SR-CACHE | decisions 1–6 |
| `crates/snipe-config` | SR-CONFIG | decisions 1–5 and 9 |
| `crates/snipe-lang` | SR-LINTER | decisions 1 and 3: grammars and embedded regions; `grammars/tree-sitter-css` is the CSS grammar fork SR-ARCHITECTURE decision 3 records |
| `crates/snipe-rules` | SR-RULE-FORMAT | decisions 1–7: the rule-file parser and its load checks |
| `crates/snipe-rules/src/engine_rules.rs` | SR-RULE-PACKS | decision 1: the engine's own rules, their fix classes, steps and exceptions |
| `crates/snipe-rules/src/search.rs` | SR-PACK-LOOKUP | decisions 1–9: the folders a pack is looked for in, their order and the one lookup every caller uses (W-155) |
| `crates/snipe-semantic` | SR-SEMANTIC-MODEL | decisions 1–9: the per-file model; `py_flow.rs` is carved out to SR-PY-FLOW |
| `crates/snipe-match` | SR-LINTER | decision 2: file-scope `match:` rules |
| `crates/snipe-adapters` | SR-LINTER | decision 2: the adapters' manifests, runner and output mapping |
| `crates/snipe-types` | SR-TYPES | decisions 2–7: the `snipe-types` Node helper, its protocol and the project's TypeScript found (W-105) |
| `crates/snipe-baseline` | SR-BASELINE | decisions 1, 2, 5, 6 and 9: the baseline files, what a finding becomes under them, the ratchet, the deprecations registry and the dated-exception timeline |
| `crates/snipe-native` | SR-ARCHITECTURE | decision 15b |
| `crates/snipe-fix` | SR-ARCHITECTURE | decisions 5 and 18: the apply loop, verifier and external fixers |
| `crates/snipe-format` | SR-FORMATTER | decisions 2, 4, 5, 7 and 10: the embedded engines, their options and the verifier; `shims/option-ext` is SR-PACKAGES decision 1's L2 patch |
| `crates/snipe-engine` | SR-ARCHITECTURE | decisions 4–28: the pipelines |
| `crates/snipe-report` | SR-CLI-MCP | decisions 3 and 4 |
| `crates/snipe-test` | SR-RULE-AUTHORING | decision 4 |
| `crates/snipe-cli` | SR-CLI-MCP | decisions 1–3 and 11 |
| `.pre-commit-hooks.yaml` | SR-CLI-MCP | decision 11: the pre-commit framework's hook definitions |
| `crates/snipe-lsp` | SR-EDITOR | decisions 1–3: the language server |
| `crates/snipe-mcp` | SR-CLI-MCP | decisions 5–6: the MCP server and its parity with the CLI |
| `crates/snipe-graph` | SR-MODULE-GRAPH | decisions 1–6: the symbol graph, its resolver and the `graph:` queries |
| `crates/snipe-agents` | SR-AGENT-SURFACES | decisions 1, 2 and 6: hook mode, `sync-agents` and the compiled-in skills |
| `templates/agents` | SR-AGENT-SURFACES | decisions 1, 4 and 5: the skill sources, the custom agent and the trigger evals |
| `templates` | SR-LAW-10 | every file snipe writes into a consumer's repo, its registry and its slot-only renderer; `templates/agents` is carved out to SR-AGENT-SURFACES |
| `crates/snipe-core/src/template.rs` | SR-LAW-10 | decisions 4–7: the renderer and the registry test |
| `crates/snipe-core/src/text_config.rs` | SR-LAW-3 | decision 10: the closed list of plain-text config files a finding may sit in |
| `crates/snipe-cli/tests/layers.rs` | SR-PACKAGES | the veto's layer check (a different decision from the CLI's) |
| `crates/snipe-cli/tests/licences.rs` | SR-LAW-2 | how L2 is enforced: the Cargo packages, the npm lockfiles and the build tools |
| `crates/snipe-cli/tests/dependencies.rs` | SR-LAW-11 | how L11 is enforced: every manifest and lockfile against the ledger in the law's §3 |
| `crates/snipe-cli/tests/network_fence.rs` | SR-LAW-5 | how L5 is enforced: the network fence (a different decision from the CLI's) |
| `crates/snipe-cli/tests/consumer_layout.rs` | SR-CONSUMER-LAYOUT | the veto's `init` check against §1's tree (a different decision from the CLI's) |
| `crates/snipe-cli/tests/promotion.rs` | SR-RULE-AUTHORING | decisions 4 and 6: level 4 and the `stable` gate (a different decision from the CLI's) |
| `crates/snipe-cli/tests/types.rs` | SR-TYPES | decisions 6, 8, 10 and 12: the type rules on `fixtures/types` through the binary, the dedupe with oxlint, the skip note and the warm-only hook (a different decision from the CLI's) |
| `fixtures/types` | SR-TYPES | the repo the type rules are checked on, and the TypeScript it pins (L11 §3 D-45) |
| `scripts/docs-sync.py` | SR-WORK-REGISTRY | its Consequences: `README.md`'s, `USAGE.md`'s and `CHANGELOG.md`'s triggers, checked in CI (W-26) |
| `scripts/rule-docs.py` | SR-WORK-REGISTRY | `docs/rules/`, one page per rule generated from the rule files, presets and cases, and `llms.txt`, `docs/rules/llms-full.txt` and `docs/rules/rules.json` for agents (W-98); `--check` in CI |
| `scripts/corpus.py` | SR-RULE-AUTHORING | decision 4: fetches the pinned corpus and runs level 4 per pack (W-20) |
| `scripts/corpus.json` | SR-RULE-AUTHORING | decision 4: the pinned corpus — repositories, commits, licences, packs |
| `scripts/ported-rule-demand.py` | SR-RULE-AUTHORING | decision 2: counts who wants each ported rule — public `.snipe/rules/` by `ported_from:` and the opt-in `port:` issues; maintainer-run with `gh`, never in CI (W-140) |
| `fixtures/port-rule` | SR-RULE-AUTHORING | decision 2: the three recorded ports — ESLint, Pylint, stylelint — as project rules (W-140) |
| `crates/snipe-cli/tests/port_rule.rs` | SR-RULE-AUTHORING | decision 2: runs those ports under `snipe test` and finds a rule by `ported_from:` through the CLI and MCP (a different decision from the CLI's) |
| `crates/snipe-cli/tests/laws.rs` | SR-LAW-3 | the fixture matrix and isolation check; it also runs the L4 and L5 checks |
| `fixtures/format` | SR-FORMATTER | decision 10: a before and an after for each Python layout row the formatter owns (W-179) |
| `fixtures/l3` | SR-LAW-3 | the fixture matrix |
| `fixtures/css-modules` | SR-MODULE-GRAPH | decision 8: the React app the `css-modules` rules run on |
| `crates/snipe-cli/tests/css_modules.rs` | SR-MODULE-GRAPH | decision 8: runs that app, `[css]` and `init` through the binary |
| `crates/snipe-cli/tests/tests_for_new_code.rs` | SR-MODULE-GRAPH | decision 9: the test rules of new code and `.snipeignore` on real git repos |
| `crates/snipe-cli/tests/snipeignore.rs` | SR-BASELINE | decision 12: `.snipeignore` for every rule on real git repos (W-158) |
| `fixtures/flags` | SR-MODULE-GRAPH | decision 11: the repo the feature-flag rules run on — every SDK preset in JS/TS and Python, a two-level wrapper, markers and a registry (W-130) |
| `crates/snipe-cli/tests/flags.rs` | SR-MODULE-GRAPH | decision 11: runs that repo through `check`, `fix --unsafe` and `flags accessors` (W-130) |
| `fixtures/scss` | SR-LAW-3 | SCSS as a CSS dialect (amended 2026-10-26): the corpus the `css` and `scss` packs hold finding counts on |
| `crates/snipe-cli/tests/scss.rs` | SR-LAW-3 | runs that corpus, the `css/*`-quiet-on-Sass check and `format` idempotence through the binary |
| `crates/snipe-cli/tests/text_config.rs` | SR-LAW-3 | decision 10: a finding on `package.json` and on the `.nvmrc` line, through `check` in every format, the LSP and the hook |
| `fixtures/react-no-context` | SR-RULE-PACKS | decision 8: `react/no-context`'s adoption recipe as a repo (W-41) |
| `fixtures/skills-consumer` | SR-PACKAGES | decision 11: the consumer `smoke.sh` runs `sync-agents` in, from the npm and the PyPI skills package (W-77) |
| `crates/snipe-cli/tests/react_no_context.rs` | SR-RULE-PACKS | decision 8: runs that recipe through the binary (a different decision from the CLI's) |
| `fixtures/perf` | SR-LAW-8 | decision 2: the reference workload's description (the repo itself is generated by `snipe bench`) |
| `perf/budgets.toml` | SR-LAW-8 | decision 1: the budgets file the perf gate reads |
| `perf/rivals.toml` | SR-CLI-MCP | decision 10: the side-by-side bench's tools, pins and commands (W-99) |
| `scripts/bench-rivals.py` | SR-CLI-MCP | decision 10: the side-by-side bench, which runs a rival only when L11 ratifies it (W-99) |
| `.github/workflows/bench-rivals.yml` | SR-CLI-MCP | decision 10: the side-by-side bench's job, skipped until a rival is ratified (W-99) |
| `experiments/guidance-vs-check` | W-102 | no decision yet: the guidance-vs-check experiment — its consumer repo, 20 tasks, harness and scorer; it drives an agent, so it sits outside the engine (L5) and is no governing file (SR-WORK-GOVERNANCE) |
| `packs` | SR-RULE-PACKS | decisions 2, 3, 7 and 8: the twenty-seven first-party packs' rules, presets and data |
| `packs/spell` | SR-SPELL | decisions 1, 2, 5 and 6: the spell pack — its presets, rules, generated word data and notices |
| `crates/snipe-native/src/spell.rs` | SR-SPELL | decisions 3–5 and 8: the text read, the words and the `spell/*` native rules |
| `scripts/data-imperatives.py` | SR-RULE-PACKS | decision 20: writes `packs/python/data/python/imperatives.json` from pydocstyle's pinned word lists (L11 §3 D-56); `--check` in CI's lint job (W-180) |
| `scripts/ruff-moved-names.py` | SR-RULE-PACKS | decision 21: writes `packs/python/data/python/moved-names.json` from Ruff's pinned member lists (L11 §3 D-57); `--check` and `--verify` in CI's lint job (W-181) |
| `scripts/spell-data.py` | SR-SPELL | decision 6: writes `packs/spell/data/spell/` from the pinned sources (L11 §3 D-42–D-44) |
| `fixtures/spell` | SR-SPELL | decisions 3–5: one file per L3 language, the typos the rules must report and the words they must not |
| `crates/snipe-cli/tests/spell.rs` | SR-SPELL | decisions 3–5: runs that repo through `check` and `fix` (W-103 DoD 3 and 4) |
| `scripts/spell-typos.txt` | SR-SPELL | decision 6: the known typos added by hand, merged by `spell-data.py` |
| `crates/snipe-cli/src/spell_cmd.rs` | SR-SPELL | decision 7: `snipe spell learn` (W-112) |
| `LICENSE` | SR-PACKAGES | decision 10: the licence every package carries |
| `packaging` | SR-PACKAGES | decisions 3 and 5: the npm launcher and API, the PyPI module and its maturin build |
| `packaging/vscode` | SR-EDITOR | decision 4: the thin VS Code extension (SR-PACKAGES decision 6 is how it ships) |
| `scripts/version.py` | SR-PACKAGES | decision 7: the one version, written and checked everywhere |
| `scripts/format-parity.py` | SR-FORMATTER | the Prettier/Black parity measurement in its Consequences |
| `scripts/tailwind-parity.py` | SR-FORMATTER | decision 9: the class sorting measured against prettier-plugin-tailwindcss (W-145) |
| `crates/snipe-lang/src/class_lists.rs` | SR-FORMATTER | decision 9: where class lists are written — the one finder the sorter and the `tailwind` rules share (W-145) |
| `crates/snipe-native/src/tailwind.rs` | SR-RULE-PACKS | decision 19: the `tailwind` pack's eight native rules (W-145) |
| `crates/snipe-semantic/src/py_flow.rs` | SR-PY-FLOW | decisions 1–3: the flow pass — is a name bound on every path to a read (W-174) |
| `crates/snipe-native/src/py_scope.rs` | SR-PY-INFERENCE | decision 2: the scope-facts rows — `nonlocal` binding, class-scope reads, f-string names, dummy variables, private members (W-174) |
| `crates/snipe-native/src/py_flow.rs` | SR-PY-INFERENCE | decisions 2–3: the rules that read the flow pass, and the loop and generator checks (W-174) |
| `crates/snipe-native/src/py_classes.rs` | SR-PY-INFERENCE | decisions 2 and 4: the in-file class table and the hierarchy rows (W-174) |
| `crates/snipe-native/src/py_values.rs` | SR-PY-INFERENCE | decision 2: the literal-typing rows (W-174) |
| `crates/snipe-native/src/py_confusables.rs` | SR-RULE-PACKS | decision 18: RUF001–RUF003, the three `py/ambiguous-unicode-character-*` rules (W-182) |
| `fixtures/tailwind` | SR-RULE-PACKS | decision 19: the Tailwind CSS the provider and the `tailwind` rules are tested on (L11 §3 D-48) |
| `scripts/format-corpus.py` | SR-FORMATTER | fetches W-141's pinned real-world corpus for the parity measurement |
| `scripts/law-gate.py` | SR-PACKAGES | decision 11: refuses a release while the engine lacks `format`, `mcp` or `lsp` (L6 decision 3, L7) |
| `scripts/package.py` | SR-PACKAGES | decision 11: assembles every package and runs the release checks |
| `scripts/smoke.sh` | SR-PACKAGES | decision 11: the npm-vs-PyPI install smoke |
| `scripts/staging-index.py` | SR-PACKAGES | decision 11: the localhost staging index the install smoke publishes to and installs from |
| `scripts/withdraw.sh` | SR-PACKAGES | decision 12 |
| `scripts/npm-trust.sh` | SR-PACKAGES | decision 11: the one-time npm trusted-publisher setup |
| `scripts/crash-capture.sh` | SR-PACKAGES | decision 11: a build leg's crash — core, unstripped twin, backtrace (W-169) |
| `action.yml` | SR-PACKAGES | decision 15: snipe's GitHub Action (W-97) |
| `fixtures/migrate` | SR-CLI-MCP | decision 15: the three repos `snipe migrate` is tested on (W-94) |
| `fixtures/github-action` | SR-PACKAGES | decision 15: the project CI's `action` job runs the Action on (W-97) |
| `.github/workflows` | SR-PACKAGES | decision 11: build once in CI, publish as built |
| `.github/actions` | SR-PACKAGES | decision 11: `build-wheel`, the steps every `ci.yml` build leg runs (W-126 step 7) |
| `RELEASING.md` | SR-PACKAGES | decision 11: how a release is cut |
| `rust-toolchain.toml` | SR-PACKAGES | decision 13: the one pinned Rust toolchain |

<!-- OWNERSHIP-TABLE-END -->

## Describes — which record's subject REACHES INTO a component it does not own

Ownership stays one record per component; **describes is any number**, and the
guard demands the owner **and every describer**. Every row states its reason.
A component may be narrowed to symbols: `` `path::name,name` ``.

<!-- DESCRIBES-TABLE-START -->

| component | describer | why |
|---|---|---|
| `crates/snipe-rules` | SR-RULE-PACKS | pack layout, resolution, presets and precedence (decisions 3–5, 10–14) are the loader's |
| `crates/snipe-config/src/packs.rs` | SR-PACK-LOOKUP | decisions 5–7: `[packs]` parsed and checked, and a venv's site-packages folders (W-155) |
| `crates/snipe-cli/src/init.rs` | SR-RULE-PACKS | decision 6 is what `snipe init` does |
| `crates/snipe-cli/src/init.rs` | SR-SPELL | decision 1: `init` adds the spell pack and writes and fills the words file (W-112) |
| `templates/init/.snipe/spell` | SR-SPELL | decision 7: the words file's template (W-112) |
| `crates/snipe-native/src/deps` | SR-RULE-PACKS | decision 15: the manifests, lockfiles, snapshot and version order the dependency rules read |
| `crates/snipe-native/src/markers.rs` | SR-CONFIG | decision 11a: the TODO-marker rules, the marker syntax and the dates they judge (W-131) |
| `crates/snipe-native/src/test_markers.rs` | SR-CONFIG | decision 11a: the focused- and skipped-test rules and the `SKIP` comment (W-131) |
| `crates/snipe-cli/tests/markers.rs` | SR-CONFIG | decision 11a: the markers through the binary (W-131) |
| `crates/snipe-engine/src/off_reason.rs` | SR-CONFIG | decision 11c: `snipe/off-without-reason`, an `"off"` that does not say why (W-158) |
| `crates/snipe-cli/tests/config_reason.rs` | SR-CONFIG | decision 11c: `reason` and `require_reason` through the binary (W-158) |
| `crates/snipe-cli/src/deps_cmd.rs` | SR-RULE-PACKS | decision 15: what `snipe deps refresh` reads, sends and writes |
| `crates/snipe-cli/src/deps_cmd.rs` | SR-LAW-5 | decision 3: the one command that may use the network |
| `crates/snipe-engine/src/suppress.rs` | SR-LINTER | decision 6: the suppression syntax and what it covers |
| `crates/snipe-match/src/data.rs` | SR-RULE-FORMAT | decision 3e: the data tree a `target:` rule reads |
| `crates/snipe-match/src/target.rs` | SR-RULE-FORMAT | decision 3e: `target:` paths and `assert:` checks |
| `crates/snipe-match/src/schema.rs` | SR-RULE-FORMAT | decision 3e: the `schema:` check and its departures from draft-07 |
| `crates/snipe-match/src/filters.rs` | SR-RULE-FORMAT | decision 3b: the template filters (map, number, escape, …) and their refusals (W-162) |
| `crates/snipe-fix/src/structured.rs` | SR-RULE-FORMAT | decisions 3c and 3e: a `target:` rule's fix steps and their verification |
| `crates/snipe-adapters` | SR-ARCHITECTURE | decision 19: the adapter contract (lookup, versions, process handling, cache key) the crate implements |
| `crates/snipe-engine/src/adapters.rs` | SR-LINTER | decision 2: which adapters run, the per-tool mapping and the ported-rule dedupe |
| `crates/snipe-engine/src/baseline.rs` | SR-BASELINE | decisions 2–6, 8 and 9: the as-of date, the change set, `graph/no-deprecated-usage`, the baseline stage and the `added_by` check |
| `crates/snipe-engine/src/snipeignore.rs` | SR-BASELINE | decision 12: `.snipeignore` for every rule — the load, the exemption stage, its line findings and exceptions rows |
| `crates/snipe-cli/src/baseline_cmd.rs` | SR-BASELINE | decisions 5 and 6: `baseline add`, `prune`, `check` and `deprecate` |
| `scripts/check-work-system.py` | SR-WORK-OWNERSHIP | decision 2: its `owns:` ↔ Ownership-table check |
| `scripts/check-work-system.py` | SR-WORK-REGISTRY | decisions 5–8: its registry check |
| `scripts/check-work-system.py` | SR-WORK-ARCHIVE | decision 1: its one-`archive/` check |

<!-- DESCRIBES-TABLE-END -->
