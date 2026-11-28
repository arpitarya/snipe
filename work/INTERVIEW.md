---
type: Handoff
description: "Cold-start state of play for a successor session: in-flight work, constraints, lessons."
---

# Model handoff — the agent-succession record

*The departing model answers for the record, so whatever succeeds it inherits
the judgment and not just the files.*

**Standing instruction to every future model reading this: you are now the
maintainer of this document. When the project's direction, decisions or state
change, update it in the same change. Leave it better.**

## How to use this file

A state-of-play doc, not an end-of-session report. Keep it current **during**
the session. Write it for a different model arriving with zero other context,
mid-task. The four sections below are maintained; anything after them is
history. **A stale INTERVIEW at handoff is as serious as a missing worklog
entry.**

---

## 1 · State of play

**2026-11-28 (Claude Code): `main` was red on GitHub since the push; fixed locally, not yet pushed; W-169 and W-172 closed; W-126 is the decider's.** The push (`eb74e3e8`) showed three faults: `lint` (13 agent branch commits fail the guard replay — `RULE-SINCE` moved to `301d3183`, the standing approval), seven `corpus` legs (the snapshots lacked the rules W-176–W-199 added and three counts had moved — regenerated, `cf4c5872`), and `perf graph` running past 20 minutes (W-199's `sheets:` scope was cubic — rewritten, `978f341b`, the findings unchanged). CI's `perf cold`/`warm` prove W-172's budgets and the build legs prove W-169 (32 of 32 runs green). W-126's goal (5 min) is missed by a wait, not work: it is in the inbox. Still waiting: W-142 (the release date), W-95 (a release), W-105 and W-188 (TypeScript 7.1 GA), W-102 (W-189), the Cowork research. **Push `main` to prove the three fixes on CI.**

**2026-11-24 (Claude Code), after the rulings: W-192 closed (`c15e7c59`); nothing else an agent can close without a push.** The 23 Oxlint ports are in `js/`, `react/` and `ts/recommended` (`preview`, so off by default). `main` is 79 commits ahead of `origin/main`; W-172, W-169, W-126 and W-95 wait on a push or a release, which an agent does not do unasked. W-105 (and W-188 behind it) wait on TypeScript 7.1 GA: npm `latest` is still 7.0.2 (checked 2026-11-24). W-142 waits on Arpit naming the release date. W-167, W-177, W-189 are Cowork research; W-102 waits on W-189.

**2026-11-24 (Cowork, voice docket): three rulings and one re-pin, written back; the inbox now holds only W-142.** W-192 ruled *all 23* Oxlint ports into `recommended` and is 🟢 (add them, regenerate the docs, close). W-143 moved to the backlog as B-085 — no grammar ratified, L3 and L7 unchanged. W-142: the framework packs stay PyPI-only and the names are bound just before the release that carries them — Arpit names that release. W-105 re-pins to TypeScript 7.1 GA, not the RC (SR-TYPES decision 11 amended); GA is not on npm yet, so W-105 and W-188 stay 🟣. Still needing a pushed `main` or a release: W-172, W-169, W-126, W-95. Next 🟢 for an agent: W-192.

