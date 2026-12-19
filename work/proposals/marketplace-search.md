---
type: Proposal
title: Why "snipe lint" finds nothing on the VS Code Marketplace or GitHub, and what to change
description: "W-203's first research pass, 2026-12-16 (Cowork, Opus 5.5): the listing is excluded from VS Code-filtered search entirely; the ranked fixes for the decider."
status: ruled
timestamp: 2026-12-16T10:00:00+05:30
---

# Marketplace search — W-203's proposal

**For the decider to pick** (§3). Measured 2026-12-16 against the Marketplace's own gallery API and its search page, from the decider's Chrome.

## §1 — What we found

**The listing exists, but VS Code's search never shows it. This is an exclusion, not a ranking problem.**

| query | without the VS Code filter | with the VS Code filter (what the website and VS Code use) |
|---|---|---|
| `snipe lint` | **#1** | absent (2,204 results) |
| `snipe` | **#1** | absent (24 results; the website shows the same 24) |
| `snipelint` | — | 0 results |
| `snipe-vscode`, the display name, `publisher:"snipe"` | — | absent |

The listing itself (`snipe.snipe-vscode`, 0.6.4):

- flags `validated, public, preview`; installation target `Microsoft.VisualStudio.Code` (correct);
- eight platform builds, no universal build; first published 2026-12-10; 2 installs, 274 downloads;
- tags: the 13 language and tool words from `keywords`. **No `snipe`, `snipelint` or `lint`**;
- publisher flag `verified`, but **domain not verified**.

Control group, same filtered query: `rust-lang.rust-analyzer`, `charliermarsh.ruff` (platform builds only, no universal), `biomejs.biome` and `oxc.oxc-vscode` all rank #1 for their names. Extensions published today (2026-12-16) already appear, so the index is not just slow.

## §2 — Likely causes, to test in this order

1. **A Marketplace-side hold or index fault on this listing.** Nothing in the metadata explains why the filtered index drops it while the unfiltered one ranks it first. Check the publisher management page for a warning; if none, ask Marketplace support (`vsmarketplace@microsoft.com`) to reindex `snipe.snipe-vscode`.
2. **The upload path.** The listing is uploaded by `curl` to the gallery API (W-95), not by `vsce`. A step `vsce` performs, or a manifest field it writes, may be what puts a listing into the filtered index. Compare `scripts/vsix.py`'s `extension.vsixmanifest` field by field with a `vsce package` output.
3. **`preview: true` with near-zero installs.** Probably lowers ranking, but doesn't explain total absence. Test last.

## §3 — Recommended changes (for the decider)

| # | change | why | cost |
|---|---|---|---|
| A | Ask Marketplace support to reindex, citing §1's table | the likely fix for cause 1 | an email |
| B | Add `snipe`, `snipelint`, `lint`, `ai`, `agents`, `rules` to `keywords` (30 max) | these become tags; search matches tags | one release |
| C | Put `snipelint` in the display name, e.g. "snipe (snipelint): Lint, Format, Spell for AI Agents" | the npm/PyPI name people type | one release |
| D | Verify the publisher's domain | trust badge, and likely a ranking signal | DNS record |
| E | Drop `preview` once 1.0 ships | preview listings sit lower | a ruling |
| F | Compare the hand-built `.vsix` manifest with `vsce`'s (cause 2) | rules out our uploader | an hour |

Recommended: **A and F now, B and C in the next release**, D when convenient, E with 1.0.

## §4 — Not changing

The extension id `snipe.snipe-vscode`. A rename strands existing installs, and the id is not what search matches on.

## §5 — GitHub search (added 2026-12-16, the decider: *"if somebody searches for snipe lint github … this github repo should come up"*)

**Measured 2026-12-16 with GitHub's repository search API:**

