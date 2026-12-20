# `archive/` — the one archive, and where each thing went

**There is exactly ONE archive directory, and it is this one, at the repo
root.** Anything archived is moved here, into a directory mirroring where it
came from. This README is the **map**: every archived doc gets a row naming its
**live successor**.

## Archive is not evidence

A doc in here may be *named*. It may never be *cited as backing a live claim*
— nothing guarantees an archived file was not overwritten after it was
retired. Entries are frozen; **relative links inside them are not repaired**.
Rules: [SR-WORK-ARCHIVE](../records/0057_WORK-archive.md).

## Layout — the archive mirrors the live tree

| directory | holds |
|---|---|
| `open/` | closed work items' detail files, byte for byte |
| `records/` | retired records (L1) |
| `compare/` | decided forks whose triggers were ported into a record |
| `proposals/` | implemented or rejected proposals |
| `worklog/` | worklog slices cut at each major release |
| `bootstrap/` | the WORK-SYSTEM.md this repo's work system was set up from |
| `DEPENDENCIES.md` | a retired root file (W-90); see *Root files* |

## `open/`

| file | closed | where the live answer lives now |
|---|---|---|
| [`W-205-python-class-facts.md`](open/W-205-python-class-facts.md) | 2026-12-20 | done — [SR-PY-INFERENCE](../records/0120_python-inference.md) decision 8: the 16 class rows read an imported base with `follow_imports` (`py/project`); `graph-facts-11`; `method-hidden`'s ancestor case is B-087 |
| [`W-204-js-flow-walk.md`](open/W-204-js-flow-walk.md) | 2026-12-19 | done — [SR-CODE-PATH-GRAPH](../records/0121_code-path-graph.md) §As built: `snipe_semantic::js_flow` and `js/no-multiple-promise-resolver-calls`; `js/require-atomic-updates` since 0.5.0 |
| [`W-201-three-part-messages-every-rule.md`](open/W-201-three-part-messages-every-rule.md) | 2026-12-19 | done — every first-party rule, the 1,023 natives included, has the three parts; the plain form is deleted — [SR-LAW-12](../records/0014_LAW-12-every-message-explains-itself.md) consequences, [SR-RULE-FORMAT](../records/0112_rule-format.md) decision 3 |
| [`W-95-publish-vscode-extension.md`](open/W-95-publish-vscode-extension.md) | 2026-12-19 | done — the decider closed it on the evidence: Marketplace and Open VSX at 0.7.0 on all eight platforms; publishing is [`RELEASING.md`](../RELEASING.md) and [SR-EDITOR](../records/0114_editor.md) |
| [`W-203-marketplace-search-research.md`](open/W-203-marketplace-search-research.md) | 2026-12-19 | done — #1 for "snipe lint" on the Marketplace and GitHub at 0.7.0: [proposal](../work/proposals/marketplace-search.md) §7 |
| [`W-142-framework-pack-names.md`](open/W-142-framework-pack-names.md) | 2026-12-18 | done — every pack name is live at 0.6.4 on PyPI and npm (v0.6.0 carried them; CI created each PyPI project, [L6](../records/0008_LAW-6-python-and-node-packages.md) decision 9); the data packages are [W-208](../work/open/W-208-publish-data-packages.md) |
| [`W-189-js-code-path-graph-research.md`](open/W-189-js-code-path-graph-research.md) | 2026-12-18 | ruled — [proposal](../work/proposals/js-code-path-graph.md); [SR-CODE-PATH-GRAPH](../records/0121_code-path-graph.md) accepted; built by W-204 |
| [`W-177-python-type-checker-research.md`](open/W-177-python-type-checker-research.md) | 2026-12-18 | ruled — [proposal](../work/proposals/python-type-checker.md), [compare](../work/compare/python-type-checker.compare.md); [SR-PY-INFERENCE](../records/0120_python-inference.md) decision 8; built by W-205 |
| [`W-167-graph-architecture-design.md`](open/W-167-graph-architecture-design.md) | 2026-12-18 | ruled — [proposal](../work/proposals/graph-architecture.md); built by W-206, W-207; design (c) BACKLOG B-086 |
| [`W-200-three-part-messages-engine.md`](open/W-200-three-part-messages-engine.md) | 2026-12-16 | done — [SR-LAW-12](../records/0014_LAW-12-every-message-explains-itself.md) decisions 1 and 5–9 are built: three-part messages in the schema, every output and the editor, `snipe test`, and the engine's own errors; the rule messages still on the plain string are [W-201](../work/open/W-201-three-part-messages-every-rule.md) |
| [`W-172-l8-budgets-over-on-main.md`](open/W-172-l8-budgets-over-on-main.md) | 2026-11-28 | done — [SR-LAW-8](../records/0010_LAW-8-performance-budgets.md) decision 5a; the budgets in [`perf/budgets.toml`](../perf/budgets.toml) hold on CI's reference runner (`check_cold_10k` 9,197 ms p95 of 13,118; `lsp_after_edit` 4.0 ms of 5) |
| [`W-169-rules-lint-segfault.md`](open/W-169-rules-lint-segfault.md) | 2026-11-28 | done — the musl `strncmp` over-read is fixed in `snipe-lang`; 32 of 32 `ci` runs since 11-08 that ran the build legs have all eight green |
| [`W-192-defaults-on-and-off.md`](open/W-192-defaults-on-and-off.md) | 2026-11-24 | done — the page of defaults [`docs/rules/defaults.md`](../docs/rules/defaults.md), `py/strict`, `py/pylint`, `py/pydocstyle`, and the 23 Oxlint correctness ports in `js/recommended`, `react/recommended`, `ts/recommended` at `error` (ruled 2026-11-24; each stays `preview`, [SR-RULE-PACKS](../records/0101_rule-packs.md) decision 9) |
| [`W-143-vue-svelte-astro-graphql.md`](open/W-143-vue-svelte-astro-graphql.md) | 2026-11-24 | not built — moved to the backlog by the decider as [B-085](../work/BACKLOG.md); no grammar ratified, L3 and L7 unchanged |
| [`W-199-biome-project-rows.md`](open/W-199-biome-project-rows.md) | 2026-11-24 | done — `js/no-private-imports`, `js/no-undeclared-classes` in [`packs/js/rules/js/`](../packs/js/rules/js/), `css/no-unused-classes`, `css/no-undeclared-custom-properties` in [`packs/css/rules/css/`](../packs/css/rules/css/); the queries `sheets:` and `import: { visibility: restricted }` are in [SR-MODULE-GRAPH](../records/0122_module-graph.md) decision 8a (`crates/snipe-graph/src/sheets.rs`) |
| [`W-198-session-cleanup.md`](open/W-198-session-cleanup.md) | 2026-11-24 | closed on the decider's ruling ("do the cleanup of worktrees which aren't needed") — the eight worktrees it listed no longer exist on disk or in git, `snipe-w139-held` and `.claude/worktrees/*` were deleted; rule: [SR-WORK-CLEANUP](../records/0062_WORK-cleanup.md) |
| [`W-181-moved-typing-names.md`](open/W-181-moved-typing-names.md) | 2026-11-19 | done — `py/deprecated-import` and the table `python/moved-names` ([SR-RULE-PACKS](../records/0101_rule-packs.md) decision 21; [L11](../records/0013_LAW-11-dependencies.md) D-57) |
| [`W-195-js-tail.md`](open/W-195-js-tail.md) | 2026-11-19 | done — `js/comment-type`, `node/process-exit-as-throw` and six second fixes; [SR-RULE-PACKS](../records/0101_rule-packs.md) decision 18, slice 43 |
| [`W-186-import-private-name.md`](open/W-186-import-private-name.md) | 2026-11-19 | done — `py/import-private-name` in [`packs/python/rules/py/`](../packs/python/rules/py/); the query `python: { imports: private }` in [SR-MODULE-GRAPH](../records/0122_module-graph.md) |
| [`W-190-using-declarations.md`](open/W-190-using-declarations.md) | 2026-11-19 | done for JavaScript — `js/no-using-resource-escape`, `js/prefer-dispose` in [`packs/js/rules/js/`](../packs/js/rules/js/) (`crates/snipe-native/src/js_using.rs`); the TypeScript gap is named in [SR-RULE-PACKS](../records/0101_rule-packs.md) decision 18, slice 41 |
| [`W-187-stdlib-deprecations.md`](open/W-187-stdlib-deprecations.md) | 2026-11-19 | done — the data package [`data-packages/python-deprecations/`](../data-packages/python-deprecations/) ([SR-LAW-6](../records/0008_LAW-6-python-and-node-packages.md) decision 15); five rules in [`packs/python/rules/py/`](../packs/python/rules/py/) (`crates/snipe-native/src/py_deprecated.rs`) |
| [`W-185-python-project-graph.md`](open/W-185-python-project-graph.md) | 2026-11-19 | done — [SR-MODULE-GRAPH](../records/0122_module-graph.md) decision 12; `crates/snipe-graph/src/pynames.rs`; `py/project` in [`packs/python/presets/py/`](../packs/python/presets/py/) |
| [`W-178-config-keys-frontmatter-examples.md`](open/W-178-config-keys-frontmatter-examples.md) | 2026-11-19 | done — `data/key-name-casing`, `md/require-frontmatter-fields`, `js/jsdoc-check-examples`; [SR-LINTER](../records/0106_linter.md) decision 3 (`[lint] jsdoc_examples`); [SR-RULE-PACKS](../records/0101_rule-packs.md) decision 18, slice 39 |
| [`W-176-options-only-rules.md`](open/W-176-options-only-rules.md) | 2026-11-19 | done — [SR-RULE-FORMAT](../records/0112_rule-format.md) decision 2e; 18 rules in `crates/snipe-native/src/options_only/`, class `options-only` in `work/proposals/rule-parity/*.csv` |
| [`W-183-target-gated-findings.md`](open/W-183-target-gated-findings.md) | 2026-11-15 | done — SR-RULE-FORMAT decision 2d (`finding_target:`); six rules in [`packs/python/rules/py/`](../packs/python/rules/py/) (`crates/snipe-native/src/py_ruff_target.rs`) |
| [`W-191-graph-records.md`](open/W-191-graph-records.md) | 2026-11-16 | done — [SR-PROJECT-GRAPH](../records/0103_project-graph.md) is the overview; the graphs are [SR-MODULE-GRAPH](../records/0122_module-graph.md), [SR-SEMANTIC-MODEL](../records/0123_semantic-model.md), [SR-PY-FLOW](../records/0124_python-flow.md) and [SR-CODE-PATH-GRAPH](../records/0121_code-path-graph.md) |
| [`W-196-biome-tail.md`](open/W-196-biome-tail.md) | 2026-11-18 | done — 41 rules built, 13 linked and 44 classed; the rows are in [`packs/`](../packs/) and `work/proposals/rule-parity/biome.csv`; the four project-wide rows continue in [W-199](../work/open/W-199-biome-project-rows.md) |
| [`W-184-file-mode-bits.md`](open/W-184-file-mode-bits.md) | 2026-11-15 | done — `FileContext::is_executable` and `py/shebang-not-executable`, `py/shebang-missing-executable-file` in [`packs/python/rules/py/`](../packs/python/rules/py/) (`crates/snipe-native/src/py_exec.rs`); [SR-ARCHITECTURE](../records/0108_architecture.md) decision 15b |
| [`W-180-imperative-mood-verbs.md`](open/W-180-imperative-mood-verbs.md) | 2026-11-18 | done — [SR-RULE-PACKS](../records/0101_rule-packs.md) decision 20, [L11](../records/0013_LAW-11-dependencies.md) D-56; `packs/python/data/python/imperatives.json`, `crates/snipe-native/src/py_imperative.rs` |
| [`W-179-formatter-docstring-shebang-rows.md`](open/W-179-formatter-docstring-shebang-rows.md) | 2026-11-17 | done — [SR-FORMATTER](../records/0105_formatter.md) decision 10; the rows are `layout` in `work/proposals/rule-parity/ruff.csv` and `pylint.csv`; `crates/snipe-format/src/python_layout.rs` |
| [`W-182-unicode-confusables.md`](open/W-182-unicode-confusables.md) | 2026-11-17 | done — [L6](../records/0008_LAW-6-python-and-node-packages.md) decision 15 and [L11](../records/0013_LAW-11-dependencies.md) D-54 (`data-confusables`, from Unicode's `confusables.txt`); [SR-RULE-PACKS](../records/0101_rule-packs.md) decision 18: `py/ambiguous-unicode-character-{string,docstring,comment}` in [`packs/python/rules/py/`](../packs/python/rules/py/) |
| [`W-193-ruff-tail.md`](open/W-193-ruff-tail.md) | 2026-11-15 | done 2026-11-09 in W-139 slice 37 — `py/quoted-type-alias`, `py/split-static-string` in [`packs/python/rules/py/`](../packs/python/rules/py/) |
| [`W-194-pylint-tail.md`](open/W-194-pylint-tail.md) | 2026-11-15 | done 2026-11-09 in W-139 slice 37 — Pylint's docparams rows in [`packs/python/rules/py/`](../packs/python/rules/py/) (`crates/snipe-native/src/py_pylint_doc.rs`) |
| [`W-174-python-inference.md`](open/W-174-python-inference.md) | 2026-11-15 | done — [SR-PY-INFERENCE](../records/0120_python-inference.md): 37 of 38 rows built as `preview` rules, `boolean-datetime` ruled not-applicable; the cross-file question is [W-177](../work/open/W-177-python-type-checker-research.md) and [W-185](../work/open/W-185-python-project-graph.md) |
| [`W-197-session-cleanup.md`](open/W-197-session-cleanup.md) | 2026-11-15 | done — nothing live: the three worktrees and `lm/` branches are gone ([SR-WORK-CLEANUP](../records/0062_WORK-cleanup.md) decision 11); the outcome is in [`work/IMPLEMENTATION.md`](../work/IMPLEMENTATION.md) |
| [`W-139-rule-parity-build.md`](open/W-139-rule-parity-build.md) | 2026-11-09 | closed on the decider's ruling — built rules kept (2,319 of 2,590 port rows carried); every row left is in [W-176](../work/open/W-176-options-only-rules.md), W-178–W-196 in [`work/OPEN-WORK.md`](../work/OPEN-WORK.md), B-081–B-084 in [`work/BACKLOG.md`](../work/BACKLOG.md), or classed in [the proposal](../work/proposals/rule-parity.md) §14 |
| [`W-175-js-module-graph-rules.md`](open/W-175-js-module-graph-rules.md) | 2026-11-08 | done — [SR-PROJECT-GRAPH](../records/0103_project-graph.md) decision 6 (the queries on what another module exports), [L6](../records/0008_LAW-6-python-and-node-packages.md) decision 15 and [L11](../records/0013_LAW-11-dependencies.md) D-53 (`data-polyfills`): ten js rules from eslint-plugin-import, import-x and unicorn built; the `corpus.toml` counts wait for W-169's js refresh |
| [`W-162-fix-capabilities-build.md`](open/W-162-fix-capabilities-build.md) | 2026-11-08 | done — [SR-MULTI-FILE-FIXES](../records/0119_multi-file-fixes.md) and [SR-RULE-FORMAT](../records/0112_rule-format.md) 3a–3c: the fix capabilities built; the 36 cross-file rules moved (29 up, 7 `manual`); the 6 type-information rules wait on W-105 |
| [`W-156-fix-ladder.md`](open/W-156-fix-ladder.md) | 2026-11-07 | done — [SR-LAW-4](../records/0006_LAW-4-every-rule-has-a-fix.md): the ladder in the engine and every rule on its rung; 77 wait on a capability (W-162 42, W-105 1) |
| [`W-171-session-cleanup.md`](open/W-171-session-cleanup.md) | 2026-11-07 | done — [SR-WORK-CLEANUP](../records/0062_WORK-cleanup.md): the six kept worktrees of 11-05 landed and removed |
| [`W-168-graph-scale-measurement.md`](open/W-168-graph-scale-measurement.md) | 2026-11-07 | done — [`experiments/graph-scale/RESULTS.md`](../experiments/graph-scale/RESULTS.md), [SR-CLI-MCP](../records/0115_cli-and-mcp.md) decisions 2 and 10, [SR-PROJECT-GRAPH](../records/0103_project-graph.md) decision 5; ruled no budget yet — the follow-up is [W-167](../work/open/W-167-graph-architecture-design.md) step 6 |
| [`W-141-formatter-parity.md`](open/W-141-formatter-parity.md) | 2026-11-05 | done — [SR-FORMATTER](../records/0105_formatter.md) decision 2 (Oxc for CSS, SCSS, YAML, Markdown; [L11](../records/0013_LAW-11-dependencies.md) D-52) and Consequences (the corpus, and every difference left named per engine); W-148 step 4 is [W-139](../work/open/W-139-rule-parity-build.md)'s DoD 2d |
| [`W-166-save-behaviour-and-targets-build.md`](open/W-166-save-behaviour-and-targets-build.md) | 2026-11-05 | done — [SR-CONFIG](../records/0110_config.md) decisions 11e–11f, [SR-RULE-FORMAT](../records/0112_rule-format.md) decisions 2b–2c, [L6](../records/0008_LAW-6-python-and-node-packages.md) decision 15 (`data-packages/browsers/`, `data-browsers.yml`); left in B-080 |
| [`W-163-save-behaviour-and-targets.md`](open/W-163-save-behaviour-and-targets.md) | 2026-11-05 | ruled — [SR-LAW-4](../records/0006_LAW-4-every-rule-has-a-fix.md) decision 12, [SR-CONFIG](../records/0110_config.md) decisions 11e–11f, [SR-RULE-FORMAT](../records/0112_rule-format.md) decisions 2b–2c (not built); the proposal [`save-behaviour-and-targets.md`](../work/proposals/save-behaviour-and-targets.md); the build is [W-166](open/W-166-save-behaviour-and-targets-build.md) |
| [`W-145-tailwind-pack-and-class-sorting.md`](open/W-145-tailwind-pack-and-class-sorting.md) | 2026-11-05 | done — [SR-RULE-PACKS](../records/0101_rule-packs.md) decision 19 (providers, `[providers]`, the `tailwind` pack), [SR-FORMATTER](../records/0105_formatter.md) decision 9 (class sorting, `[format.tailwind]`, parity 100 % of 2,479 files), [SR-ARCHITECTURE](../records/0108_architecture.md) decision 28a, [SR-PACKAGES](../records/0107_packages.md) decision 3c, [L6](../records/0008_LAW-6-python-and-node-packages.md) decision 14, [L11](../records/0013_LAW-11-dependencies.md) D-50, D-51; the names in [W-142](../work/open/W-142-framework-pack-names.md) |
| [`W-155-pack-lookup.md`](open/W-155-pack-lookup.md) | 2026-10-31 | done — [SR-PACK-LOOKUP](../records/0118_pack-lookup.md) (`crates/snipe-rules/src/search.rs`; `[packs]` in `crates/snipe-config/src/packs.rs`); the playground check after a release is B-069 |
| [`W-152-ball-matches-the-text.md`](open/W-152-ball-matches-the-text.md) | 2026-10-30 | done — [SR-WORK-OPEN-QUEUE](../records/0051_WORK-open-queue.md) rule 21a, checked by `scripts/check-work-system.py` |
| [`W-150-publish-dev-server-plugins.md`](open/W-150-publish-dev-server-plugins.md) | 2026-10-30 | merged into [W-151](../work/open/W-151-release-0-4-1.md) §*Merged in: W-150* (Arpit: *"go ahead, merge them."*) |
| [`W-134-deps-pypi-pending-publishers.md`](open/W-134-deps-pypi-pending-publishers.md) | 2026-10-30 | merged into [W-151](../work/open/W-151-release-0-4-1.md) §*Merged in: W-134* (Arpit: *"go ahead, merge them."*) |
| [`W-135-deps-npm-first-publish.md`](open/W-135-deps-npm-first-publish.md) | 2026-10-30 | merged into [W-151](../work/open/W-151-release-0-4-1.md) §*Merged in: W-135* (Arpit: *"go ahead, merge them."*) |
| [`W-147-testing-nextjs-npm-first-publish.md`](open/W-147-testing-nextjs-npm-first-publish.md) | 2026-10-30 | merged into [W-142](../work/open/W-142-framework-pack-names.md) §*Merged in: W-147* (Arpit: *"go ahead, merge them."*) |
| [`W-117-open-vsx-setup.md`](open/W-117-open-vsx-setup.md) | 2026-10-30 | merged into [W-95](../work/open/W-95-publish-vscode-extension.md) §*Merged in: W-117* (Arpit: *"go ahead, merge them."*) |
| [`W-64-snipe-pre-commit-mirror.md`](open/W-64-snipe-pre-commit-mirror.md) | 2026-10-30 | merged into [W-97](../work/open/W-97-github-action.md) §*Merged in: W-64* (Arpit: *"go ahead, merge them."*) |
| [`W-106-typescript-version-watch.md`](open/W-106-typescript-version-watch.md) | 2026-10-30 | merged into [W-105](../work/open/W-105-type-aware-engine.md) §*Merged in: W-106* (Arpit: *"go ahead, merge them."*) |
| [`W-148-oxc-formatters-and-oxlint-rules.md`](open/W-148-oxc-formatters-and-oxlint-rules.md) | 2026-10-30 | merged into [W-141](open/W-141-formatter-parity.md) §*Merged in: W-148* (Arpit: *"go ahead, merge them."*) |
| [`W-132-complexity-and-codeowners.md`](open/W-132-complexity-and-codeowners.md) | 2026-10-30 | done — `cac70ed3`: [SR-RULE-PACKS](../records/0101_rule-packs.md) decisions 15–16 (complexity, nesting, `react/size`, `data/codeowners-coverage`); L8 gap B-067, `react/max-jsx-depth` B-068 |
| [`W-144-rule-parity-round-2.md`](open/W-144-rule-parity-round-2.md) | 2026-10-30 | ruled — round 2's ports in [W-139](../work/open/W-139-rule-parity-build.md); [proposal](../work/proposals/rule-parity.md) §11 |
| [`W-154-release-0-4-3.md`](open/W-154-release-0-4-3.md) | 2026-10-30 | done — v0.4.3 released from CI: every package on every registry (npm 47, PyPI 26, Marketplace 8); `v0` → v0.4.3 |
| [`W-151-release-0-4-1.md`](open/W-151-release-0-4-1.md) | 2026-10-30 | done — v0.4.2 released from CI (npm 47/47, PyPI 25/26, Marketplace 8/8; W-150, W-134, W-135 merged in); `v0` → v0.4.2; the `deps` index's PyPI project comes with the next release |
| [`W-153-session-cleanup.md`](open/W-153-session-cleanup.md) | 2026-10-30 | moot — its one worktree, Cowork's handoff, landed as `4afabc5b`; nothing dropped |
| [`W-149-ci-red-corpus-markers.md`](open/W-149-ci-red-corpus-markers.md) | 2026-10-30 | done — the eleven marker rules' first corpus counts (`30b716a5`); `main` green again, `ci` 41005346138 |
| [`W-157-config-completion.md`](open/W-157-config-completion.md) | 2026-10-31 | done — [SR-EDITOR](../records/0114_editor.md) decision 9 (the server completes and checks snipe's own config), [SR-CONFIG](../records/0110_config.md) decisions 6 and 8 (`#:schema` from `init`) |
| [`W-158-snipeignore-every-rule.md`](open/W-158-snipeignore-every-rule.md) | 2026-11-05 | done — [SR-BASELINE](../records/0104_baseline-and-deprecations.md) decision 12 (`.snipeignore` for every rule), [SR-CONFIG](../records/0110_config.md) decision 11c (`reason` on an `"off"`, `[rules] require_reason`) |
| [`W-170-lsp-config-completion-tests.md`](open/W-170-lsp-config-completion-tests.md) | 2026-11-05 | done — [SR-EDITOR](../records/0114_editor.md) decision 9: config completion recognises the top-level `[rules]` (`rootRules`, W-158) again; `require_reason` completes |
| [`W-161-fix-capabilities-research.md`](open/W-161-fix-capabilities-research.md) | 2026-11-05 | done — six fix-capability designs and the build order in [`work/proposals/fix-capabilities.md`](../work/proposals/fix-capabilities.md); built by [W-162](open/W-162-fix-capabilities-build.md) |
| [`W-164-readme-opening.md`](open/W-164-readme-opening.md) | 2026-11-05 | done — the README and `packaging/README.md` open with the ruled lead and the deterministic, no-AI second line |
| [`W-103-spell-pack.md`](open/W-103-spell-pack.md) | 2026-11-05 | done — the spell pack on npm and PyPI, byte-identical; [SR-SPELL](../records/0116_spell.md) built |
| [`W-165-stale-branches.md`](open/W-165-stale-branches.md) | 2026-11-05 | done — twelve unmerged local branches, ruled keep ([SR-WORK-CLEANUP](../records/0062_WORK-cleanup.md)) |
| [`W-159-session-cleanup.md`](open/W-159-session-cleanup.md) | 2026-11-05 | done — every kept worktree landed with its item and was removed ([SR-WORK-CLEANUP](../records/0062_WORK-cleanup.md)) |
| [`W-160-session-cleanup.md`](open/W-160-session-cleanup.md) | 2026-11-05 | done — W-156's worktrees landed and removed ([SR-WORK-CLEANUP](../records/0062_WORK-cleanup.md)) |
| [`W-97-github-action.md`](open/W-97-github-action.md) | 2026-11-05 | done — the Action's proof, run 42002927893 in [`snipe-action-test`](https://github.com/arpitarya/snipe-action-test) (`@v0`, annotation, SARIF uploaded); the mirror [`snipe-pre-commit`](https://github.com/arpitarya/snipe-pre-commit) at `v0.4.3` with a daily bump; USAGE, RELEASING ([SR-PACKAGES](../records/0107_packages.md) decision 15) |
| [`W-129-deps-hygiene-rules.md`](open/W-129-deps-hygiene-rules.md) | 2026-10-30 | done — [SR-RULE-PACKS](../records/0101_rule-packs.md) decision 15 (`deps/licence`, `deps/lockfile-sync`, `deps/version-drift`, `deps/runtime-agreement`; `[deps.licence]`, `[deps.drift]`, `[deps.runtime]`) |
| [`W-128-deps-pack-and-vulnerabilities.md`](open/W-128-deps-pack-and-vulnerabilities.md) | 2026-10-30 | done — [SR-RULE-PACKS](../records/0101_rule-packs.md) decision 15 (the `deps` pack: `deps/vulnerable`, `deps/incomplete-scan`, `deps/outdated` and `deps/stale-snapshot`; the advisory sources, the merge, known-clean; `[deps]`), [L5](../records/0007_LAW-5-no-model-in-the-engine.md) decision 3, [L6](../records/0008_LAW-6-python-and-node-packages.md) decision 11, [SR-CLI-MCP](../records/0115_cli-and-mcp.md) decisions 1 and 5 (`deps check`, `check_dependency`), [SR-AGENT-SURFACES](../records/0102_agent-surfaces.md) (the hook, `[deps] agent`); the names are W-134 and W-135 |
| [`W-137-editor-findings-look.md`](open/W-137-editor-findings-look.md) | 2026-10-30 | done — [SR-EDITOR](../records/0114_editor.md) decision 8 (one `data` shape, the hover card, inlay hints, the manifest CodeLens and `snipe.applyFixes`; the extension's three views, badges, chips, sidebar, status bar and tab colours); the design of record is [`docs/design/editor/`](../docs/design/editor/README.md) |
| [`W-140-port-rule-on-demand.md`](open/W-140-port-rule-on-demand.md) | 2026-10-30 | done — the skill `snipe-port-rule` and the custom agent `snipe-rule-porter` in the skills package, `ported_from` on the `rules` JSON card, the opt-in share issue (`rule_request.yml`), `scripts/ported-rule-demand.py`, three ports in `fixtures/port-rule/`: [SR-AGENT-SURFACES](../records/0102_agent-surfaces.md) decision 11, [SR-RULE-AUTHORING](../records/0113_rule-authoring.md) decision 2, [SR-RULE-FORMAT](../records/0112_rule-format.md) decision 2, [SR-CLI-MCP](../records/0115_cli-and-mcp.md) decision 3 |
| [`W-130-feature-flag-expiry.md`](open/W-130-feature-flag-expiry.md) | 2026-10-30 | done — [SR-PROJECT-GRAPH](../records/0103_project-graph.md) decision 11 (accessors, six SDK presets, wrappers through the graph, `.snipe/flags.toml` and `snipe-flag` markers, the as-of date), [SR-RULE-PACKS](../records/0101_rule-packs.md) decision 17 (`js`/`py` `flag-expiry` and `flag-marker`, `data/flag-registry`), `[flags]` (SR-CONFIG), `snipe flags accessors` (SR-CLI-MCP) |
| [`W-133-rules-from-review-comments.md`](open/W-133-rules-from-review-comments.md) | 2026-10-30 | done — the skill `snipe-rules-from-reviews` in the skills package, `[reviews]` in `snipe.toml` (validated, read by no engine code): [SR-AGENT-SURFACES](../records/0102_agent-surfaces.md) decision 10, [SR-RULE-AUTHORING](../records/0113_rule-authoring.md) decision 2, [SR-CONFIG](../records/0110_config.md) |
| [`W-131-todo-and-skipped-test-markers.md`](open/W-131-todo-and-skipped-test-markers.md) | 2026-10-30 | done — `[todo]` and `[tests.skip]` (SR-CONFIG decision 11a); `*/todo-marker` in eight languages, `js/no-focused-tests`, `js/skipped-test`, `py/skipped-test`; opt-in `<ns>/markers` presets; dates on the as-of date |
| [`W-136-l3-findings-on-plain-text-config.md`](open/W-136-l3-findings-on-plain-text-config.md) | 2026-10-30 | done — [SR-LAW-3](../records/0005_LAW-3-languages.md) decision 10 (seven plain-text config files carry findings, never lint or format), [SR-ARCHITECTURE](../records/0108_architecture.md) decision 15d (`NativeRule::elsewhere`, the copy), [SR-EDITOR](../records/0114_editor.md) decision 2a; W-128, W-129 and W-132 report their second place through it |
| [`W-146-pr-hygiene.md`](open/W-146-pr-hygiene.md) | 2026-10-31 | done — [SR-CONFIG](../records/0110_config.md) decision 11b (`[commits]`, `[branches]`, `[pr]`, shared through a preset), [SR-ARCHITECTURE](../records/0108_architecture.md) decision 14 (the `git/*` rules), [SR-AGENT-SURFACES](../records/0102_agent-surfaces.md) decision 9 (every agent's `git commit`), [SR-CLI-MCP](../records/0115_cli-and-mcp.md) decision 11 (`commit-msg`); team-pack presets → B-070 |
| [`W-127-release-0-4-0.md`](open/W-127-release-0-4-0.md) | 2026-10-30 | done — v0.4.0 released from d2a87c8: npm, PyPI and the Visual Studio Marketplace (all eight platforms); Open VSX waits on W-117 |
| [`W-125-revert-pypi-new.md`](open/W-125-revert-pypi-new.md) | 2026-10-29 | done — `only=pypi-new` out of `publish.yml`, `main` off the `pypi` environment, L6 decision 9, SR-PACKAGES, RELEASING.md back to *a release uploads only existing projects* |
| [`W-124-session-cleanup.md`](open/W-124-session-cleanup.md) | 2026-10-29 | done — dropped on the decider's ruling (*"execute the cleanup of all the working trees"*); the one unlanded ruling on `lm/W-119-loop` carried to [W-125](open/W-125-revert-pypi-new.md); [SR-WORK-CLEANUP](../records/0062_WORK-cleanup.md) |
| [`W-123-session-cleanup.md`](open/W-123-session-cleanup.md) | 2026-10-29 | done — dropped on the decider's ruling (*"execute the cleanup of all the working trees"*); the one unlanded ruling on `lm/W-119-loop` carried to [W-125](open/W-125-revert-pypi-new.md); [SR-WORK-CLEANUP](../records/0062_WORK-cleanup.md) |
| [`W-122-session-cleanup.md`](open/W-122-session-cleanup.md) | 2026-10-29 | done — dropped on the decider's ruling (*"execute the cleanup of all the working trees"*); the one unlanded ruling on `lm/W-119-loop` carried to [W-125](open/W-125-revert-pypi-new.md); [SR-WORK-CLEANUP](../records/0062_WORK-cleanup.md) |
| [`W-121-session-cleanup.md`](open/W-121-session-cleanup.md) | 2026-10-29 | done — dropped on the decider's ruling (*"execute the cleanup of all the working trees"*); the one unlanded ruling on `lm/W-119-loop` carried to [W-125](open/W-125-revert-pypi-new.md); [SR-WORK-CLEANUP](../records/0062_WORK-cleanup.md) |
| [`W-120-session-cleanup.md`](open/W-120-session-cleanup.md) | 2026-10-29 | done — dropped on the decider's ruling (*"execute the cleanup of all the working trees"*); the one unlanded ruling on `lm/W-119-loop` carried to [W-125](open/W-125-revert-pypi-new.md); [SR-WORK-CLEANUP](../records/0062_WORK-cleanup.md) |
| [`W-119-pypi-through-pending-publishers.md`](open/W-119-pypi-through-pending-publishers.md) | 2026-10-29 | done — every snipe name on PyPI (24) and npm (45), trusted; `publish.yml`'s `only=pypi-new` was ruled temporary — its revert is [W-125](open/W-125-revert-pypi-new.md) |
| [`W-115-spell-pack-first-publish.md`](open/W-115-spell-pack-first-publish.md) | 2026-10-29 | merged into [W-119](../work/open/W-119-pypi-through-pending-publishers.md) — PyPI projects created by CI through pending publishers |
| [`W-89-pypi-day-4.md`](open/W-89-pypi-day-4.md) | 2026-10-29 | merged into [W-119](../work/open/W-119-pypi-through-pending-publishers.md) — PyPI projects created by CI through pending publishers |
| [`W-88-pypi-day-3.md`](open/W-88-pypi-day-3.md) | 2026-10-29 | merged into [W-119](../work/open/W-119-pypi-through-pending-publishers.md) — PyPI projects created by CI through pending publishers |
| [`W-116-release-0-3-0.md`](open/W-116-release-0-3-0.md) | 2026-10-29 | done — v0.3.0 on npm and PyPI; the extension's listing → [W-95](../work/open/W-95-publish-vscode-extension.md) |
| [`W-87-pypi-day-2.md`](open/W-87-pypi-day-2.md) | 2026-10-29 | done — `snipe` and three Fux index projects on PyPI, trusted |
| [`W-86-pypi-day-1.md`](open/W-86-pypi-day-1.md) | 2026-10-29 | done — six packs and `snipe` on PyPI, trusted; the user check is [W-38](../work/open/W-38-pypi-0-2-0-by-hand.md) |
| [`W-38-pypi-0-2-0-by-hand.md`](open/W-38-pypi-0-2-0-by-hand.md) | 2026-10-29 | done — PyPI `snipe` and six packs live, trusted, checked as a user; the eight-platform registry smoke stays a CI job |
| [`W-77-skills-package.md`](open/W-77-skills-package.md) | 2026-10-29 | built (SR-PACKAGES, SR-AGENT-SURFACES); npm live; PyPI `snipelint-skills` → [W-88](../work/open/W-88-pypi-day-3.md) |
| [`W-34-fux-index-packages.md`](open/W-34-fux-index-packages.md) | 2026-10-29 | built (L6 decision 12, SR-PACKAGES decision 14); npm live; PyPI uploads → [W-87](../work/open/W-87-pypi-day-2.md), [W-88](../work/open/W-88-pypi-day-3.md), [W-89](../work/open/W-89-pypi-day-4.md); `publish.yml` for them → B-063 |
| [`W-114-session-cleanup.md`](open/W-114-session-cleanup.md) | 2026-10-29 | done — the five worktrees of session 2df06f6d dropped on the decider's ruling; [SR-WORK-CLEANUP](../records/0062_WORK-cleanup.md) |
| [`W-111-two-unmerged-worktrees.md`](open/W-111-two-unmerged-worktrees.md) | 2026-10-29 | merged into [W-114](../work/open/W-114-session-cleanup.md) — the keep-or-drop ruling for all five worktrees of session 2df06f6d |
| [`W-110-session-2df06f6d-cleanup.md`](open/W-110-session-2df06f6d-cleanup.md) | 2026-10-28 | [SR-WORK-CLEANUP](../records/0062_WORK-cleanup.md); `.claude/hooks/worktree-cleanup.py` |
| [`W-109-bitbucket-pipelines.md`](open/W-109-bitbucket-pipelines.md) | 2026-10-28 | `--format bitbucket` in [SR-CLI-MCP](../records/0115_cli-and-mcp.md) decisions 4 and 12b; no pipe, no generated step in [SR-PACKAGES](../records/0107_packages.md) decision 15a; the step in USAGE §Bitbucket Pipelines; the live proof BACKLOG B-061 |
| [`W-62-scss-support.md`](open/W-62-scss-support.md) | 2026-10-28 | L3 and L7 (SCSS as a CSS dialect); [SR-ARCHITECTURE](../records/0108_architecture.md) decisions 3 and 15b (both grammar forks; the CSS rules on the trees); `crates/snipe-native/src/css_tree.rs`; [`packs/scss/`](../packs/scss/README.md); BACKLOG B-056–B-060 |
| [`W-113-project-icon.md`](open/W-113-project-icon.md) | 2026-10-28 | the icon files and their README in `docs/brand/` |
| [`W-112-spell-words-file-and-learn.md`](open/W-112-spell-words-file-and-learn.md) | 2026-10-28 | [SR-SPELL](../records/0116_spell.md) decisions 1 and 7; [SR-CLI-MCP](../records/0115_cli-and-mcp.md) decision 1 (`init --no-spell`, `spell learn`); [SR-CONFIG](../records/0110_config.md) (`[spell] words_file`) |
| [`W-108-oxlint-live-capture.md`](open/W-108-oxlint-live-capture.md) | 2026-10-28 | the capture in `crates/snipe-adapters/tests/fixtures/oxlint-type-aware/stdout.json`; which label is the span in [SR-LINTER](../records/0106_linter.md) decision 2 |
| [`W-104-type-aware-records.md`](open/W-104-type-aware-records.md) | 2026-10-28 | [SR-TYPES](../records/0117_types.md); L3 decision 9, L5, L6 decision 3, L8 decisions 1 and 8; D-45 in [SR-LAW-11](../records/0013_LAW-11-dependencies.md) §3; the build W-105 |
| [`W-93-hook-pre-and-brief.md`](open/W-93-hook-pre-and-brief.md) | 2026-10-28 | `hook --pre` and `brief --for` in [SR-AGENT-SURFACES](../records/0102_agent-surfaces.md) decision 9 and [SR-CLI-MCP](../records/0115_cli-and-mcp.md) decision 14; `hook_pre` (unset) in [SR-LAW-8](../records/0010_LAW-8-performance-budgets.md) and `perf/budgets.toml` |
| [`W-100-rule-promotion.md`](open/W-100-rule-promotion.md) | 2026-10-28 | the promotion criterion in [SR-RULE-AUTHORING](../records/0113_rule-authoring.md) decision 6a; `scripts/corpus.py promote`; `scripts/corpus.json` `promotion.promoted`; the README FAQ |
| [`W-99-side-by-side-bench.md`](open/W-99-side-by-side-bench.md) | 2026-10-28 | context rows in [SR-LAW-8](../records/0010_LAW-8-performance-budgets.md) §Measurements; the harness in [SR-CLI-MCP](../records/0115_cli-and-mcp.md) decision 10; README FAQ *Is it faster than ESLint and Prettier?* |
| [`W-107-oxlint-type-aware-gap.md`](open/W-107-oxlint-type-aware-gap.md) | 2026-10-27 | oxlint type-aware in [SR-LINTER](../records/0106_linter.md) decision 2; not caching it in [SR-ARCHITECTURE](../records/0108_architecture.md) decision 19; USAGE *Type rules today* |
| [`W-94-snipe-migrate.md`](open/W-94-snipe-migrate.md) | 2026-10-27 | `snipe migrate` in [SR-CLI-MCP](../records/0115_cli-and-mcp.md) decision 15; `[lint] ignore_aliases` in [SR-LINTER](../records/0106_linter.md) decision 6; USAGE *Coming from another tool* |
| [`W-101-type-aware-ts-research.md`](open/W-101-type-aware-ts-research.md) | 2026-10-27 | [proposal](../work/proposals/type-aware-rules.md); the build W-104–W-107 |
| [`W-35-before-while-after-positioning.md`](open/W-35-before-while-after-positioning.md) | 2026-10-27 | the README's *One set of rules, four moments*; `hook --pre` and `brief` in [SR-AGENT-SURFACES](../records/0102_agent-surfaces.md) decision 9 and [SR-CLI-MCP](../records/0115_cli-and-mcp.md) decision 14 |
| [`W-91-fux-auto-bump.md`](open/W-91-fux-auto-bump.md) | 2026-10-27 | [`.github/workflows/fux-bump.yml`](../.github/workflows/fux-bump.yml), `scripts/fux-index.py latest`/`bump`; [SR-PACKAGES](../records/0107_packages.md) decision 14 |
| [`W-98-llms-txt.md`](open/W-98-llms-txt.md) | 2026-10-27 | [`llms.txt`](../llms.txt), [`docs/rules/llms-full.txt`](../docs/rules/llms-full.txt), [`docs/rules/rules.json`](../docs/rules/rules.json), generated by [`scripts/rule-docs.py`](../scripts/rule-docs.py); [SR-WORK-REGISTRY](../records/0060_WORK-registry.md) §3 |
| [`W-90-l11-holds-the-dependency-list.md`](open/W-90-l11-holds-the-dependency-list.md) | 2026-10-27 | [SR-LAW-11](../records/0013_LAW-11-dependencies.md) — L11 "dependencies", its §3 the list and the ledger; `crates/snipe-cli/tests/dependencies.rs` |
| [`W-85-npm-first-publish.md`](open/W-85-npm-first-publish.md) | 2026-10-27 | [`RELEASING.md`](../RELEASING.md) §One time, by hand and §Every release step 0; [`scripts/npm-trust.sh`](../scripts/npm-trust.sh) |
| [`W-96-agent-format-autodetect.md`](open/W-96-agent-format-autodetect.md) | 2026-10-27 | [SR-CLI-MCP](../records/0115_cli-and-mcp.md) decision 4a |
| [`W-36-position-against-eslint-and-biome.md`](open/W-36-position-against-eslint-and-biome.md) | 2026-10-27 | [proposal](../work/proposals/linter-for-ai-positioning.md); gaps W-94–W-100, W-101, W-102; the README |
| [`W-05-write-time-guidance.md`](open/W-05-write-time-guidance.md) | 2026-10-27 | [proposal](../work/proposals/write-time-guidance.md); the build [W-93](../work/open/W-93-hook-pre-and-brief.md) |
| [`W-44-watch-mode.md`](open/W-44-watch-mode.md) | 2026-10-27 | `snipe check --watch` / `fix --watch`: [SR-ARCHITECTURE](../records/0108_architecture.md) decisions 22 and 22a, [SR-CLI-MCP](../records/0115_cli-and-mcp.md), `crates/snipe-engine/src/watch.rs`, the smoke's watch step |
| [`W-71-tests-for-new-code.md`](open/W-71-tests-for-new-code.md) | 2026-10-27 | `graph/untested-function`, `graph/function-coverage`, `.snipeignore` and `snipe:tests` — their rule pages in [`packs/`](../packs) and USAGE "tests for new code"; `snipe debug changed-functions` |
| [`W-70-dev-server-example-apps.md`](open/W-70-dev-server-example-apps.md) | 2026-10-27 | [`examples/dev-servers/`](../examples/dev-servers) and CI's `dev-servers` job; [SR-PACKAGES](../records/0107_packages.md) decision 3a |
| [`W-84-ci-green-on-main.md`](open/W-84-ci-green-on-main.md) | 2026-10-27 | CI's `ci.yml` on `main` (run 40437239647, all green); the guard's baseline in [`records/RULE-SINCE`](../records/RULE-SINCE) |
| [`W-51-scheduled-autofix-pr.md`](open/W-51-scheduled-autofix-pr.md) | 2026-10-27 (parked) | [`work/BACKLOG.md`](../work/BACKLOG.md) B-053; the workflow `snipe init --ci github --autofix` writes, [SR-CLI-MCP](../records/0115_cli-and-mcp.md) |
| [`W-45-ci-report-formats.md`](open/W-45-ci-report-formats.md) | 2026-10-27 | [SR-CLI-MCP](../records/0115_cli-and-mcp.md) decision 4 (`--format github`, `gitlab`, `junit`, `checkstyle`); USAGE's CI snippets |
| [`W-81-commit-main-checkout.md`](open/W-81-commit-main-checkout.md) | 2026-10-27 | the commit itself; the pages are [`docs/rules/`](../docs/rules/README.md), made by `scripts/rule-docs.py` |
| [`W-58-size-limits.md`](open/W-58-size-limits.md) | 2026-10-27 | the six rule pages in [`packs/js/rules/js/`](../packs/js/rules/js) and [`packs/python/rules/py/`](../packs/python/rules/py) (`max-lines`, `max-lines-per-function`, `max-params`), `crates/snipe-native/src/size.rs`, [SR-RULE-PACKS](../records/0101_rule-packs.md) (the `size` presets) |
| [`W-73-configurable-approved-calls.md`](open/W-73-configurable-approved-calls.md) | 2026-10-27 | [SR-RULE-FORMAT](../records/0112_rule-format.md) decisions 2, 3a (`calls:`, `function_calls:`) and 3b; the rule pages of the `sanitizers` and `validators` rules, `js/use-instead`, `py/use-instead` |
| [`W-80-session-cleanup.md`](open/W-80-session-cleanup.md) | 2026-10-27 | the W-77 worktree is W-77's live change ([`work/open/`](../work/open/W-77-skills-package.md)) |
| [`W-79-session-cleanup.md`](open/W-79-session-cleanup.md) | 2026-10-27 | branch `keep/W-73-fux-index-2026-10-27` (`e5af708`; was `lm/W-73`, renamed 2026-10-27 so `lockmaster start W-73` could run), the regenerated index kept |
| [`W-74-editor-logs.md`](open/W-74-editor-logs.md) | 2026-10-27 | [SR-EDITOR](../records/0114_editor.md) decision 7; `packaging/vscode/README.md` *Troubleshooting* |
| [`W-78-commit-main-checkout.md`](open/W-78-commit-main-checkout.md) | 2026-10-27 | the commit itself; W-77 lives in [`work/open/`](../work/open/W-77-skills-package.md) |
| [`W-76-commit-main-and-clean-worktrees.md`](open/W-76-commit-main-and-clean-worktrees.md) | 2026-10-27 | the commit itself and the worklog entry |
| [`W-75-commit-main-checkout.md`](open/W-75-commit-main-checkout.md) | 2026-10-27 | the commit itself; the Fux setup is `fux.toml`, `.fux/` and [`AGENTS.md`](../AGENTS.md) |
| [`W-49-dev-server-plugins.md`](open/W-49-dev-server-plugins.md) | 2026-10-26 | [`packaging/npm/`](../packaging/npm) (`dev-core`, `vite-plugin`, `webpack-plugin`, `next`), [SR-PACKAGES](../records/0107_packages.md) decision 3a, [`plugins.test.js`](../packaging/npm/dev-core/test/plugins.test.js); the real-host example apps are [W-70](open/W-70-dev-server-example-apps.md) (closed 2026-10-27) |
| [`W-61-max-lines-html-css.md`](open/W-61-max-lines-html-css.md) | 2026-10-26 | [`size_lines.rs`](../crates/snipe-native/src/size_lines.rs), [SR-RULE-PACKS](../records/0101_rule-packs.md) (`size` presets) and [`tests/size_limits.rs`](../crates/snipe-cli/tests/size_limits.rs) |
| [`W-63-css-modules.md`](open/W-63-css-modules.md) | 2026-10-26 | [`packs/css-modules/`](../packs/css-modules/README.md), [SR-PROJECT-GRAPH](../records/0103_project-graph.md) decision 8 and [`tests/css_modules.rs`](../crates/snipe-cli/tests/css_modules.rs) |
| [`W-60-consumer-templates.md`](open/W-60-consumer-templates.md) | 2026-10-26 | [`templates/`](../templates/README.md), [`template.rs`](../crates/snipe-core/src/template.rs) and [SR-LAW-10](../records/0012_LAW-10-consumer-templates.md) |
| [`W-67-replace-three-dependencies.md`](open/W-67-replace-three-dependencies.md) | 2026-10-26 | [`DEPENDENCIES.md`](../DEPENDENCIES.md), `crates/snipe-core/src/similar.rs` and `crates/snipe-cache/src/codec.rs` ([SR-CACHE](../records/0109_cache.md) decision 4) |
| [`W-65-dependency-check.md`](open/W-65-dependency-check.md) | 2026-10-26 | [`crates/snipe-cli/tests/dependencies.rs`](../crates/snipe-cli/tests/dependencies.rs), the ledger in [`DEPENDENCIES.md`](../DEPENDENCIES.md) and [SR-LAW-11](../records/0013_LAW-11-no-dependencies.md) decision 7 |
| [`W-66-ratify-dependencies.md`](open/W-66-ratify-dependencies.md) | 2026-10-26 | [`DEPENDENCIES.md`](../DEPENDENCIES.md) and [SR-LAW-11](../records/0013_LAW-11-no-dependencies.md); the three removals are [W-67](../work/open/W-67-replace-three-dependencies.md) |
| [`W-03-rule-packs.md`](open/W-03-rule-packs.md) | 2026-10-25 | the packs in `packs/` and [SR-RULE-PACKS](../records/0101_rule-packs.md); publishing is [W-37](../work/open/W-37-npm-0-2-0-through-the-pipeline.md) and [W-38](../work/open/W-38-pypi-0-2-0-by-hand.md); the *later* presets are B-048 in [`work/BACKLOG.md`](../work/BACKLOG.md) |
| [`W-04-release-pipeline.md`](open/W-04-release-pipeline.md) | 2026-10-25 | `.github/workflows/`, [`RELEASING.md`](../RELEASING.md) and [SR-PACKAGES](../records/0107_packages.md) decision 11; the first release is W-37 (npm) and W-38 (PyPI) |
| [`W-29-first-npm-publish.md`](open/W-29-first-npm-publish.md) | 2026-10-25 | [`RELEASING.md`](../RELEASING.md) §One time; npm 0.2.0 and the 8-platform install check are [W-37](../work/open/W-37-npm-0-2-0-through-the-pipeline.md) |
| [`W-30-first-pypi-publish.md`](open/W-30-first-pypi-publish.md) | 2026-10-25 | [W-38](../work/open/W-38-pypi-0-2-0-by-hand.md), which absorbed all of it |
| [`W-31-registry-pack-split.md`](open/W-31-registry-pack-split.md) | 2026-10-25 | [SR-LAW-6](../records/0008_LAW-6-python-and-node-packages.md) decision 11 and [SR-RULE-PACKS](../records/0101_rule-packs.md); the 0.2.0 release is [W-37](../work/open/W-37-npm-0-2-0-through-the-pipeline.md) and [W-38](../work/open/W-38-pypi-0-2-0-by-hand.md) |
| [`W-32-redux-and-query-packs.md`](open/W-32-redux-and-query-packs.md) | 2026-10-25 | `packs/tanstack-query/`, `packs/redux-toolkit/` and [SR-RULE-PACKS](../records/0101_rule-packs.md) decision 4; both on npm at 0.2.0 |
| [`W-01-rule-pack-records.md`](open/W-01-rule-pack-records.md) | 2026-10-19 | [SR-RULE-PACKS](../records/0101_rule-packs.md) and [SR-LAW-6](../records/0008_LAW-6-python-and-node-packages.md), the records it rewrote |
| [`W-02-engine-p0.md`](open/W-02-engine-p0.md) | 2026-10-19 | the engine in `crates/`, owned per the register's Ownership table; [SR-ARCHITECTURE](../records/0108_architecture.md) is its design of record; [`work/IMPLEMENTATION.md`](../work/IMPLEMENTATION.md) has what landed |
| [`W-06-consumer-readme.md`](open/W-06-consumer-readme.md) | 2026-10-22 | `README.md`, `CHANGELOG.md`, `CONTRIBUTING.md`, `SECURITY.md`, `CODE_OF_CONDUCT.md` and `.github/ISSUE_TEMPLATE/`, `.github/pull_request_template.md`; [SR-WORK-REGISTRY](../records/0060_WORK-registry.md) §3 |
| [`W-07-formatter.md`](open/W-07-formatter.md) | 2026-10-21 | `crates/snipe-format`; [SR-FORMATTER](../records/0105_formatter.md) §What is built and its parity table; [SR-LAW-7](../records/0009_LAW-7-linter-and-formatter.md) §How L7 is enforced; the rest is W-23 |
| [`W-08-mcp-server.md`](open/W-08-mcp-server.md) | 2026-10-20 | `crates/snipe-mcp`; [SR-CLI-MCP](../records/0115_cli-and-mcp.md) decisions 5–6 |
| [`W-09-lsp-and-extension.md`](open/W-09-lsp-and-extension.md) | 2026-10-21 | `crates/snipe-lsp`, `packaging/vscode`; [SR-EDITOR](../records/0114_editor.md); what it did not build is W-23, W-15, W-04 and B-043–B-044 |
| [`W-17-engine-defects.md`](open/W-17-engine-defects.md) | 2026-10-20 | the fixes and their regression tests in `crates/`; deviations in [SR-ARCHITECTURE](../records/0108_architecture.md) 15a and [SR-RULE-PACKS](../records/0101_rule-packs.md) decision 7 |
| [`W-11-project-graph.md`](open/W-11-project-graph.md) | 2026-10-22 | `crates/snipe-graph`; [SR-PROJECT-GRAPH](../records/0103_project-graph.md), its Consequences holding the measured false-positive rate |
| [`W-10-agent-surfaces.md`](open/W-10-agent-surfaces.md) | 2026-10-22 | `crates/snipe-agents` and `agents/`; [SR-AGENT-SURFACES](../records/0102_agent-surfaces.md) |
| [`W-12-structured-file-rules.md`](open/W-12-structured-file-rules.md) | 2026-10-22 | `crates/snipe-match` (`data`, `target`, `schema`) and `crates/snipe-fix/src/structured.rs`; [SR-RULE-FORMAT](../records/0112_rule-format.md) decision 3e |
| [`W-13-baseline-and-time.md`](open/W-13-baseline-and-time.md) | 2026-10-22 | `crates/snipe-baseline`, `crates/snipe-engine/src/{baseline,git}.rs`, `crates/snipe-graph/src/deprecated.rs`; [SR-BASELINE](../records/0104_baseline-and-deprecations.md) |
| [`W-14-adapters.md`](open/W-14-adapters.md) | 2026-10-22 | `crates/snipe-adapters` and `crates/snipe-engine/src/adapters.rs`; [SR-LINTER](../records/0106_linter.md) decision 2 and [SR-ARCHITECTURE](../records/0108_architecture.md) decision 19 |
| [`W-15-warm-processes.md`](open/W-15-warm-processes.md) | 2026-10-22 | `crates/snipe-cli/src/warm.rs`, `crates/snipe-engine/src/incremental.rs`, the LSP's tree cache; [SR-ARCHITECTURE](../records/0108_architecture.md) decisions 21–24 |
| [`W-16-commands-and-api.md`](open/W-16-commands-and-api.md) | 2026-10-22 | `crates/snipe-cli`, `snipe.schema.json` and the npm/Python API; [SR-CLI-MCP](../records/0115_cli-and-mcp.md), [SR-CONFIG](../records/0110_config.md) and [SR-PACKAGES](../records/0107_packages.md) |
| [`W-23-formatter-rest.md`](open/W-23-formatter-rest.md) | 2026-10-22 | `crates/snipe-format`, `crates/snipe-test`'s layout refusal, `crates/snipe-lsp` range formatting; [SR-FORMATTER](../records/0105_formatter.md) §What is built and decision 3; B-045 |
| [`W-22-record-drift.md`](open/W-22-record-drift.md) | 2026-10-20 | [SR-RULE-PACKS](../records/0101_rule-packs.md), [SR-PACKAGES](../records/0107_packages.md) decision 9, [SR-ARCHITECTURE](../records/0108_architecture.md) decision 1 |
| [`W-21-pack-engine-gaps.md`](open/W-21-pack-engine-gaps.md) | 2026-10-24 | the engine in `crates/snipe-lang` (regions, the tree-sitter-css fork) and `crates/snipe-engine` (file context); [SR-ARCHITECTURE](../records/0108_architecture.md) decisions 3 and 15b; the upstream PR is [B-046](../work/BACKLOG.md), the CSS-tree port [B-047](../work/BACKLOG.md) |
| [`W-28-layout-check-by-tokens.md`](open/W-28-layout-check-by-tokens.md) | 2026-10-24 | `snipe_lang::token_stream` and `snipe-test`'s layout check; [SR-FORMATTER](../records/0105_formatter.md) decision 3, [SR-RULE-AUTHORING](../records/0113_rule-authoring.md) decision 4 |
| [`W-26-public-docs-from-the-tree.md`](open/W-26-public-docs-from-the-tree.md) | 2026-10-24 | `scripts/docs-sync.py` and the README/CHANGELOG regions it keeps; [SR-WORK-REGISTRY](../records/0060_WORK-registry.md) Consequences |
| [`W-25-governance-drift.md`](open/W-25-governance-drift.md) | 2026-10-24 | the work system's checks: `scripts/check-work-system.py` (rules 40, 64; SR-WORK-OWNERSHIP decisions 2, 9); [SR-WORK-OPEN-QUEUE](../records/0051_WORK-open-queue.md), [SR-WORK-OWNERSHIP](../records/0058_WORK-ownership.md) |
| [`W-27-engine-and-packaging-hygiene.md`](open/W-27-engine-and-packaging-hygiene.md) | 2026-10-25 | MSRV 1.97 and the `msrv` job, `snipe_core::process::kill_group`, Windows one-shot asserted by `smoke.sh`, `version.py`, one pack builder; [SR-ARCHITECTURE](../records/0108_architecture.md) decision 21, [SR-PACKAGES](../records/0107_packages.md) |
| [`W-18-release-hardening.md`](open/W-18-release-hardening.md) | 2026-10-25 | `ci.yml`/`publish.yml` hardening, `SHA256SUMS` and attestation, the eight-platform `smoke` job from a staging index, tag-only environments; [SR-PACKAGES](../records/0107_packages.md), `RELEASING.md` |
| [`W-39-ci-and-local-profiles.md`](open/W-39-ci-and-local-profiles.md) | 2026-10-25 | `ci`/`local` profiles picked per surface, per-glob `remap`, `js/no-console`; [SR-CONFIG](../records/0110_config.md) decisions 10–11 |
| [`W-40-dated-exceptions.md`](open/W-40-dated-exceptions.md) | 2026-10-25 | `expires`, `warn_days`, `require_expiry`, `added_by` checked against git, on baselines, deprecations and inline ignores; [SR-BASELINE](../records/0104_baseline-and-deprecations.md) decision 9 |
| [`W-41-react-no-context.md`](open/W-41-react-no-context.md) | 2026-10-25 | `react/no-context` and its baseline recipe (old uses warn, new ones fail); `fixtures/react-no-context`, `tests/react_no_context.rs`; [SR-RULE-PACKS](../records/0101_rule-packs.md) decision 8 |
| [`W-43-react-hooks-rules.md`](open/W-43-react-hooks-rules.md) | 2026-10-25 | ten React hooks rules from eslint-plugin-react-hooks 7 and @eslint-react in `react/recommended` (`react_hooks.rs`); [SR-RULE-PACKS](../records/0101_rule-packs.md) decision 7, [SR-ARCHITECTURE](../records/0108_architecture.md) 15b |
| [`W-42-tanstack-query-hooks-rules.md`](open/W-42-tanstack-query-hooks-rules.md) | 2026-10-25 | six `tanstack-query/*` rules from TanStack Query v5's guides (`tanstack_query.rs`); the pack's corpus; [SR-RULE-PACKS](../records/0101_rule-packs.md) decision 7, [SR-ARCHITECTURE](../records/0108_architecture.md) 15b |
| [`W-37-npm-0-2-0-through-the-pipeline.md`](open/W-37-npm-0-2-0-through-the-pipeline.md) | 2026-10-25 | `publish.yml`'s npm-only run by hand on a `v*` tag; `v0.2.0` on `08b7158`; npm 0.2.0 from CI (run 40207195373); [L6](../records/0008_LAW-6-python-and-node-packages.md) decision 9, [SR-PACKAGES](../records/0107_packages.md) decision 11 |
| [`W-19-performance-budgets.md`](open/W-19-performance-budgets.md) | 2026-10-25 | `snipe bench` (and `--repo`), the reference workload, the `perf` gate, seven L8 budgets set by the ruled method, `fix_one_file` unset by ruling; [SR-LAW-8](../records/0010_LAW-8-performance-budgets.md), [SR-CLI-MCP](../records/0115_cli-and-mcp.md) decision 10 |
| [`W-33-stencil-preset-gaps.md`](open/W-33-stencil-preset-gaps.md) | 2026-10-25 | `stencil/ban-side-effects` and `stencil/enforce-slot-jsdoc` in `crates/snipe-native/src/stencil.rs` and `stencil/recommended`; the pack README's count; [SR-RULE-PACKS](../records/0101_rule-packs.md) decision 7, [SR-ARCHITECTURE](../records/0108_architecture.md) 15b |
| [`W-24-ci-green-on-main.md`](open/W-24-ci-green-on-main.md) | 2026-10-25 | the Windows `bench` build, `RULE-SINCE` at `5e489f4`, verdict-cache keys over every test input, the law gate for real, `perf` only on engine changes, the UTF-8 inbox check, the macOS staging-index stall; [SR-WORK-OWNERSHIP](../records/0058_WORK-ownership.md) decision 7, [SR-PACKAGES](../records/0107_packages.md) decision 11, [SR-LAW-8](../records/0010_LAW-8-performance-budgets.md) decision 7 |
| [`W-20-conformance-tests.md`](open/W-20-conformance-tests.md) | 2026-10-25 | the L5 fence, the L2 licence check, the consumer-layout test, `snipe test --corpus` with the pinned corpus and its `corpus` job, `check-work-system.py`; [SR-RULE-AUTHORING](../records/0113_rule-authoring.md) decision 4 |
| [`W-48-snipe-migrate.md`](open/W-48-snipe-migrate.md) | 2026-10-25 | not built — moved to the backlog by the decider as [B-050](../work/BACKLOG.md); the spec is [SR-AGENT-SURFACES](../records/0102_agent-surfaces.md) §P2 `snipe-migrate` |
| [`W-50-git-hooks.md`](open/W-50-git-hooks.md) | 2026-10-26 | `snipe init --git-hooks` (`crates/snipe-cli/src/git_hooks.rs`, `hooks/*.sh`, `tests/git_hooks.rs`), `.pre-commit-hooks.yaml`; [SR-CLI-MCP](../records/0115_cli-and-mcp.md) decision 11 |
| [`W-46-exceptions-report.md`](open/W-46-exceptions-report.md) | 2026-10-26 | `snipe exceptions` and MCP `list_exceptions` (`crates/snipe-engine/src/exceptions.rs`, `crates/snipe-report/src/exceptions.rs`, `tests/exceptions.rs`); [SR-BASELINE](../records/0104_baseline-and-deprecations.md) decision 11, [SR-CLI-MCP](../records/0115_cli-and-mcp.md) decisions 1 and 5 |
| [`W-47-baseline-burn-down.md`](open/W-47-baseline-burn-down.md) | 2026-10-25 | `snipe baseline history` (`crates/snipe-baseline/src/history.rs`, `tests/baseline_history.rs`); [SR-BASELINE](../records/0104_baseline-and-deprecations.md) decision 10 |
| [`W-52-dependency-latest-versions.md`](open/W-52-dependency-latest-versions.md) | 2026-10-25 | `snipe deps refresh`, `data/outdated-dependency`, `data/stale-deps-snapshot`; [L5](../records/0007_LAW-5-no-model-in-the-engine.md) decision 3, [SR-RULE-PACKS](../records/0101_rule-packs.md) decision 15; refresh in the auto-fix PR is W-51's; the agent hint is B-052, `requirements*.txt` B-051 |
| [`W-53-security-packs-groundwork.md`](open/W-53-security-packs-groundwork.md) | 2026-10-25 | the four security-pack scaffolds, `security:` metadata, `from_source:`, preset `extends`; [L6](../records/0008_LAW-6-python-and-node-packages.md), [SR-RULE-FORMAT](../records/0112_rule-format.md) decisions 2a and 3a; the catalogues are W-54–W-57 |
| [`W-56-security-html-pack.md`](open/W-56-security-html-pack.md) | 2026-10-26 | the 19 `sec-html/*` rules and two presets: [`packs/security-html/`](../packs/security-html/README.md), `crates/snipe-native/src/html_security.rs`; [SR-RULE-PACKS](../records/0101_rule-packs.md) |
| [`W-54-security-js-pack.md`](open/W-54-security-js-pack.md) | 2026-10-26 | `packs/security-js`: 66 rules (55 `recommended`, 11 `strict`), `data/sources/`, the README's not-ported table, corpus counts; [SR-RULE-PACKS](../records/0101_rule-packs.md) decision 3; differences from the catalogue are at the foot of the item |
| [`W-55-security-ts-pack.md`](open/W-55-security-ts-pack.md) | 2026-10-26 | `packs/security-ts`: 16 rules (10 `recommended`, 6 `strict`), syntax-only, extending `security-js`; [SR-RULE-PACKS](../records/0101_rule-packs.md) decision 3 |
| [`W-57-security-python-pack.md`](open/W-57-security-python-pack.md) | 2026-10-26 | `security-python`: 61 `match:` rules (Bandit and Ruff `S` ported, Django, Flask, FastAPI, ML loaders, LLM sinks) with examples, cases, `security:` metadata and a fix each, `data/sources/`, both presets, the README's Bandit table, the pack's corpus; [SR-RULE-PACKS](../records/0101_rule-packs.md), [SR-RULE-FORMAT](../records/0112_rule-format.md) decisions 2a and 3a |

## `backlog/`

A backlog row has no file, so nothing of it is archived but its id: each
deleted `B-nnn` that a document still names gets a row here
([SR-WORK-ARCHIVE](../records/0057_WORK-archive.md) decision 3). B-006, B-007,
B-043, B-044 and B-045 are live in [`work/BACKLOG.md`](../work/BACKLOG.md).

| id | deleted | what absorbed it |
|---|---|---|
| B-001–B-005 | 2026-10-20 | W-20: `scripts/check-work-system.py` — the queue's row rules, `owns:` ↔ the Ownership table, the registry, lost `W-nn` ids, one archive |
| B-008 | 2026-10-20 | W-02 (Cargo) and W-20 (npm, PyPI tools): `crates/snipe-cli/tests/licences.rs` |
| B-009 | 2026-10-20 | W-02: `crates/snipe-cli/tests/laws.rs` `l3_*`; the runtime fence and install matrix are W-18's (`scripts/smoke.sh`) |
| B-010 | 2026-10-19 | W-02: `crates/snipe-cli/tests/laws.rs` `l4_*` |
| B-011 | 2026-10-20 | W-02 (determinism, CLI/library parity: `laws.rs` `l5_*`) and W-20 (`tests/network_fence.rs`) |
| B-012 | 2026-10-20 | W-04 (`scripts/version.py --check`) and W-18 (the install matrix, `scripts/smoke.sh`) |
| B-013 | 2026-10-20 | W-11: the corpus run in SR-PROJECT-GRAPH's Consequences |
| B-014 | 2026-10-20 | W-13: the veto check in SR-BASELINE, `crates/snipe-baseline/src/tests.rs` |
| B-015 | 2026-10-20 | W-07: `scripts/format-parity.py`, the parity table in SR-FORMATTER |
| B-016 | 2026-10-20 | W-19 (`snipe bench`) and the region tests named in SR-LINTER's veto |
| B-017 | 2026-10-20 | W-07: `crates/snipe-cli/tests/laws.rs` `l7_*` |
| B-018 | 2026-10-20 | W-19: `snipe bench`, `perf/budgets.toml`, `ci.yml`'s `perf` job |
| B-019 | 2026-10-20 | W-19: the proposed budgets; setting them is the decider's (the OPEN-WORK inbox) |
| B-020 | 2026-10-20 | W-02 (`crates/snipe-cli/tests/layers.rs`) and W-04 (the names check in `scripts/package.py check`) |
| B-021 | 2026-10-19 | W-02: `crates/snipe-engine/tests/engine.rs` `cold_warm_and_partial_cache_agree` |
| B-022 | 2026-10-20 | W-16: the schema-vs-records test |
| B-023 | 2026-10-20 | W-20: `crates/snipe-cli/tests/consumer_layout.rs` |
| B-024 | 2026-10-20 | W-20: `snipe rules lint`, `crates/snipe-cli/tests/promotion.rs`; the corpus job is still W-20's |
| B-025 | 2026-10-20 | W-08: `crates/snipe-cli/tests/mcp_parity.rs`; the LSP side is W-09's |
| B-026 | 2026-10-20 | W-17 (the panic fixture) and W-15 (stale-socket cleanup) |
| B-027 | 2026-10-20 | W-19: the cold targets measured by `snipe bench` |
| B-028 | 2026-10-20 | W-07 and W-23: `crates/snipe-format` |
| B-029 | 2026-10-20 | W-11: `crates/snipe-graph` |
| B-030 | 2026-10-20 | W-12: `target:` and `assert:` rules, the structured fix primitives |
| B-031 | 2026-10-20 | W-13: `crates/snipe-baseline` |
| B-032 | 2026-10-20 | W-14: `crates/snipe-adapters` |
| B-033 | 2026-10-20 | W-08: `crates/snipe-mcp` |
| B-034 | 2026-10-20 | W-09: `crates/snipe-lsp`, `packaging/vscode` |
| B-035 | 2026-10-20 | W-10: `crates/snipe-agents`, `agents/` |
| B-036 | 2026-10-20 | W-15: the warm processes |
| B-037 | 2026-10-20 | W-16 (the commands and flags), W-13 (`--changed-since`, `--staged`), W-19 (`bench`) |
| B-038 | 2026-10-20 | W-04: the packaging and the release pipeline |
| B-039 | 2026-10-20 | W-21: tagged templates as regions |
| B-040 | 2026-10-20 | W-21: native rules' file context |
| B-041 | 2026-10-20 | W-21: the in-tree tree-sitter-css fork |
| B-042 | 2026-10-20 | W-16: `rulesFor`/`rules_for`, `format` and `snipe.schema.json` in both APIs |
| B-063 | 2026-10-30 | W-150 (promoted): `publish.yml` uploads the Fux index set |

## `records/`

| file | retired | ruling | successor |
|---|---|---|---|

## `compare/`

| file | decided | the trigger lives in |
|---|---|---|

## `proposals/`

| file | outcome | successor |
|---|---|---|

## Root files

| file | archived | ruling | successor |
|---|---|---|---|
| [`DEPENDENCIES.md`](DEPENDENCIES.md) | 2026-10-27 | the decider, W-90 (voice docket): *"Move it to archive."* | [SR-LAW-11](../records/0013_LAW-11-dependencies.md) §3 — the list, its statuses and the ledger |

## `bootstrap/`

| file | archived | successor |
|---|---|---|
| `WORK-SYSTEM.md` | 2026-10-18 | the records `0001`–`0003` and `0051`–`0060`, which are now the only home of every rule it carried |