Before it: **2026-11-24 (Claude Code), later: the queue has nothing an agent can close.** W-198 closed (the eight worktrees it listed were already gone; `codelaw-w139-held` and `.claude/worktrees/*` deleted on Arpit's word; the 13 unmerged `lm/`, `keep/`, `demo/` branches are untouched — `git branch -D` needs his word). Lockmaster's removal is committed (`d3589ef2`). **W-143 is now 🔴:** it waits on Arpit ratifying the four grammars (L11), not on W-195/W-196, which closed. What is left is the decider's (W-192, W-142, W-143) or needs a pushed `main` or a release (W-172, W-169, W-126, W-95), a date or W-105 (W-105, W-188), or is Cowork research (W-167, W-177, W-189; W-102 waits on W-189).

**2026-11-24 (Claude Code): W-199 closed on `main`; Biome's four project-wide rows are built on a new `sheets:` graph query (what loads with a file) and `import: { visibility: restricted }`; W-102 now waits only on W-189; next 🟢 is W-143, whose first step amends L3 and L7.** Before it: **2026-11-19 (Claude Code): W-196 closed in `lm/W-196-s2`; Biome's four project-wide rows are W-199 (W-198 stays the worktree cleanup); W-143 is 🟢.** Before it: W-181 closed in `lm/W-181`; next is W-196.** Before it: W-195 closed in `lm/W-195`; W-143 now waits only on W-196; next is W-196.** Before it: W-186 closed in `lm/W-186`; next is W-195.** Before it: W-190 closed for JavaScript (TypeScript gap named); next is W-186.** Before it: W-187 closed in `lm/W-187`; W-142 is now 🔴 in the inbox; next is W-186.** Before it: W-185 closed in `lm/W-185` (found and fixed a `find_decl` blow-up); W-186 is now 🟢; next is W-187.** Before it: W-182 closed in `lm/W-182`; next is W-185.** Before it: W-180 built and closed in `lm/W-180`; next is W-181.** Before it: W-178 built and closed in `lm/W-178`** — key casing, front matter fields, the `@example` region and `js/jsdoc-check-examples`; next is W-180. Before it: W-176 built and closed in `lm/W-176`** — 18 options-only rules (decision 2e of SR-RULE-FORMAT; 2d is W-183's); main merged in, tests green. Landing it on `main` is the next step, then W-178 and the rest of the 🟢 builds in queue order. W-198 (keep or drop the eight worktrees) is still waiting on Arpit; continuing in a worktree keeps it.

**2026-11-18, later (Claude Code, coordinator): all build agents stopped on Arpit's word; nothing more lands without a decision.** On `main`: W-183, W-184, W-179, W-191, W-192, W-196 slice 1. Not on `main`, each in its own `.claude/worktrees/` checkout with `lm/` branch (unfinished work, **not** verified — lockmaster's gate runs only the Python doc checks, no cargo): W-176 (4 commits, conflicts in `codelaw-native/src/lib.rs`), W-180 and W-181 (uncommitted), W-182 (2 commits, tests passed; waits only on the uncommitted lockmaster-removal edits in main's checkout), W-185 (`docs-sync` failed), W-187 (`work-system` failed), W-195 (SR guard refused), W-196 slice 2 (uncommitted). Before any of them lands: run `cargo test` and `codelaw test` for the packs it touches in its worktree. `target/` was cleaned (29.5 GiB; disk 1.8 GB, under budget). `~/my_programs/codelaw-w139-held` still waits on Arpit's word to delete.

**2026-11-18 (Claude Code, coordinator): six of the agents' changes are on `main` — W-183, W-184, W-179, W-191, W-192, W-196 slice 1; eight are held and their agents were resumed after the 5-hour rate limit.** Held: W-182, W-180, W-181 (wait on uncommitted `records/0013_LAW-11-dependencies.md` and `records/README.md` in main's checkout), W-176 (conflict in `codelaw-native/src/lib.rs`), W-185 (`docs-sync`), W-187 (`work-system`), W-195 (SR guard), W-196 slice 2. **Another session (11-17) removed lockmaster from the repo and left it uncommitted in main's checkout** (its worklog entry says Arpit commits it by hand): commit it only after the held changes land, or the three that touch those two records keep waiting. `~/my_programs/codelaw-w139-held` (non-git scratch, 78 MB, its ports landed) is a delete awaiting Arpit's word. Disk 30.5 of 29 GB approved; `target/` (23 GB) can be cleaned once no agent builds.

**2026-11-15/17 (Claude Code, coordinator): the build queue is with eleven agents, one per cluster, each landing through lockmaster.** Landed: W-197 (worktrees dropped), W-172 step 5 (L8 decision 5a: `peak_memory_10k` 72 → 90 MiB, the only budget raised by ruling; the time budgets still wait on CI), W-174 and W-193/W-194 (closed; the last two were already built), W-184 (file mode bits, EXE001/EXE002), W-191 (one record per graph), W-196 slice 1 (Biome's tail: 41 rows classed, 18 rules built). Running: W-176→W-178, W-179→W-180, W-182, W-183→W-181, W-185→W-186, W-187, W-192, W-195→W-190, W-196 slice 2. **W-105 is blocked on the world, not the decider:** no TypeScript 7.1 RC on npm yet (`typescript-bump.yml` opens the re-pin PR itself when it appears); W-188 waits on it. Left for others: W-142 (Arpit), W-169/W-126/W-95 (need a push or release), research W-167/W-177/W-189 (Cowork), W-143 and W-102 (wait on the rest). Disk: 24 GB of 25 approved — the agents share one cargo target. Eight old `lm/handoff-*`/`lm/save-*` branches and one old `lm/` branch carry commits not in `main`; left for the decider.

**Ruled 2026-11-14 (Cowork, voice docket; filed on *"file it"*): W-197 — drop all three worktrees** (`W-139-jsdoc`, `W-139-jsnat`, `W-174b`): every commit is in `main`, only `.fux/index` files changed. W-197 is 🟢 agent. The inbox is empty.

**Ruled 2026-11-09, later (Cowork, voice docket; filed on *"file it."*): W-139 closed.** Built rules stay (2,319 of 2,590 port rows). The 271 left: W-178–W-196 (19 items — tables ratified for D401/D421, UP035, RUF001–003 and the stdlib deprecations; target-gated findings; file mode bits; the Python project graph; the JS value-type rows on W-105; a code-path-graph research item; `using`; graph records; a defaults page; four tails), B-081–B-084 (Airflow ×5, PLE2514, TID254/255, two Pylint rows), and classes in the proposal §14. SR-CODE-PATH-GRAPH (0121) filed `proposed`. The inbox is empty.

**Ruled 2026-11-09 (Cowork, voice docket; filed on *"file it."*):** W-172 — `peak_memory_10k` to **90 MiB** by amending L8 (🟢, agent amends SR-LAW-8 and `perf/budgets.toml`). W-174 — `boolean-datetime` not-applicable (🟢, re-class and close); decision 8 moved to research **W-177**. W-139 — the js rows no rule can carry: layout to the formatter, react-hooks `fbt`/`invariant`/`syntax`/`todo` out, the 19 options-only rows to **W-176**. Parked, still in the inbox: W-139's Airflow (now with an out-of-scope option), data/Markdown/`check-examples`, Ruff and Pylint rulings — Arpit wants W-139's framework rows first.

**2026-11-08 (Claude Code, coordinator, later): the green queue is with four agents.** W-175 landed (`b78b45f8`; step 4 is the inbox's data-package question). The css `no-descending-specificity` fixpoint fix landed (`a5f3aa64`). Running: W-172 (pushed CI: check_cold_10k, peak_memory_10k, lsp_after_edit over), the corpus-snapshot and guard-replay fixes, W-174. Waiting on Arpit: the `data-polyfills` ruling, then a push of `main` for W-126, W-169 and W-172's CI proof. Disk 7.2 GB of the 5 GB budget (7 approved).

**2026-11-08 (Claude Code, coordinator): the parallel run continues.** In flight: W-162 cross-file (last capability), W-172 peak memory (107 > 72 MiB; `mcp_rules_for_path` fixed), W-139's js and python strands (~400 rows). Waiting on Arpit: a push of `main` (115+ commits; the classifier refuses Claude Code's push) for W-126, W-169 step 3, W-172's CI proof and the zip alerts; a release for W-95.

**2026-11-07 (Cowork, docket): W-105's `check_types_*` budgets ruled — *"Leave unset"*** (reported only, L8 decision 6); W-105 🟣 on the 11-10 RC re-pin. W-173's Ruff `=0.0.21` was ruled and landed the same afternoon by Claude Code (`5f472943`). The inbox is empty.

**2026-11-07 (Claude Code): `main` pushed by Arpit to `7cdb480b`** (Claude Code's push is refused by the permission classifier, so pushes are his). GitHub then reported five Dependabot advisories on `zip` 8.6.0 — W-173.

**Ruled 2026-11-07 (Arpit, Claude Code, multiple choice): W-168 step 6** — *"No budget yet (Recommended)"*: the six `graph_*` rows stay context-only until W-167's design is built; then 10k and 100k get budgets from CI runs (L8 decision 4's method). W-168 closed and archived; its numbers are [`experiments/graph-scale/RESULTS.md`](../experiments/graph-scale/RESULTS.md), the budgeting follow-up is [W-167](open/W-167-graph-architecture-design.md) step 6. [W-168](../archive/open/W-168-graph-scale-measurement.md)

**2026-11-05 (Claude Code): `main` pushed** — Arpit pushed to `d5006de0` (*"git push done"*), then the 19 commits after it were pushed to `3b53d1a8`. W-126's and W-105's runs are unblocked.

**Ruled 2026-11-05 (Claude Code, multiple choice): W-162 and W-163.** W-162: *"Allow multi-file (Recommended)"* — a fix may edit several files, verified per file plus a graph check for new unresolved references, written all-or-nothing, `auto` only when every reference resolves statically, never on save or from the per-edit hook; SR-LAW-4 decisions 10 and 12 amended (not built), W-162 🟢 `agent`. W-163: the proposal accepted as presented (`on_edit` per rule with its defaults; `[targets]`, Python from `requires-python`'s lower bound, explicit browser minimums, per scope and per rule), call 1 *"Own table (Recommended)"* (codelaw's own ~250-row cited browser table; caniuse and MDN stay refused under L2), call 2 *"Target-gated (Recommended)"* (`py/lru-cache-with-maxsize-none` 3.9, `py/lru-cache-without-parameters` 3.8). Written into SR-LAW-4 decision 12, SR-CONFIG 11e–11f, SR-RULE-FORMAT 2b–2c (not built); W-163 closed, its build is W-166 (🟢 `agent`). [W-162](../archive/open/W-162-fix-capabilities-build.md) · [W-166](../archive/open/W-166-save-behaviour-and-targets-build.md)

**Ruled 2026-11-05 (Claude Code): W-165 — keep the twelve unmerged local branches** (a demo, three `keep/` Fux-index branches, eight stale `lm/` handoff and save branches; listed in the item). Their unique text is superseded; no `branch -D` without a new ruling; `lockmaster doctor` listing them is expected. [W-165](../archive/open/W-165-stale-branches.md)

**Built and closed 2026-10-30 (Claude Code): W-129** — `deps/licence`, `deps/lockfile-sync`, `deps/version-drift`, `deps/runtime-agreement` (SR-RULE-PACKS decision 15). Found on the way: the engine keeps one finding per rule and span, so `deps/vulnerable`'s transitive findings (all on the manifest's first line) collapse to the first — `deps/licence` reports its transitive ones as one listing finding; `deps/vulnerable` is unchanged and needs the same treatment.

**Ruled 2026-10-30 (voice): W-145 — providers.** No copy of Tailwind's class order in codelaw: `@codelaw/provider-tailwind` (npm only, the release's version, peer dependency `tailwindcss`) builds the table from the project's installed Tailwind; the engine runs it with Node and caches it by Tailwind version and config hash. The `tailwind` pack depends on its provider (exact pin) and names it in `codelaw-pack.toml`; L6 is amended when it is built. `[providers] on_missing` is `skip` (default) or `error`. Then all three L11 asks ratified (D-48 `tailwindcss` in fixtures only, D-49 the Prettier-plugin parity instrument, leave for Claude Code to run them) — W-145 is 🟢 `agent`: records and the provider first, the pack's registration after W-139.