| query | results | `arpitarya/snipe` |
|---|---|---|
| `snipe lint` | 2 | absent |
| `snipe linter` | 1 | absent |
| `snipelint` | 0 | absent |
| `snipe` | 25,100 | not in the top 100 (`grokability/snipe-it` is #1) |

**Why:** the repo is public, but it has **no description, no topics and no website link**. GitHub's repository search matches the name, description, topics and README. With only the name "snipe", no query containing "lint" can match it, and "snipe" alone is crowded. Two old repos still carry the old name: `codelaw-pre-commit` and `codelaw-action-test`.

**Recommended changes (repo settings, no code; for the decider):**

| # | change | why |
|---|---|---|
| G1 | Set the description, e.g. "snipelint: a deterministic linter and formatter for AI coding agents — JS, TS, Python, CSS, HTML, JSON, YAML, TOML, Markdown" | the words people search for: snipelint, linter, formatter |
| G2 | Add topics: `snipelint`, `snipe`, `linter`, `lint`, `formatter`, `ai-agents`, `claude-code`, `mcp`, `lsp`, `vscode-extension`, `rust`, `javascript`, `typescript`, `python` (20 max) | topics are matched and browsable |
| G3 | Set the website link to the VS Code Marketplace listing or the docs | ties the listings together |
| G4 | README title: `# snipe (snipelint)` | the README's top is searched and shown |
| G5 | Rename `codelaw-pre-commit` to `snipe-pre-commit`, and archive or rename `codelaw-action-test` | GitHub redirects old names; the new name is searchable |
| G6 | List the Action on the GitHub Marketplace as "snipelint" (`action.yml` today is named "snipe check") | a second place people search |
| G7 | A social preview image | how the repo looks when shared |

G1–G4 take minutes in the repo settings and README and are recommended first. Stars also count in ranking; that comes from launch, not settings.

## §6 — Ruled and built, 2026-12-16

**The decider:** *"No need for marketplace support. Let's implement everything else."*

| # | state |
|---|---|
| A — support email | ❌ declined by the decider |
| B — Marketplace keywords | ✅ `snipe`, `snipelint`, `lint`, `spell`, `ai`, `agents`, `ai-agents`, `rules`, `code quality`, `mcp` added (23 of 30); live on the next release |
| C — display name | ✅ `snipe (snipelint) - Rules for AI Agents: Lint, Format, Spell` (SR-EDITOR); live on the next release |
| D — verify the publisher's domain | ⏳ needs a domain the decider owns and a DNS record — his step |
| E — drop `preview` | ⏳ at 1.0, as proposed |
| F — manifest against `vsce`'s | 🟡 `scripts/vsix.py` writes the same Identity, Tags, Categories, GalleryFlags, Properties, Installation and Assets as `vsce`'s template, as far as could be checked without fetching `vsce`'s source; the one known gap is the tags `vsce` adds from `contributes` (language ids, `__ext_*`), which affect matching, not inclusion. No cause found on our side. |
| G1–G3 — repo description, topics, website | ❌ blocked: GitHub answered 422 ("Error saving your changes") to every save from Claude in Chrome, even a three-word description, and the session's GitHub proxy refuses settings writes. The decider sets them by hand (values in §5) |
| G4 — README title | ✅ `# snipe (snipelint)`, and `llms.txt`'s title through `scripts/rule-docs.py` |
| G5 — the `codelaw-*` repos | ⏳ the docs already link `arpitarya/snipe-pre-commit`; GitHub's search still lists `codelaw-pre-commit` — check whether the rename happened |
| G6 — the Action's listing name | ✅ `action.yml` `name: snipelint check` (SR-PACKAGES decision 15); the listing takes it on the next release |
| G7 — social preview image | ⏳ a repo-settings upload, same block as G1–G3 |

**Still the open question:** why the Marketplace leaves the listing out of VS Code-filtered search. B and C ship with the next release; re-run §1's queries a day after it.

## §7 — Re-run after 0.7.0, 2026-12-19 (Claude Code)

The Marketplace's own search API (the gallery `extensionquery` endpoint, filtered to VS Code, the same query the in-editor search sends) and GitHub's repository search, run from a browser:

| search | VS Code Marketplace | GitHub |
|---|---|---|
| `snipe lint` | #1 of 2,325 | #1 |
| `snipelint` | #1 | #1 |
| `snipe linter` | #1 | #1 |
| `snipe` | #1 | not in the top 100 |

The listing reads "snipe (snipelint) - …", version 0.7.0, flags validated, public, preview; the publisher domain is not verified. On GitHub the description, topics and homepage are set. VSCodium's gallery (Open VSX) also returns the extension first for "snipe lint". The §6 changes did what §2 predicted.
