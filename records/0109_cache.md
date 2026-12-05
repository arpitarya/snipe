---
type: Standing Record
kind: component
name: SR-CACHE
title: "SR-CACHE (0109) — caching: content-addressed, versioned, safe to delete, never changes output"
description: "Defines every cache snipe keeps, the key that invalidates each, where it lives, its size limit and its safety rules: a warm run must be byte-identical to a cold one."
status: accepted
date: 2026-10-18
feature: "caching"
owns:
  - crates/snipe-cache
laws: [L0, L2, L5, L8]
timestamp: 2026-10-27T12:00:00Z
content_sha: ""
---

# SR-CACHE — caching: content-addressed, versioned, safe to delete, never changes output

## §1 — For humans

**The decision in one line.** Everything pure is cached, **keyed by the hash of every input that can change its result**. The cache lives in `.snipe/cache/` (gitignored), is safe to delete at any time, and **a warm run's output is byte-identical to a cold run's** ([L5](0007_LAW-5-no-model-in-the-engine.md)). It's the main lever for [L8](0010_LAW-8-performance-budgets.md)'s warm budgets.

| Cache | Key | Value |
|---|---|---|
| compiled rule set | hash of every active rule file + config + snipe version | compiled matchers |
| file facts | file hash + language + grammar version + snipe version | graph facts (exports, imports, references) |
| file lint results | file hash + compiled-rule-set hash + resolved-config hash | file-scope diagnostics |
| format state | file hash + format-config hash + engine versions | "already formatted" or the formatted bytes' hash |
| project results | hash of every fact the rule read + rule-set hash | project-scope diagnostics |

```mermaid
flowchart LR
    I["inputs: file bytes, rules,<br/>config, versions"] --> K["blake3 key"]
    K --> H{"in .snipe/cache?"}
    H -->|hit| R["reuse result"]
    H -->|miss| C["compute"] --> W["write atomically"] --> R
```

<details>
<summary><b>ASCII twin</b></summary>

```text
   inputs --> blake3 key --> in cache? --hit--> reuse
                                  |
                                  +--miss--> compute --> write atomically --> reuse
```

</details>

---

## §2 — For agents

### Context

The decider made performance a law (L8) and asked for a caching record. Caches were mentioned in several records (graph, linter, formatter) without one owner, one key scheme or one safety rule.

### Decision

1. **The five caches and their keys** are the §1 table. A key covers **every** input that can change the value. If an input is missing from a key, that's a correctness bug, and the cold/warm test (decision 7) exists to catch it. **Not cached: the test rules of new code** ([SR-MODULE-GRAPH](0122_module-graph.md) decision 9). Their verdict depends on the change set's base copies (read from git each run), the lcov report and `.snipeignore`, so it is computed every run from the linked graph — whose facts are cached as above — and no key needs those inputs; `[coverage]` is config text, already in every key ([SR-CONFIG](0110_config.md) decision 9). Caching it later means a key with the report's hash and each base copy's.
2. **Hashing:** `blake3` over the raw bytes (CC0-1.0 / Apache-2.0; [L2](0004_LAW-2-foss-dependencies.md)). Versions are part of every key, so upgrading snipe invalidates the cache without any extra step.
3. **Location:** `.snipe/cache/` in the repo root, gitignored ([SR-CONSUMER-LAYOUT](0111_consumer-layout.md)). It can be overridden with `SNIPE_CACHE_DIR` or `[cache] dir`. In CI the folder can be restored between runs (for example with `actions/cache`), keyed by the snipe version.
4. **Format on disk:**
   - one file per entry, in subfolders by the first two key bytes;
   - a versioned header, then a compact binary body in snipe's own format (`crates/snipe-cache/src/codec.rs`: fixed-width little-endian numbers, `u64` length-prefixed strings and sequences, fixed field order — no crate, [L11](0013_LAW-11-dependencies.md)). The header's version number changes with the body format: an entry with another version, a short or corrupt body, or trailing bytes is a miss.
5. **Safe under concurrency and crashes:**
   - writes go to a temp file and are renamed into place (atomic);
   - readers never see half an entry;
   - concurrent runs may compute the same entry twice, and the result is identical either way;
   - an unreadable or corrupt entry is ignored, recomputed and overwritten, and never fails a run;
   - entries aren't fsynced: the rename makes an entry whole or absent, and a lost one is recomputed.