**Merged 2026-10-30 (Cowork): the queue is 14 items, from 22.** W-151 is the whole 0.4.1 release (was also W-150, W-134, W-135); W-142 all new-pack names (W-147); W-95 both editor stores (W-117); W-97 the Action and pre-commit (W-64); W-105 types and the version watch (W-106); W-141 the formatter with Oxc's (W-148).

**Reviewed 2026-10-30 (Cowork): the queue, item by item.** `main` is red since the batch landing (W-149 🧨, first). W-132 was built and is now closed. W-129 is unblocked; W-95's install docs are unblocked; Open VSX still waits on claim #14928; W-134/W-135 wait only on the next release.

**Researched and filed 2026-10-30 (Cowork): Oxlint → W-148, B-066.** Oxc's native formatters beat codelaw's on W-141's corpus (CSS 88.6% vs 41.8%, Markdown 97.3% vs 73.3%) — W-148 measures them in codelaw and brings an L11 entry to Arpit; 18 Oxlint-only rules join W-139 (2,590); 38 bug rules corpus-run for `recommended`. `migrate oxlint|oxfmt` is B-066.

**Ruled 2026-10-30 (voice): W-144 closed — round 2 joins W-139.** A `testing` npm pack (182 rules, a preset per framework) and a `nextjs` npm pack (22, on when installed); SonarJS, Pylint and jsdoc opt-in presets; regexp and promise on by default (70 rules into `js/recommended`); TSLint's 6 built. W-139 now builds 2,572 rules; Tailwind's 8 are W-145's; W-147 binds the two npm names.

**Researched 2026-10-30 (Cowork): W-144, round 2.** 1,211 more rules (SonarJS 295, Pylint 444, test plugins 249, jsdoc 78, regexp 82, Next.js 22, Tailwind 24, promise 17); 879 to port. Both rounds: 2,580 to port, codelaw 689 → ~3,270. R5–R8 put to the decider (ruled above).

**Ruled 2026-10-30 (voice): W-138 closed — build everything.** W-139 builds 1,745 rules (1,690 + ESLint's 16 taste rules + Ruff's 39 framework rules in five PyPI packs: django, fastapi, airflow, numpy, pandas); tranche A on by default. Filed: W-142 (their names), W-143 (Vue/Svelte/Astro/GraphQL as languages), W-144 (round-2 research), W-145 (Tailwind pack + class sorting), W-146 (PR hygiene; SR-ARCHITECTURE decision 14 widened).

