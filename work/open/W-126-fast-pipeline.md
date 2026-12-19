---
type: Handoff
name: W-126
description: "Arpit, 2026-10-29 (voice): the whole CI/CD pipeline, push to published, as fast as possible — target five minutes. Measured baseline and the plan."
item: W-126
filed: 2026-10-29
filed_by: "Arpit (Cowork, Opus 5.5)"
updated: 2026-12-19
updated_by: "Claude project thread (Opus 5.5): step 7 built; proof runs on the pushed branch"
ball: agent
---

# W-126 — A five-minute pipeline

## At a glance

| step | what we do | what it gives us | state |
|---|---|---|---|
| 1 | Cut `ci.yml`'s critical path: Windows-ARM64 build and smoke, `package`'s Fux step, `test` | a source-change CI run near 5 min (11 min today) | 🟡 built: Fux job, smoke; build and `test` left (below) |
| 2 | Take `corpus` off the critical path: one job per pack (matrix), reusing the release binary the build jobs made | a pack-change run near 5 min (16 min today) | ✅ built, not yet measured |
| 3 | Cut `publish.yml`: verify attestations, trust and uploads in parallel, keeping npm's order (binaries → packs → `snipe` last) | a release in ~3 min (9 min today) | ✅ built; the next release measures it |
| 4 | Measure again on three runs of each kind; record the times beside L8's (context, not budgets) | proof, not hope | 🔄 cached 2 of 3 (4m25, 4m11 ✅); Rust/pack change 1 of 3 (10m33 — `perf` the tail, 4m12 without it); release 1 of 3 (3m50) |
| 5 | Ruled 2026-10-30 (below): `perf` split across parallel jobs, and nothing waits on its verdict | a Rust/pack-change run near the other jobs' ~4 min | ✅ ruled |
| 6 | Agent: `perf` as a matrix, one job per L8 operation (or a few groups), each on the release binary `build linux-x64-gnu` made (not its own `cargo build --release`, 3m09); the run's verdict, `publish.yml`'s gate and branch protection do not wait on it | `perf` off the critical path | ✅ built 11-05; **first run 11-08: `perf` finished 3m27 after the last build leg, 2m44 for its slowest group** (§Measured, 2026-11-08) |
| 7 | Ruled 2026-12-18 (below): `build linux-x64-gnu` out of the matrix into its own job, its steps shared with the matrix through a composite action so `ci.yml` stays the signer workflow `publish.yml` pins; `corpus-pack` and `perf-op` need that job, not all of `build` | a Rust-change run near 15m (24m today), a pack-change run near 14m | ✅ built 2026-12-19 — `.github/actions/build-wheel` (every leg's steps, the crash capture and the upload), `build-linux-x64-gnu` (check name unchanged: `build linux-x64-gnu`) and `build` ×7; `corpus-pack`, `perf-op` and `action` need the one job, `package` and `vscode` both; the wheel cache key adds the action's files. The composite's crash step loses its own 15-minute limit (composite steps take none; the job's 35 bounds it). ⏳ proof: three CI runs on `claude/project-thread-wd4pc9` (pushed by Claude on Arpit's 12-19 *"implement everything"*), then `publish.yml`'s gate green on the next release |

**Arpit, 2026-10-29 (voice):** *"I want the most optimized CI/CD pipeline. Can it be done under five minutes?"* — told publishing likely can, the eight Rust builds are the hard part — *"Yes, I want the overall, the whole CI/CD pipeline from start to end to be faster."* — then, in text, *"Research and file it."* Earlier the same call: *"We'll stick with it"* on keeping eight platform `.vsix` builds.

**Arpit, 2026-12-18 (voice docket, Cowork):** asked whether to take `build linux-x64-gnu` out of the matrix into its own job (a composite action sharing its steps, so `publish.yml`'s `--signer-workflow` pin on `ci.yml` does not change) and point `corpus-pack` and `perf-op` at it — recommended yes — *"I did tell that, okay, go with a recommendation. So update the work item and we'll do it."* Claude pushes nothing; Arpit pushes the branch.

**Model:** Opus.


**2026-11-05 (Claude Code):** step 4's runs of the new `perf` matrix need `main` on GitHub; asked to push, Arpit said *"Not yet"*. Blocked on that call (OPEN-WORK inbox) — after the push, three runs and their times here.

## Measured, 2026-10-29 (GitHub Actions API, runs on `main`)

| run | kind | wall time | critical path |
|---|---|---|---|
| `ci` 40821231098 (`6553a6d`) | builds cached (no Rust change) | **5m44s** | build win32-arm64 1m18 → `package` 1m22 → smoke win32-arm64 **2m52** |
| `ci` 40817352840 (`390c44b`) | Rust changed | **11m13s** | build win32-arm64 **6m28** → `package` 1m16 → smoke win32-arm64 3m09; `corpus` 11m09 beside it |
| `ci` 40756572636 (`457764c`, v0.3.0) | packs changed | **16m21s** | `corpus` **14m52** (`snipe test packs/<pack> --corpus` 641 s + `cargo build --release` 190 s) |
| `publish` 40759085164 (v0.3.0) | release | **8m59s** | gate **3m27** (attestation check 188 s) → trust 1m17 (60 s) → npm **3m39** (uploads 177 s, one by one) → vscode (waits on npm) |

Recent cached runs on `main` take 4m51–6m30. Other long steps: `test` 2m49–3m46 (`cargo test --workspace` 135–188 s); smoke win32-x64 2m05–2m24 and darwin-x64 up to 2m40 (installing from npm and PyPI, one after the other); `package`'s Fux index packages 37–45 s; checkout on win32-arm64 23–36 s.

## The plan, by size of win

1. **`corpus`** (16 → ~4 min when packs change): a matrix job per pack; download the `build linux-x64-gnu` binary instead of `cargo build --release` (190 s); cache the pinned corpus checkout (it is already pinned by commit). Keep it required.
2. **`publish.yml`** (9 → ~3 min): verify attestations in parallel (or once per artifact, not per file) — 188 s; `npm trust` checks in parallel — 60 s; npm uploads in parallel *within* each tier, tiers still in order — 177 s; `vscode` and `pypi` start after `trust`, not after `npm`.
3. **Smoke** (2–3 min each): npm and PyPI installs as two parallel jobs per platform, not one after the other; Windows-ARM64 a shallow, sparse checkout (it needs only the scripts).
4. **`package`**: the Fux index packages in their own job beside it (they are not in `dist`), so `smoke` starts ~45 s sooner.
5. **Builds when Rust changes** (win32-arm64 6m28): check the cache key reuses dependencies across commits (`Swatinem/rust-cache`, D-31); a thinner release profile for CI only if it does not change the shipped binary — it must not (L6 identical output).
6. **`test`** (2m49–3m46): split the workspace across two or three jobs by crate.

## Built, 2026-10-29 (Claude Code)

- **`corpus`** → `corpus-packs` (reads `scripts/corpus.py`'s `PACKS`, runs the manifest self-test) · `corpus <pack>` ×16 (needs `build`; `build linux-x64-gnu`'s binary from its artifact; `fetch --pack`, `run --pack`, `promote --pack`; a verdict per pack) · `corpus` (green only when all sixteen are, so the job name the gate and readers know stays). v0.3.0's run: packs 2–146 s each, python slowest, fetch of all 14 repos 22 s, so a pack-change run is bounded by `build` (~1.5 min cached) + ~3 min. No corpus checkout cache: the repo's Actions cache is at 10.19 GB of its 10 GB and evicting; dropping `corpus`'s 654 MB rust-cache frees room for the build caches.
- **`fux-index`** its own job, from the start, with no `needs` (it reads `packs/` only; 14 s locally); `package` loses ~40 s. Checked locally: `assemble` + `check` on a `dist` holding only `fux-index/`.
- **`smoke`**: a sparse checkout (`scripts`, `fixtures/l3`, `fixtures/skills-consumer` — all `smoke.sh` reads); in `smoke.sh` every tarball and the wheels are published at once (the staging index serialises writes under its lock), the npm side and the PyPI side install and check at the same time, and `npx` / `uvx` run side by side. The byte-equal comparison is unchanged, in the same script — two jobs per platform would have needed the outputs carried between jobs.
- **`publish.yml`**: the gate verifies attestations eight at a time; `trust` checks eight packages at a time; `npm` uploads eight at a time *within* a tier, tiers in order (stub-tested: a failure in a tier stops the next); `vscode` needs `trust`, not `npm`.
- **Not changed, and why:** the **builds** — win32-arm64's 6m28 is 1m36 restoring an 897 MB rust-cache (66 s of it untar) and 3m52 compiling with `lto = "thin"`, `codegen-units = 1`; a thinner profile changes the shipped binary (L6), so the cache size is the lever, and it is being evicted (10.19 / 10 GB). **`test`** (≤ 3m46) is not on the critical path once `corpus` is split, so it was not split.
- **Expected:** cached CI ~4–5 min (smoke win32-arm64 the tail); Rust change ~9–10 min (build win32-arm64 → package → smoke); pack change ~5 min; release ~4 min. Step 4 measures.

## Measured on the runners

| run | kind | wall | critical path | notes |
|---|---|---|---|---|
| `ci` 40932052080 (`d2a87c8`) | cached (no Rust or pack change) | **4m25** | — | ≤ 5 min ✅ |
| `ci` 40929506937 (`832d696`) | cached build, guard fix | **12m30** | smoke darwin-arm64 queued for a macOS runner | the queue, not the work |
| `publish` 40932853880 (v0.4.0) | release | **3m50** | gate → trust → npm (26 uploads, eight at a time) | was 8m59; the first cut (40931548220) failed at the gate on a trusted-root race, fixed in f11c8db |
| `ci` 40927104004 (`7accdae`, 0.4.0) | Rust + packs changed | **13m38** | build darwin-arm64 (queued 5m01 for a macOS runner, built 4m57) → `package` 0m54 → smoke win32-x64 2m36 | `corpus` 16 jobs, all done 3m10 after `build`, python slowest (3m10; was 14m52 as one job); `fux-index` 0m47 at the start; smoke win32-arm64 2m12 (was 2m52–3m09); `lint` red on the guard replay only (RULE-SINCE moved) |

**Found:** the pipeline's own work ended near 8m37; the other 5 min was `build darwin-arm64` waiting for a macOS runner (the account's macOS concurrency: two `macos-latest` builds plus the `macos-15-intel` smoke legs). Not a workflow change; a paid runner is out (L2). Two more runs of each kind still to measure.

**Measured on review, 2026-10-30 10:30 IST (Cowork, GitHub Actions API):**

| run | kind | wall | notes |
|---|---|---|---|
| `ci` 40934281846 (`7abbe20`) | cached | **4m11** | ≤ 5 min ✅ — the second clean cached run |
| `ci` 40977728005 (`7abbe20`) | nightly schedule (full) | 14m45 | not one of the three kinds |
| `ci` 40996512721 (`d6869dc`) | Rust + packs | 11m56 | ❌ red — every build's pack tests (`deps` example, fixed in `3f9bf44`) |
| `ci` 41002263638 (`6b0b948`) | Rust + packs | 11m43 | ❌ red — lint (guard replay) and six `corpus <pack>` jobs |
| `ci` 41002310815 (`c89f820`) | Rust + packs | ~13m | ❌ red — lint green now; `corpus` css, data, scss, html, python, js still red (W-149) |

Left: one more cached run; three clean Rust-change and pack-change runs once W-149 makes `main` green; two more releases (the release goal of 3 min is missed by 50 s on the one run).

**Measured 2026-10-30 (Claude Code), `main` green again (W-149 closed):**

| run | kind | wall | critical path | notes |
|---|---|---|---|---|
| `ci` 41005346138 (`7604e4a6`) | Rust + packs changed (builds cached) | **10m33** | `perf` **10m29**: `cargo build --release` 3m09 + `snipe bench` 6m53 | every other job done at **4m12** (smoke win32-arm64 last, 04:57:22); `corpus` all 16 done 3m17 after the start |
| `ci` 41006814384 (`7fafb2f4`) | `ci.yml` + scripts changed (builds cached; `perf` runs on a `ci.yml` change) | **11m29** | `perf` 11m08 | the rest done by 05:20:41 UTC with smoke win32-x64 |
| `ci` 41007205048 (`c4d519c7`, 0.4.1) | version bump: every crate rebuilt | **18m44** | **queued 7m26** (05:13:19 → 05:20:45, behind 41006814384), then build darwin-x64 6m25 → `package` → smoke win32-x64 (05:31:37); `perf` 11m18 last (05:32:03) | the pipeline's own work 11m18 |

| `publish` 41031729649 (v0.4.2) | release | **6m54** attempt 1 (npm 5m17, Sigstore 409s retried) + **3m51** PyPI re-run (Rekor 502 on attempt 1) | the first release with the Fux index set: 47 npm names, 26 wheels' projects |

**Found:** the tail of a Rust- or pack-change run is now **`perf`**, not the builds or `corpus`: it runs whenever `crates`, `packs`, `perf` or `ci.yml` change (W-24's skip), builds its own release binary (3m09) and benches every L8 operation — `spell` among them since W-103 (1.3 s p95 per run). In the 10-29 cached runs it was skipped (6–8 s). Levers, none taken here: reuse `build linux-x64-gnu`'s binary as `corpus` does (−3 min; it can still run on `ubuntu-24.04`, but that binary is built through maturin with `--zig` for manylinux2014, not `cargo build --release`, so L8 would measure a different build — a ruling), or fewer bench iterations (L8's p95 needs them). **To put to Arpit with the next measurement.**

## Built, 2026-11-05 — `perf` as a matrix (step 6, Claude Code)

- **`perf-plan`** (no `needs`): the W-24 skip, then the groups, listed once in it — `cold` (`check_cold_10k`, `peak_memory_10k`), `warm` (`startup`, `check_warm_10k`, `format_warm_10k`, `lsp_after_edit`, `mcp_rules_for_path`, `check_warm_10k_no_daemon`), `hooks` (`fix_one_file`, `fix_one_file_cold`, `hook_pre`, `watch_*`), `types-cold`, `types-warm`, `spell`, `repos` (`check_*_repo`). Every operation in `perf/budgets.toml` must be in exactly one group, or the job fails. A group is **gated** when it holds a budget the decider set — today `cold` and `warm`.
- **`perf <group>` ×8** (`graph` added 2026-11-07: W-168's six `graph_*` context rows had left `perf-plan` red on `7cdb480b`, run 42347941992, so no `perf` ran; the group passes `--graph`) (`needs: [perf-plan, build]`, `ubuntu-24.04`): `build linux-x64-gnu`'s binary from its artifact, `snipe bench --only <group> --budgets perf/budgets.toml`, the same runs and method; the pinned repos only for `spell` and `repos`, Node and `fixtures/types` only for `types-*`; each uploads `perf-bench-<group>`. An ungated group is `continue-on-error`.
- **`perf`**: merges the groups into one `perf-bench` artifact and one summary table; reports only.
- **"Not waited on", within L8:** nothing `needs` any of them, and branch protection is off on `main` (no required checks). Seven budgets are set, so by the ruling's own limit (L8 decision 7) `cold` and `warm` still fail the run — and so `publish.yml`'s gate — on a breach; the five ungated groups hold neither. Written into SR-LAW-8 §How L8 is enforced, SR-PACKAGES and RELEASING.md. `publish.yml` unchanged: its gate reads the run's conclusion, which `continue-on-error` legs do not turn red.
- **The binary:** the wheel's (maturin, zig, manylinux2014, `strip`), from the same `[profile.release]` — the 10-30 ruling chose it over a `cargo build --release` of perf's own; the measurement runs below show whether the set budgets' p95s moved.

**Measuring, 2026-11-05 (Claude Code) — no number yet.** The first runs of the matrix (`ci` 42053047689 on `d5006de0`, push; 42053750244 on `3b53d1a8`, push; 42053908300 on `d5006de0`, dispatch): `perf-plan` green, every `perf <group>` **skipped**. `build linux-arm64-musl` is red: `snipe rules lint packs/js/` **segfaults** on that platform (a crash, not a failed check — not W-126's; for whoever owns the js pack), and `needs: build` skipped perf with it. **Fixed here:** `perf-op` runs on `!cancelled()`, so only the linux-x64-gnu binary it uses counts. Next: three runs once this commit is pushed.

## Measured, 2026-11-08 — the first run of the `perf` matrix (`ci` 42454141410)

The decider's push of `b20e1a1f` (event `push`, a Rust **and** pack change: W-139/W-162/W-172 landings) is the first `ci` run in which the `perf` matrix ran (the 11-05 and 11-07 runs left `perf-plan` red or `perf` skipped). Every number is from `gh run view 42454141410 --json jobs`; the run was red as a whole (lint's SR guard replay, three `corpus` legs, and the two L8-gated `perf` groups), so it is a measurement of the pipeline's shape, not a green run.

| what | time | note |
|---|---|---|
| the whole run, created to last job | **24m56s** (06:17:39 → 06:42:35) | the last 8 minutes are `corpus python` running into its 15-minute `timeout-minutes` (cancelled, 915 s) |
| the run without that timeout (last job: `corpus js`, 06:34:22) | **16m39s** | `corpus js` 7m09 of it, on 891 rules (11-05: 233) |
| build legs | 3m48 (linux-arm64-gnu) … **9m25 (win32-x64)**, win32-arm64 8m39, darwin-arm64 8m12 | a Rust change; the slowest leg sets when everything after it can start (06:27:08) |
| `test` | 8m42 | on the 11-05 baseline 2m49–3m46: the workspace has grown |
| `perf` groups, each from the linux-x64-gnu binary | spell 24 s, hooks 35 s, warm 60 s, types-warm 61 s, graph 95 s, types-cold 109 s, cold 144 s, repos 164 s | eight parallel jobs (11-05 plan: one `perf` of ~10–11 min) |
| `perf` (merge + summary) done | 06:30:35 — **3m27 after the last build leg**, 13m after the push | nothing waits on it; `perf cold` and `perf warm` failed their L8 budgets (W-172's) and, being gated, failed the run |
| `package`, `smoke` legs, `action`, `vscode`, `dev-servers` | `package` 34 s; smoke 33 s … 3m27 (win32-arm64); done by 06:29 | not the tail |

**What it says.** The `perf` split works as ruled (11 min → 2m44 for the slowest group, off the critical path). It does **not** yet meet the Rust/pack-change goal: with a Rust change the verdict is bounded by the win32 builds (9m25) and then the corpus (7m09 for `js`), well past ~5 min; and a pack-change run's `corpus python` exceeded 15 min. Neither is a `perf` problem; the next cuts are the Windows builds and the corpus legs' own time (`corpus js` and `corpus python` are the longest; the corpus tests rules, whose number tripled since 11-05).

**Runs counted toward step 4** (definition of done: three of each kind): cached: 2 of 3 (11-05); Rust/pack change: **1 of 3** — this one, 24m56s (16m39s without the python timeout), *not* within the goal; release: 1 of 3 (3m50). Nothing else changed in the count: the 11-07 runs (`7cdb480b`) left `perf` skipped, and `schedule` runs are cached-sha reruns. Not closed.

## Measured, 2026-11-28 — `main` at `eb74e3e8` (Claude Code; `gh run view`, runs 45379864846 push, 45932287172 and 46100222084 nightly)

| what | time | note |
|---|---|---|
| the build legs, a Rust and pack change (push 11-24) | linux-x64-gnu **4m46**, linux-x64-musl 6m06, linux-arm64-gnu 6m33, darwin-x64 4m15, linux-arm64-musl 5m09, win32-x64 **11m59**, win32-arm64 **13m21**, darwin-arm64 10m11 (it starts after darwin-x64 ends: the account's macOS concurrency) | the last leg ends 15m25 after the push |
| everything that `needs: build` | starts at 15m25: `package`, `smoke`, `perf <group>` ×8, `corpus <pack>` ×16 | `corpus python` 8m39 is the tail: **24m16** to the last `corpus` leg |
| `perf graph` | ran past its 20-minute limit in all three runs (100 s before W-199) | fixed in `978f341b` (the sheets scope was cubic); no number until it runs on a pushed `main` |
| the L8 gated groups, p95, ubuntu-24.04 | `check_cold_10k` 9,197 ms · `peak_memory_10k` 71.4 MiB · `lsp_after_edit` 4.0 ms · `mcp_rules_for_path` 19.3 ms · `check_warm_10k` 159 ms · `format_warm_10k` 1,258 ms | all within; W-172 closed on them |

**What it says.** The goal (a Rust- or pack-change run near 5 min) is **not met and the lever is not the work, it is the wait:** `corpus <pack>` and `perf <group>` use only `build-linux-x64-gnu` (ready at 4m46) but `needs: build` makes them wait for all eight legs (15m25, set by Windows and macOS). A matrix leg cannot be depended on alone. **The lever:** take linux-x64-gnu out of the matrix into its own job (its steps shared with the matrix by a composite action, so the signer workflow `publish.yml` pins, `--signer-workflow …/ci.yml`, does not change) and point `corpus-pack` and `perf-op` at it: a Rust-change run would end near **15m** (the Windows legs) instead of 24, a pack-change run near 14m. Below that, the Windows builds (rust-cache restore, `lto = "thin"`) are what is left, and a thinner profile would change the shipped binary (L6). Cannot be tried locally: the signer workflow, the attestations and `publish.yml`'s gate read the result; a wrong step order turns the release gate red. Runs counted toward step 4: Rust/pack change **3 of 3 measured, goal not met**.

## What cannot be bought

- **Larger or faster runners are paid** — [L2](../../records/0004_LAW-2-foss-dependencies.md) decision 5 refuses a paid hosted service; the plan uses standard GitHub-hosted runners only.
- **New CI tools** (`cargo-nextest`, `sccache`, …) are dependencies — each needs [L11](../../records/0013_LAW-11-dependencies.md) ratification by name; propose them only if steps 1–6 fall short, with the minutes they save.

## The honest bound

"Push to published in five minutes" is two waits, not one: `publish.yml` publishes only what `ci.yml` built and attested on the release commit (SR-PACKAGES decision 11), and a person creates the Release. With this plan: CI ~4–5 min (cached) and ~6–7 min (Rust or packs changed), then the release ~3 min. One workflow that builds and publishes in a single run would beat that, but drops the "publish only what CI attested on `main`" guarantee — a ruling, not an optimisation; ask before proposing it.

## Ruled 2026-10-30 — `perf` in parallel, and not waited on

**Arpit, 2026-10-30 (voice):** told the tail of a Rust- or pack-change run is `perf` (~10–11 min, the rest done by ~4 min) and offered three ways — fewer repetitions on branches, split the operations across parallel machines, not wait on its pass or fail — *"The second and the third item that is split the operations across parallel machines. And not wait for it on pass or fail."* On the release time: *"So release run 3 minute 50 is fine."*

- **Split:** one `perf` job per operation (or per small group), in a matrix, each downloading `build linux-x64-gnu`'s binary instead of compiling its own; the same repetitions and method as today (L8 decision 7) — only the wall time changes.
- **Not waited on:** `perf` reports, it does not hold the run's verdict, `publish.yml`'s gate or a merge. **L8 holds it to that only while every budget is `unset`:** once the decider sets a budget, L8 decision 7 makes a breach fail — write that limit into SR-LAW-8 and RELEASING.md with this ruling, and say it in the job's comment.
- **The release goal moves to 3m50** (ruled fine); DoD below.

## Definition of done

- Three `ci` runs of each kind (cached, Rust change, pack change) and three `publish` runs measured; cached CI ≤ 5 min, a Rust/pack-change run's verdict ≤ ~5 min with `perf` beside it, release ≤ 3m50 (ruled 2026-10-30); times recorded with the run ids.
- Nothing the pipeline checks today is dropped or made optional.

## Record affected

[SR-PACKAGES](../../records/0107_packages.md) (CI and publishing jobs) · RELEASING.md · [L8](../../records/0010_LAW-8-performance-budgets.md) §Measurements as context rows · L11 only if a tool is proposed.

## Hazards

- npm's order exists so a failed release never leaves `snipe` pointing at binaries that never arrived — parallel within a tier, never across tiers.
- A loaded machine is not the reference: measure on the runners, three runs each.
