---
type: Queue
description: "The single live work queue, three lanes, plus the Blocked-on-the-decider inbox. The list only — its rules live in the record below."
governed_by: SR-WORK-OPEN-QUEUE
governed_by_path: records/0051_WORK-open-queue.md
---

# OPEN-WORK — what is still open

**This file is the LIST, plus the legend below.** Everything else — what the
queue is, an item's lifecycle, the shape of a row, ball precedence, ordering,
how the inbox works, and what every session owes — is stated once in
**[SR-WORK-OPEN-QUEUE](../records/0051_WORK-open-queue.md)** and is not repeated
here. Read that record before changing anything below it.

**A ball on every row, always one:** 🔴 blocked on the decider, directly or through another item · 🟣 gated on a named date, directly or through another item · 🟡 waiting on another item, named right after the id — `waits on **W-mm**`, or `**<project> W-mm**` for another project's · 🟢 no blockers.
**Optional, after the ball:** 🧨 broken or getting worse · 🔺 do first (the decider only). Full legend: [SR-WORK-OPEN-QUEUE](../records/0051_WORK-open-queue.md) rules 20–34.

---

## Blocked on the decider

| what the decider decides | filed |
|---|---|
| 🔴 **W-208** the four data packages (`browsers`, `polyfills`, `confusables`, `python-deprecations`) are built into every release from now on, but npm and PyPI have never seen the names. When you cut the next release (0.7.1): publish `npm/snipelint-data-*.tgz` once by hand and run `npm-trust.sh`, and add the four PyPI pending publishers one at a time — the steps are in RELEASING.md §*The four data packages*. Recommended: do it with 0.7.1. [detail](open/W-208-publish-data-packages.md) | 2026-12-18 |
| ↳ **blocks:** nothing else in the queue | |
| 🔴 **W-95** the extension is on the Marketplace and Open VSX at 0.7.0 for all eight platforms, and VSCodium's gallery returns it first for "snipe lint". Left is a hand install in a clean VSCodium with diagnostics and fix-on-save checked. Close W-95 on the evidence, or keep it for that check? Recommended: close it. [detail](open/W-95-publish-vscode-extension.md) | 2026-10-27 |
| ↳ **blocks:** nothing else in the queue | |



---

## Open items (13)

### build (8)

🟢 **W-201** `agent` The 1,952 pattern, graph and target rules are in three parts and the migration switch is off (2026-12-18). Left: the 1,023 `native:` rules, whose text is built in Rust; a design is in the item file. Filed by Arpit (Cowork). [detail](open/W-201-three-part-messages-every-rule.md)

🟢 **W-202** `agent` Ruled 12-18: add `at: $CAPTURE` (SR-RULE-FORMAT), retune the 205 one pack per session, then the range check fails instead of warns; `file_wide: true` kept. Left: build `at:`, retune, flip the check. Filed by Arpit (Cowork). [detail](open/W-202-flag-the-smallest-span.md)

🟢 **W-204** `agent` JS flow walk per function (ported from the Python pass) and its two rules, `js/require-atomic-updates` and `js/no-multiple-promise-resolver-calls`, `preview`, in no preset. Unblocks W-102. Filed by Arpit (Cowork). [detail](open/W-204-js-flow-walk.md)

🟢 **W-205** `agent` Python class facts across files: methods, parameters, decorators in the graph, so 17 class rows follow an imported base. No type checker. Filed by Arpit (Cowork). [detail](open/W-205-python-class-facts.md)

🟢 **W-206** `agent` Graph at scale, design (a): packed cache, a prune that keeps warm runs warm, interned paths, flat adjacency; measured 10k–1M. Filed by Arpit (Cowork). [detail](open/W-206-graph-cache-and-layout.md)

🟡 **W-207** waits on **W-206** `agent` Relink only what an edit changed: the one-file hook under 300 ms at 10k; then the `graph_*` budgets. Filed by Arpit (Cowork). [detail](open/W-207-graph-incremental-relink.md)

🟢 **W-105** `agent` Type-aware TypeScript, nine rules. Re-pinned to 7.1.2 GA 12-19 (PR #12; cold p95 7.0 s, warm 5.0 s on CI). Left: step 7, promotion and the rest of the list. Merged 10-30. Filed by Arpit (Cowork). [detail](open/W-105-type-aware-engine.md)

🟡 **W-188** waits on **W-105** `agent` The JS value-type rows (built 11-09 on one file's facts) ask the type helper; `jsdoc-no-unnecessary-type-assertion`. Filed by Arpit (Cowork). [detail](open/W-188-js-value-rows-type-aware.md)


### ci/cd (3)


🟢 **W-126** `agent` `build linux-x64-gnu` is its own job since 12-19 (composite action `build-wheel`; `ci.yml` stays the signer), `corpus-pack`, `perf-op` and `action` on it. Left: time three runs (~15m a Rust change, 24m before), then the next release's gate. Filed by Arpit (Cowork). [detail](open/W-126-fast-pipeline.md)

🔴 **W-208** `arpit` Data packages built into every release (12-19); you first-publish the four names with the next release. Split from W-142. Filed by Arpit (Cowork). [detail](open/W-208-publish-data-packages.md)

🔴 **W-95** `arpit` VS Code extension: Marketplace and Open VSX both at 0.7.0 on all eight platforms (trusted publishing proven 12-18); VSCodium's gallery finds it first. Close it, or check VSCodium by hand. Filed by Arpit (Cowork). [detail](open/W-95-publish-vscode-extension.md)


### cleanup (0)

### testing (0)

### reporting and benchmarks (1)

🟡 **W-102** waits on **W-204** `agent` 7 tasks × 9 runs (~$65), `PREREG.md` amended first; once every rule is built. Filed by Arpit (Cowork). [detail](open/W-102-guidance-vs-check-experiment.md)


### record update (0)

### research (1)

🟢🔺 **W-203** `cowork` Search matters (Arpit): make "snipe lint" find the extension on the VS Code Marketplace and the repo on GitHub. Why searching "snipe lint" on the VS Code Marketplace finds nothing, and what listing change fixes it. Filed by Arpit (Cowork). [detail](open/W-203-marketplace-search-research.md)




---