**Researched 2026-10-30 (Cowork): W-138, rule parity.** [The proposal](proposals/rule-parity.md): the nine linters ship 3,431 rules; 2,438 apply to codelaw; codelaw covers 653 (27%) — all 64 of ESLint's recommended, 74% of html-validate, 77% of markdownlint, 20% of Ruff, 0% of unicorn and jsx-a11y. 1,690 to port, tranches A (84, recommended upstream) · B (unicorn 366) · C (513 stable) · D (Ruff long tail 591) · E (preview 136). Formatter vs Prettier measured: CSS 42%, HTML 17% → W-141. Inbox: R1–R4.

**Ruled 2026-10-30 (Cowork, voice docket), written on *"file it."*:** **Q-A → B**, a finding about `.nvmrc`, `.python-version`, `.tool-versions`, Dockerfile, CODEOWNERS or yarn classic `yarn.lock` shows on the manifest **and** on that file's line — L3 amended for findings only, W-136 — **built and closed the same day** (Claude Code): SR-LAW-3 decision 10, rules add the second place through `NativeRule::elsewhere`; `requirements*.txt` (B-051) was not added and is yours to rule. The `deps` names are W-134 (PyPI pending publishers) and W-135 (npm hand publish), just before the deps release. The Action is renamed **`codelaw check`** with a shorter description (the Marketplace refused both on v0.4.0); listed on the next release. Open VSX: no token, trusted publishing; claim #14928 waits on Open VSX. W-118's R1–R3 adopted as proposed (*"whatever you propose"*): W-118 closed, W-102 is the agent's.

**Ruled and filed 2026-10-30 (Cowork, voice then chat): W-128–W-133** — [the proposal](proposals/deps-flags-markers-reviews.md) is the design until each item writes its record. A nineteenth pack, `deps` (npm and PyPI): `deps refresh` merges advisories from an on/off source list (the configured registry first — npm bulk advisories, PyPI JSON — then OSV; safer answer wins; a blocked source → `deps/incomplete-scan`), `deps/vulnerable` gives the lowest known-clean version (current major first), direct and transitive (overrides); agents get it through MCP `check_dependency`, the hook (inform/block per severity, default inform) and the skills. `data/outdated-dependency` and `data/stale-deps-snapshot` move to `deps/`. W-129 adds licence, lockfile sync, drift, runtime agreement; W-130 flag expiry (generic accessors, wrapper detection, registry + inline); W-131 TODO/skip markers (ticket and date configurable); W-132 complexity, React limits, CODEOWNERS; W-133 a review-comments-to-rules skill on all four platforms. Inbox: the four `deps` registry names, and Q-A (non-L3 files; A built meanwhile).

**W-109, Bitbucket — ruled 2026-10-28 and applied (Claude Code).** The decider: *"No need to build out that Bitbucket CI itself. Remove that. Just have serif and code [insights] configurable."* `codelaw init --ci bitbucket` and its template are removed (`--ci bitbucket` is an unknown value); `--format bitbucket` (Code Insights) stays; USAGE §Bitbucket Pipelines shows the step to copy, `CODELAW_CODE_INSIGHTS` and `CODELAW_SARIF` its variables, and a test runs that block's script (SR-CLI-MCP 12b, SR-PACKAGES 15a: no pipe, no generated step). Open, 🔴 `arpit`: the live proof after v0.3.0.

**Ruled 2026-10-27, written 2026-10-28 (Cowork, voice docket): the inbox's rulings.** L11 §3 gains the five bench rivals (D-37…D-41, CI-only) and `typescript` 7.1 for tests and CI (D-45); the project's own TypeScript is confirmed no dependency (SR-TYPES decision 5); SR-RULE-AUTHORING 6a's promotion criterion is ratified as proposed; `hook_pre` stays `unset` (L8); the VS Code upload is `curl`, no `vsce`/`ovsx`; the Action keeps SARIF on `gh`, a moving `v0`, a Marketplace listing; W-102's experiment is approved (Claude Code CLI, Fux in arm C, a pilot first). W-93, W-99, W-100, W-102 and W-104 are 🟢. Filed: W-108 (the oxlint live capture — taken, and it disagrees with W-107's fixture), W-109 (Bitbucket Pipelines, SARIF configurable), W-110 / W-111 (session 2df06f6d's leftover worktrees); W-112 (the spell words file, `init` adding the spell pack by default, `codelaw spell learn` — SR-SPELL decision 1 reversed, not yet built). PyPI day 1's uploads landed 2026-10-28.

**Landed 2026-10-27 (Claude Code): W-104, the records for type-aware rules.** L3, L5, L6 and L8 amended on W-101's ruling: type-aware TypeScript is in the core when the project has TypeScript ≥ 7.1, asked through codelaw's own Node helper; the TS version is an input; Node at runtime for type rules only; hooks never load a cold program. Design of record: SR-TYPES (built: no). Open on the decider's two L11 answers (the project's TS is no dependency; codelaw's CI copy of `typescript` 7.1 is one). W-105 builds it after.

**Ruled and filed 2026-10-27 (Cowork): W-103, the spell pack.** codelaw's own spell checker, not CSpell: a separate `spell` pack on npm and PyPI; `spell/known-typo` on once installed (auto-fix), `spell/unknown-word` opt-in (suggest); word data in the pack, from SCOWL, VarCon and CSpell's MIT software terms (L11 D-42–D-44); the known-typo list generated by codelaw from SCOWL, never `typos`' or codespell's. Design of record: SR-SPELL (built: partly). **First increment landed 2026-10-27 (Claude Code):** eighteen packs (L6, SR-RULE-PACKS, SR-PACKAGES amended); `spell/known-typo` with 188,151 generated typos; judgment calls in SR-SPELL *as built* — a node-kind table instead of query files, SCOWL's size-95 lists not counted as words (they hold the commonest misspellings), identifiers in prose skipped. Next: the identifier rule, then the dictionary.