6. **Size limit:** 512 MB by default (`[cache] max_size`). When a run ends over the limit, the least-recently-used entries are removed. `snipe cache stats` and `snipe cache clean` manage it by hand.
7. **The cache never changes output ([L5](0007_LAW-5-no-model-in-the-engine.md)).** A test runs every fixture cold, then warm, then after random entries are deleted, and requires byte-identical output each time.
8. **In-memory tier.** The long-lived modes ([SR-ARCHITECTURE](0108_architecture.md) decisions 21–24) keep trees, compiled rules and the graph in memory. The disk cache is the floor, not the ceiling.
   - **The compiled rule set lives only here.** Compiled matchers hold parser state with no on-disk form, so the §1 table's first row is kept in memory, per process, keyed by the rule set's fingerprint (every rule file, its source and default, every pack's data tables), the config's, the grammars and the version, plus each rule's path, `enabled_by`, shadows and fixer permission (`snipe-engine`'s `compile` module, W-15). A one-shot run compiles once; a warm process compiles once per distinct key, keeping the 8 most recent.
   - **So do the loaded packs.** A process keeps each pack it has loaded (its rules, presets and data tables), keyed by its folder and the size and modification time of every file its load reads, and loads it again only when one of those changes; the 64 most recent are kept. A warm process loads the project per request, and before this re-read and re-parsed every rule file each time (`mcp_rules_for_path`, W-172, 2026-11-07). A one-shot run keeps a pack only from its second load, so it holds no copy of a rule its rule set dropped; `mcp`, `lsp` and the daemon, which will load every pack again, keep each from its first load (CI-mcp-p95, 2026-11-10: left to the second load, the second request paid the whole parse of ~2,900 rules, 170 ms against 17 ms, and that one sample was the p95 of `mcp_rules_for_path`).
9. **Off switch:** `--no-cache` and `[cache] enabled = false`. Correct either way, slower without.

10. **A cached diagnostic carries its whole fix** (W-156, 2026-10-31). `Diagnostic` gained `choices` and `fix_exception`; JSON omits them when empty, but the positional codec always writes both, after `data`, as it does `data` (LESSONS 2026-10-26). The key's domain tag moved from `snipe-cache-v1` to `v2`, so no entry written before them is read. **A multi-file fix too** (W-162, 2026-11-08, [SR-MULTI-FILE-FIXES](0119_multi-file-fixes.md) decision 4): `Diagnostic.files` and `FixChoice.files`, always written by the positional codec; the tag moved to `v3`. Such a finding is keyed on every file its rule read, as any native rule's answers are (SR-ARCHITECTURE decision 15b): a file the rename reads that changes makes the cached result stale.

### Consequences

- **Disk use grows with the repo**, bounded by `max_size`.
- **A key that misses an input gives stale results;** decision 7's test is the guard (`crates/snipe-engine/tests/engine.rs`, `cold_warm_and_partial_cache_agree`).
- **2026-11-08 (W-172):** the cache keys a pack by its stamp hash (W-172's pack identity); entries are unchanged.
- **2026-11-10 (CI-mcp-p95):** `mcp`, `lsp` and the daemon keep a loaded pack from its first load, not its second (decision 8).

### Alternatives considered

- **Timestamps (mtime) as keys:** rejected. Not reproducible across machines and checkouts, and wrong after `git checkout`.
- **One big cache database file:** rejected. Concurrent writers contend, and corruption takes out everything.
- **A shared remote cache:** rejected for now. It needs the network ([L5](0007_LAW-5-no-model-in-the-engine.md) decision 3).

### Reference (required)

- [BLAKE3](https://github.com/BLAKE3-team/BLAKE3): licence and speed.
- [SR-ARCHITECTURE](0108_architecture.md): where each cache is read in the pipeline.
- [L8](0010_LAW-8-performance-budgets.md): the warm budgets this record serves.

### Veto condition

**Reopen this decision if:** a warm or partially deleted cache ever produces output different from a cold run.

**How to check it:** `cargo test -p snipe-engine --test engine cold_warm_and_partial_cache_agree` passes.

---

## References

*Every source this record cites, gathered in one place. An archived document is never listed here.*

**Records** — [SR-ARCHITECTURE](0108_architecture.md) · [SR-CONSUMER-LAYOUT](0111_consumer-layout.md)

**Project docs** — [`docs/DESIGN.md`](../docs/DESIGN.md)