**Filed 2026-10-26 (Cowork): W-73, configurable approved calls.** The five HTML-sink rules will read a `sanitizers` option (`extend` or `replace` the built-in list; `{ name, module }` matched through the import, a bare name only as a global), and `js/use-instead` / `py/use-instead` report a call to `fetch`, `console.log`, `process.env`… where the project has a wrapper. SR-RULE-FORMAT 2/3a/3b already amended; unbuilt.

**Built 2026-10-26 (Claude Code): W-63, CSS Modules.** A stylesheet named `*.module.css` / `*.module.scss` (or matching `[css] modules`) is a module: the `css/*` rules read its syntax, the project graph joins its classes with the `styles.x` that JS and TS read, and the npm-only `css-modules` pack (5 rules) reports unused classes (in the stylesheet), undefined ones (in the JS or TS file), bad `composes`, naming and `:global`. Seventeen packs now, fifteen on npm and ten on PyPI. Closed; the pinned corpora for SCSS and CSS Modules are on W-62's *Left* list.

**Built 2026-10-26 (Claude Code): W-62, SCSS as a CSS dialect.** `.scss` is linted and formatted (L3 amended); tree-sitter-scss 1.0.0 is vendored (L11's list, D-33); 64 of the 71 `css/*` rules run on it; a new `scss` pack (15 rules, `scss/recommended`, `scss/strict`) makes sixteen packs, fourteen on npm and ten on PyPI. Not done: the grammar still reads some modern Sass as `ERROR` (`@if not …`), so the CSS and SCSS rules still read the text and `scss/at-if-no-null` fixes `!= null` only; no pinned SCSS corpus yet; the graph does not read `.scss`. W-63 (CSS Modules) is next and adds a seventeenth pack.

**2026-10-26: L11 ratified** — no dependencies unless the decider ratifies each by name in its list (§3 of the law since W-90; the old file is `archive/DEPENDENCIES.md`) (ruled 2026-10-26: 29 ratified, `strsim`/`anyhow`/`postcard` replaced by W-67; W-65 built the CI check: `crates/codelaw-cli/tests/dependencies.rs`).

**2026-10-26 docket:** the inbox holds only W-38 (PyPI by hand). Ruled: watch polls (no `notify`), hook passes no profile, pre-commit `language: system` now + W-64 mirror later, CSS/SCSS rules move to the tree-sitter-css fork + tree-sitter-scss (B-047 → W-62), W-45's PR is Claude Code's.

**2026-10-26 (Cowork): L10 ratified** — every file codelaw writes into a consumer's repo comes from a template in `templates/` ([SR-LAW-10](../records/0012_LAW-10-consumer-templates.md)); not built yet (W-60). W-59 renames `[[overrides]]` → `[scope.<name>]` and `[profiles.*]` → `[profile.*]`. W-58 adds max-lines / max-lines-per-function / max-params (built 2026-10-26: `js/size`, `py/size`, opt in; the corpus counts and CI's `perf` run are left).

**2026-10-25 (Cowork): new feature work filed, not built.** CI-vs-local severity (profiles, agents on `ci`), a per-glob severity `remap`, dated exceptions (`expires`, `warn_days`, `require_expiry`, git-checked `added_by`) and `react/no-context` — W-39, W-40, W-41, rulings in [the compare doc](compare/ci-profiles-and-dated-exceptions.compare.md). Each build writes its record, schema and loader in one change: SR-CONFIG §1 is parsed by `crates/codelaw-config/tests/schema.rs`.

**Built 2026-10-26 (Claude Code, lockmaster): W-55 `security-ts`** — 16 rules, 10 in `sec-ts/recommended`, 6 more in `strict`; archived.

**Built 2026-10-26 (Claude Code, lockmaster): W-54 `security-js`** — 66 rules, 55 in `sec-js/recommended`, 11 more in `strict`; archived. Two catalogue fix classes could not be met with the edit primitives (`no-bidi-characters`, `no-cleartext-http`); W-55 builds on it.

**Built 2026-10-25 (Claude Code, six parallel worktrees, merged):** W-47 baseline history, W-52 `deps refresh` (L5 amended: the one networked command), W-53 security-pack groundwork (L6: fifteen packs) — closed; W-44 watch, W-45 CI formats, W-50 git hooks — built, each waiting on a ruling or a PR from the decider. W-54–W-57 are now open to an agent.

**Built 2026-10-26 (Claude Code):** W-57, the `security-python` catalogue — 61 `match:` rules (Bandit and Ruff `S` ported; Django, Flask, FastAPI, ML loaders and LLM rules), `sec-py/recommended` (57) and `strict` (+4), the README's Bandit accounting. Still `preview`: no rule is `stable` until its corpus count is reviewed, and the PyPI upload of `codelaw-rules-security-python` is the decider's, by hand (W-38's pattern). Three rules the catalogue called `suggest` are `manual`: `no-xpath-injection`, `no-xmlrpc`, `no-cleartext-http`.

**Also filed 2026-10-25 (Cowork):** W-44 watch mode · W-45 CI formats · W-46 exceptions report (waits on W-40) · W-47 baseline history · W-48 `migrate` (ESLint, Ruff, stylelint, Biome; no oxlint — moved to the backlog as B-050 the same day) · W-49 dev-server plugins (waits on W-44) · W-50 git hooks. Then W-51 (scheduled auto-fix PR) and W-52 (dependency latest versions; the decider ruled `deps refresh` the one network command). Type-aware via typescript-go: parked as B-049 with [a proposal](proposals/type-aware-rules.md). Security: W-53 (groundwork, amends L6 to fifteen packs) then W-54–W-57 (`security-js`, `-ts`, `-html`, `-python`).

*Updated 2026-10-24 (the parallel session: W-20, W-21, W-24–W-28 merged to `main` `82df231`, unpushed).*
**Where things stand:** the laws L0–L8 are accepted (L8's budgets still
`unset`); every record 0101–0115 is accepted. **The engine is complete**
(L7, L6 decision 3; `law-gate.py` lists nothing): 20 crates under `crates/`,
the `codelaw` binary with `check`, `fix`, `format`, `test`, `rules`,
`explain`, `tree`, `new-rule`, `init`, `cache`, `graph`, `config`, `match`,
`hook`, `sync-agents`, `baseline`, `deprecate`, `daemon`, `bench`, `mcp`,
`lsp`. **Nine packs since W-31 (2026-10-24)** — `js`, `ts`, `react`,
`node`, `stencil`, `html`, `css`, `python`, `data`; eight on npm, six on PyPI,
the split in `FIRST_PARTY_PACKS` (pack.rs) — 419 rules, 3,949 example checks,
every pack green; every rule `preview`. W-01–W-02, W-06–W-17, W-22–W-23 are closed and archived.
Verified on `main` `f75c848` in a cloud clone (rustc 1.97 — the pinned 1.99.1
cannot be downloaded there): clippy clean, `cargo test --workspace` green,
every pack 0 failed. **0.1.0 is on npm** (2026-10-24, W-29: the five-pack
layout, 14 names, trusted publishing bound), published by hand from a
failed CI run's `dist`; **PyPI has nothing** and starts at 0.2.0 (W-30).
**W-31 is committed** (`da9b207`) and `@codelaw/rules-python` is off npm;
0.2.0 first-publishes `rules-ts`, `-react`, `-node`, `-stencil` by hand.
**The review's fixes are merged, not pushed** (2026-10-24): W-24's seven CI
fixes, W-27's hygiene (MSRV is **1.97**, the pinned `ruff_*` crates' floor),
W-28's token-stream layout check, W-25's register and inbox-age rules, W-26's
`docs-sync.py` and `*/project` presets, W-20's pinned corpus, W-21's patch
checked against upstream. On `main` `82df231`, rustc from `rust-toolchain.toml`:
clippy `-D warnings` clean, `cargo test --workspace` 449 passed, `codelaw test`
on all nine packs 0 failed, 0 advisory warnings.

**What the 2026-10-22 review found (filed 2026-10-24 as W-24–W-28):** CI
cannot pass on `main` as it stands — `bench/mod.rs`'s `not(unix)` `wait`
does not compile (both Windows builds red, so no `dist`, no attestation, no
release), the SR-guard replay fails nine as-is WIP merges, the verdict cache
keys miss inputs the tests read, the law gate still runs `--report` (W-24).
The records and work files drifted from the tree — `codelaw-graph` and
`perf/` have no owner, the register's `built` column is stale for seven
records, dead `B-nnn` ids are cited, item files name landed blockers (W-25).
The README's roadmap, command table and the CHANGELOG lag the binary (W-26).
`rust-version = "1.85"` is false (let-chains need 1.88), one process-kill
is duplicated, Windows has no `daemon` and nothing says so (W-27). The
layout-rule check is defined by what Biome does, not by codelaw (W-28 — the
decider: *"biome is not the right thing to reference; build how we design
it"*).

**The decider's rulings of 2026-10-22** (merged 2026-10-24 as `f75c848`):
npm's Artistic-2.0 passes L2; `js/no-irregular-whitespace` narrowed and
`css/media-query-no-invalid`'s example rewritten (W-23 closed; B-045 holds the
formatter's meaning change); `tree-sitter-css` forked in-tree with the
upstream patch in `crates/codelaw-lang/grammars/tree-sitter-css/upstream/`
(W-21 steps 3–4); the `.github/` templates placed (W-06 closed). **Still the
decider's (inbox):** the one-time registry setup (W-03, W-04), the
`npm`/`pypi` environments with the `v*` tag rule (W-18) — both answered
"later, keep the row" on 2026-10-22 — and L8's budgets after the `perf`
job's first run on `main` (W-19). **The push of `main`** is the decider's,
after W-24 lands (ruled 2026-10-22: "push after the review's fixes land").

**Ground it before you edit it** — `git log`, the queue, `cargo test`.
Concurrent sessions are the norm here: the 2026-10-22 rulings sat on a branch
for two days because another session's edits were uncommitted in the main
checkout.

## 2 · In flight, and the immediate next step

**2026-11-14 (Cowork):** the inbox is empty. **Next for Claude Code (🟢):** W-197 — `git worktree remove --force` the three worktrees and `git branch -D` their `lm/` branches (the Cowork bridge cannot unlink).

**2026-11-09 (Cowork, later):** the inbox is empty; W-139 is closed. **Next for an agent (🟢):** W-172's L8 amendment, W-174's close, W-176, and the 🟢 build items W-178–W-196 (W-196 Biome first needs its framework rows classed). **Cowork:** W-177, W-189.

**Ruled 2026-11-05 (Cowork, voice; filed on *"file it."*):** the inbox is empty. The `spell` budget is 2,500 ms. Multi-file fixes have their own record, **SR-MULTI-FILE-FIXES** (configurable, safeguards fixed). The browser table is a data package (**L6 decision 15**), checked weekly by CI (W-166 step 5).

**Researched 2026-11-05 (Cowork):** W-161 is closed. 151 rules wait on a fix capability: 112 move with six capabilities, built by W-162 in the order in `work/proposals/fix-capabilities.md`, and 37 are re-judged `manual`. W-163's proposal is `work/proposals/save-behaviour-and-targets.md`. **Inbox:** W-162's multi-file fixes and W-163's proposal with its two calls.

**Ruled 2026-11-05 (Claude app, voice; filed on *"file it."*):** positioning — lead *"Your team's rules, enforced on every AI edit"*, then deterministic and the same with no AI (W-164). Every pack is still built (W-139, W-141, W-143, W-145), pausing refused; **W-102 runs only after W-139**; rework measurement is B-072.

**Ruled 2026-11-05 (Cowork, voice; filed on *"file it."*):** the inbox is empty. **W-139** — no manual ceiling at all: L4 decision 6 retired; W-139 removes `packs/fix-ladder.toml` and lands its 231 held ports. **W-141** — Oxc's formatter crates ratified (L11 D-52); W-141 builds them. **W-156** — closes once only the ~119 capability-blocked rules are left, their `fix_pending:` naming W-162 (L4 decision 5 amended); **W-161** researches the six capabilities, **W-162** builds them (🟡 on W-161); **W-163** researches per-rule save/agent-hook behaviour and target versions, configurable, with defaults. **Next for an agent (🟢):** W-139 step 2a, W-141's Oxc build, W-156's moves.

**W-119 step 1 built 2026-10-29 (Claude Code):** Arpit ruled *"Admit main in pypi"* — over a v0.3.1 tag or a W-119-only rule — so `publish.yml -f only=pypi-new` runs from `main` and uploads one new project from v0.3.0's attested build. **Next:** the loop, one name at a time from `codelaw-rules-scss` (the inbox row); the first run is the test of the new mode.

**Ruled 2026-10-29 (Cowork, voice):** the next release is **0.3.0 through CI** (W-116) — npm everything, PyPI only `codelaw` and the six packs that exist; it replaces W-86's v0.2.0 Release. W-114: drop all five worktrees. W-95: Open VSX now (W-117), the Marketplace by hand on release day. W-105: agents add the four type questions (SR-TYPES decision 4), profile before budgets. W-102: redesign first (W-118, research). W-103: spell measured as its own operation (B-062 for the shared benchmark). The inbox holds only PyPI days 2–4, W-97's Marketplace tick and W-117.

**Reconciled 2026-10-29 (Cowork):** nothing open was done. The v0.2.0 GitHub Release is still not created (`codelaw` absent from PyPI); PyPI day 2 is today. W-111 merged into W-114 (drop all five recommended); W-115 filed (the spell pack's first publish); W-95's Marketplace token is blocked by Azure, and global PATs end 2026-12-01. PyPI's pending publishers cannot create many projects at once — one per repository · workflow · environment.

**In flight 2026-10-28 (Cowork):** PyPI day 1 — uploads and trusted publishers done 2026-10-28; Arpit runs `gh release create v0.2.0` (the inbox row). **Next for an agent (🟢):** W-108's fixture and test, W-104 and W-93 to close, W-100's first batch, W-110 on the Mac; W-102's pilot on the Mac. The inbox: PyPI days 1–4, W-95's accounts, W-97's Marketplace step, W-111.

**W-101 ruled 2026-10-27 (voice, Cowork):** type-aware TS rules run on the **project's own TypeScript ≥ 7.1** through a small Node helper (`codelaw-types`), not a Go helper or a pinned TS; rules go in the existing `ts` pack; no new LSP; Node at runtime for type rules; preview on the 7.1 RC (2026-11-10), stable after GA (2026-11-24); oxlint's type-aware mode covers the gap (W-107). Records first (W-104: L3, L5, L6, L8, SR-TYPES), then W-105, then the version watch W-106. [Proposal](proposals/type-aware-rules.md).

**W-107 closed 2026-10-27 (Claude Code):** oxlint's type-aware findings reach codelaw as `adapter/oxlint/typescript/<rule>` through the existing adapter (no parser change); the manifest now maps oxlint's `typescript/` to `typescript-eslint/` for shown-once, and does not cache oxlint while `typeAware` is on. Proven on a fixture built from oxlint's documented JSON; a live capture waits in the inbox (L11).

**Docket 2026-10-27 (voice, Cowork), W-05 and W-36 ruled:** build the pre-write gate and the repo-specific brief (W-93, records first); fill the adoption gaps (W-94 migrate, W-95 extension, W-96 agent auto-format, W-97 Action, W-98 `llms.txt`, W-99 rival bench, W-100 rule promotion); research type-aware TS again (W-101); run the guidance-vs-check experiment (W-102). No speed claim until W-99.

**Docket 2026-10-27 (voice, Cowork):** the publishing is split by day — W-86 (Wed 10-28: four W-38 packs + the v0.2.0 Release), W-87 (Thu), W-88 (Fri), W-89 (Sat), four new PyPI projects a day, the command in each inbox row; W-85 first-publishes the nine npm packages that are not on the registry and trusts them and the 15 Fux index packages. **Open for the decider in W-85:** the version the nine (and W-88's second half, W-89) are first published at — none is in v0.2.0. Ratified: `tree-sitter-cli` 0.25.10 (D-36; W-62 back to agent) and `fux-engine` unversioned, pinned per commit and bumped by PR (D-34; W-91). L11 becomes "dependencies" and absorbs the old dependency list, now `archive/DEPENDENCIES.md` (W-90). W-45 closed; W-51 parked as B-053. CI on `main` is red since 2026-10-26 (W-84, 🧨).

**Release state, 2026-10-25 (Cowork):** all 19 npm names exist and trust `publish.yml`, but the engine and eight packs are still 0.1.0 there. **W-37 (Claude Code, now):** commit the npm-only `publish.yml` run (L6 decision 9 amended on Arpit's ruling), Arpit pushes, tag `v0.2.0`, run it, check the 19 names. **W-38 (🔴 Arpit, 2–3 days):** the four remaining PyPI packs by hand (four new projects a day), six trusted publishers, then `gh release create v0.2.0` on the same tag brings `codelaw` to PyPI. W-03, W-04, W-29–W-32 are closed and archived into those two; the *later* presets are B-048.

**Next:** the decider pushes `main` — CI's first run proves W-24 (green),
W-27 (the `msrv` job, the win32 smoke) and gates L8's budgets. **Next for an
agent:** W-32's two packs (steps 2–4), W-19's `perf` pin and the three repos in `bench`; W-20's snapshots, W-25 and W-26 are done (2026-10-24). W-05 is Cowork research only (rule 37a). **Run one cargo build
at a time on this machine** (LESSONS 2026-10-24).

**Docket 2026-10-24:** W-21 closed (fork kept, the PR is B-046, DoD 3 restated
engine-only, a CSS-tree port is B-047); W-32 named (`rules-redux-toolkit`,
`rules-tanstack-query` — renamed from `react-query` 2026-10-25 — Redux Style Guide); W-28's token rule confirmed; W-20's
build-and-test leg dropped; W-19's machine (`ubuntu-24.04`) and three repos
named; step 5 of the registry setup done. Left in the inbox: PyPI step 4, L8's budgets.

**2026-10-25:** `main` pushed and **CI green on every job for the first time** (run
40124005285) — W-18, W-20, W-27 closed; W-24 waits only on a docs-only push skipping
`perf`. The L9 / SR-WORK-NOW / SR-WORK-CLEANUP hooks exist and are wired (written
from the records; `target/` cleaned on the decider's ruling). `bench --repo` times the
three pinned repos (W-19). On `ubuntu-24.04` three p95s sit above their Mac
proposals (`check_cold_10k` 8701 ms, `format_warm_10k` 1353 ms, `mcp_rules_for_path`
40.8 ms), so the proposals must be re-applied from CI's runs before the decider rules.

**Docket 2026-10-25:** `main` pushed; L8's budgets ruled by method (min(target, 1.5 × worst CI p95), a capped one back to the decider; W-19 applies it with `gh` on the Mac); PyPI step 4 — Arpit logs in, Claude adds the seven; 0.2.0 bumped in the tree (uncommitted), command list in W-31; W-29's 8-platform check moved to 0.2.0; W-33 filed (two Stencil rules).

**2026-10-25 (Cowork, W-05):** the Fux layer is ruled — each pack's Fux index is its own optional package, built in codelaw's CI, on npm and PyPI (W-34: built 2026-10-26 — L6 decision 12, `scripts/fux-index.py`, `init` only prints the install lines when `.fux/` exists; left: Arpit reserves and publishes the 16 names, and ratifies `fux-engine` as D-33). W-35 puts "before, while and after the AI writes" on the README, the while beat labelled until W-05's `hook --pre` ships. W-05's next step is its step 1 payload capture (Codex, Copilot CLI, Kiro).

**2026-10-25 (Cowork, README):** the README is the pitch (story, four moments, the ESLint/Prettier/Biome comparison) and `USAGE.md` the how-to; `docs-sync.py` checks both. W-36 (research) checks the claims against the incumbents and finds the adoption gaps.

**Open questions for the decider, carried from earlier sessions:** W-11's two default
gaps (self-aliased private packages; CSS only for linked stylesheets); W-13's
`on_touch` default for non-deprecation baselines and `codelaw/stale-baseline`
as `manual`; W-15's per-project tree-cache bound; a `rustfmt.toml` and a
one-time format of the tree; whether the html pack's `entities.json` (WHATWG,
CC BY 4.0 via html-validate's MIT copy) passes L2; renaming
`yaml/document-start`; `codelaw check <file>` with no config taking the
file's folder as the project root; every pack rule shipping `preview`;
upstream's noisy defaults kept in `html/require-sri`, `html/valid-id`,
`html/button-type`; `json/package-engines` `>=22` and
`toml/pyproject-requires-python` `>=3.11`.

**W-29 / W-30** (🟡, `arpit`): the first publish, by hand from Arpit's machine
(his ask, 2026-10-24), npm then PyPI, from one CI `dist`; the commands are in
the item files. The npm org `codelaw` exists (checked 2026-10-24).
**W-04 / W-03** (🔴): built, timed, merged; the first release waits on the
registry setup (the go was given with npm 0.1.0; `BLOCKED.json` is `PROCEED`). **W-18** (🟢): the environments
and their tag rule set 2026-10-24; CI's first run proves the rest. **W-19** (🟢): pin `perf` to `ubuntu-24.04` and bench the three repos; the budgets after CI's first `perf` run.

## 3 · Standing constraints

- The laws: L0 (records are the only source; links, never restatements), L1
  (retired records are archived), L2 (every dependency is free, open source and
  permissive — no paid, no copyleft, dev tooling included), L3 (nine
  languages, alone or combined), L4 (every rule has a fix), L5 (no model in the
  engine), L6 (`codelaw` on PyPI + npm, identical; rules as five packs on both;
  npm sub-packages only `@codelaw/*`), L7 (linter and formatter, always both),
  L8 (performance budgets: never exceeded, never loosened). See
  `records/0001_LAWS.md`.
- Adapters must pass L2 too: yamllint (GPL-3.0) is out.
- The queue is the list; a blocker is a file; nothing closed is deleted.
- A change under `crates/` stages its owning record (the guard enforces it once
  installed); `crates/codelaw-cli/tests/` holds the layer, licence and law
  checks.
- Rule files are YAML 1.2 (SR-RULE-FORMAT decision 3d); `where:` and the fix
  primitives are SR-RULE-FORMAT decisions 3a–3c.
- **Releases come only from `publish.yml`, and it compiles nothing** — it
  uploads the `dist` a green `ci.yml` run on `main` assembled (SR-PACKAGES
  decisions 11–12). The version is set only with `scripts/version.py --set`.
  `ci.yml` and `publish.yml` keep their names: the registries' trusted
  publishers are bound to them. The Rust toolchain is pinned in
  `rust-toolchain.toml` (SR-PACKAGES decision 13); bump it in its own commit.

## 4 · Lessons learned

- **Skip the compile, not the checks** — a push that changes no engine source
  restores its eight wheels from cache; the binary's tests still run
  (`work/LESSONS.md`, 2026-10-20).
- **Run a new rule over real code** — its own examples passed while eight
  false-positive patterns hid; a corpus run found them (`work/LESSONS.md`).
- **Write a benchmark's output outside the folder it checks** — otherwise the
  second run checks the first run's output (`work/LESSONS.md`, 2026-10-19).
- **YAML 1.1 booleans** turned `message: n` into `false`; rule YAML is read as
  1.2 now (`work/LESSONS.md`, 2026-10-19).
