---
type: Standing Record
kind: component
name: SR-CONSUMER-LAYOUT
title: "SR-CONSUMER-LAYOUT (0111) — the consumer repo: two things you write, everything else generated or installed"
description: "Defines what snipe adds to a consumer repository: which paths the team writes, which snipe generates, which are installed, which are committed and which are gitignored."
status: accepted
date: 2026-10-18
feature: "the consumer directory"
owns:
  - crates/snipe-cli/tests/consumer_layout.rs
laws: [L0, L3, L5, L6]
timestamp: 2026-10-28T18:00:00Z
content_sha: ""
---

# SR-CONSUMER-LAYOUT — the consumer repo: two things you write, everything else generated or installed

## §1 — For humans

**The decision in one line.** A consumer writes **two things**: the config ([SR-CONFIG](0110_config.md)) and `.snipe/` content (rules, fixers, baselines, deprecations). Everything agent-facing is **generated** by `snipe sync-agents` and never edited by hand. The engine, the rule packs and — with agents — the skills package (`@snipelint/skills` / `snipelint-skills`, the source of every generated agent file since W-77, 2026-10-27; [SR-AGENT-SURFACES](0102_agent-surfaces.md) decision 8) are **installed** by npm or pip. The only thing gitignored is `.snipe/cache/`.

```text
my-app/
├─ snipe.toml                      you write    (or [tool.snipe] / package.json "snipe")
├─ .snipeignore                    you write    file- and function-level exemptions from any rule, each with its rules, a reason and an expiry (SR-BASELINE decision 12); `snipe fix` only drops a stale line, and init never writes one
├─ .snipe/
│  ├─ rules/README.md                snipe writes, you review (init's pointer at new-rule, decision 8)
│  ├─ rules/<namespace>/<name>.md    you write    local rules (SR-RULE-FORMAT)
│  ├─ rules/<namespace>/<name>.cases.md you write edge cases (SR-RULE-AUTHORING)
│  ├─ spell/words.txt                snipe writes, you review (accepted words: init and `spell learn` add, you keep; SR-SPELL decision 7)
│  ├─ fixers/                        you write    optional external fixers
│  ├─ baseline/<rule-id>.toml        snipe writes, you review (SR-BASELINE)
│  ├─ deprecations.toml              you write    (SR-BASELINE)
│  └─ cache/                         derived      gitignored (SR-CACHE)
├─ AGENTS.md · CLAUDE.md             generated    marker blocks only (SR-AGENT-SURFACES)
├─ .claude/ .kiro/ .github/ .agents/ generated    agent files (SR-AGENT-SURFACES)
├─ .mcp.json · .vscode/mcp.json      generated    MCP registration, snipe's key only (SR-AGENT-SURFACES)
├─ .vscode/extensions.json           generated    recommends the snipe extension (SR-EDITOR)
├─ node_modules/snipelint  or  .venv/  installed    the engine (SR-PACKAGES)
├─ node_modules/@snipelint/rules-*  or  .venv/…/snipelint_rules_*
│                                    installed    the rule packs init added (SR-RULE-PACKS)
└─ src/ …                            your code    linted and formatted
```

```mermaid
flowchart LR
    W["you write:<br/>snipe.toml, .snipe/rules"] --> C["snipe"]
    C --> G["generates: agent files,<br/>baseline entries"]
    C --> X["derives: .snipe/cache (gitignored)"]
    I["installed: node_modules / .venv"] --> C
```

<details>
<summary><b>ASCII twin</b></summary>

```text
   you write (config, .snipe/rules) --> snipe --+--> generates: agent files, baseline entries
   installed (node_modules / .venv)   -->          +--> derives:   .snipe/cache (gitignored)
```

</details>

---

## §2 — For agents

### Context

The decider asked for a record of what the consumer directory looks like. It was only a diagram on the blueprints page.

### Decision

1. **The tree** is §1. Every path in it has exactly one class: *you write*, *snipe writes, you review*, *generated*, *derived* or *installed*.
2. **Committed:** everything except `.snipe/cache/`. Baselines and deprecations are committed and reviewed ([SR-BASELINE](0104_baseline-and-deprecations.md) decision 5).
3. **Gitignored:** `.snipe/cache/` only. `snipe init` adds that line to `.gitignore` and nothing else.
4. **Generated files are never hand-edited.**
   - Shared files (AGENTS.md, CLAUDE.md) carry `<!-- snipe:begin --> … <!-- snipe:end -->` blocks, and text outside the markers belongs to the team.
   - `snipe sync-agents --check` fails CI on drift ([SR-AGENT-SURFACES](0102_agent-surfaces.md) decision 1).
5. **No agents, no agent files.** With no `[agents] targets` ([SR-AGENT-SURFACES](0102_agent-surfaces.md) decision 6), none of the generated agent paths exist ([L5](0007_LAW-5-no-model-in-the-engine.md) decision 4).
6. **Local rules live under `rules_dir`** (default `.snipe/rules/`). The subfolders are namespaces for ids (`.snipe/rules/acme/no-moment.md` → `acme/no-moment`); a rule's `languages:` field, not its folder, decides where it applies ([SR-RULE-FORMAT](0112_rule-format.md)).
7. **Monorepos:** one `.snipe/` at the root. A package may add its own `snipe.toml` and `.snipe/rules/`, which inherit from the root ([SR-CONFIG](0110_config.md) decision 2).
8. **`snipe init`** adds the rule packs for the detected languages as dev dependencies ([SR-RULE-PACKS](0101_rule-packs.md) decision 6) — a pack the repo's registry does not publish is left out with a `note:`, and adds no path — and creates `snipe.toml`, `.snipe/rules/` (empty, with a README pointing at `snipe new-rule`) and the `.gitignore` line. Unless `--no-spell`, it also adds the spell pack and writes `.snipe/spell/words.txt`, filled by `snipe spell learn` once the pack is in place ([SR-SPELL](0116_spell.md) decision 1; W-112, 2026-10-28). With `--agents`, it also writes the agent files.

### Consequences

- **A repo gains one folder (`.snipe/`) and one config;** agent files only on request.
- **Baselines and deprecations add reviewable files;** that's deliberate ([SR-BASELINE](0104_baseline-and-deprecations.md)).
- **Checked by `crates/snipe-cli/tests/consumer_layout.rs`:** it reads §1's tree from this file, runs `snipe init --no-install` and then `snipe check` in a committed fixture repo (an npm repo with a Python file: its packs are `js`, `ts`, `data` and `spell`, and `init` notes that `snipelint-rules-python` is on PyPI only), and compares `git status --ignored` with the tree — every new path listed, nothing ignored but `.snipe/cache/` (beside the team's own `node_modules/`), `.gitignore` changed by that one line, no generated path without `--agents`. `init --agents` writes only §1's paths, or, while it is refused (W-10), nothing.

### Alternatives considered

- **Rules inside the config file:** rejected. Rules are documents for people and agents, not config values ([SR-RULE-FORMAT](0112_rule-format.md)).
- **A hidden global folder (`~/.snipe`):** rejected. Not reviewable, not shared with the team, not reproducible.

### Reference (required)

- [SR-AGENT-SURFACES](0102_agent-surfaces.md) decision 2: every generated agent path.
- [SR-CONFIG](0110_config.md): the config file.
- [SR-BASELINE](0104_baseline-and-deprecations.md): the baseline and deprecations files.

### Veto condition

**Reopen this decision if:** snipe writes a path in a consumer repo that §1's tree doesn't list, or gitignores anything but `.snipe/cache/`.

**How to check it:** `cargo test -p snipe-cli --test consumer_layout` — `snipe init`, with and without `--agents claude,copilot,codex,kiro`, in a fixture repo, with `git status` compared against §1.

---

## References

*Every source this record cites, gathered in one place. An archived document is never listed here.*

**Records** — [SR-AGENT-SURFACES](0102_agent-surfaces.md) · [SR-BASELINE](0104_baseline-and-deprecations.md) · [SR-CONFIG](0110_config.md) · [SR-RULE-FORMAT](0112_rule-format.md) · [SR-RULE-PACKS](0101_rule-packs.md)

**Project docs** — [`docs/DESIGN.md`](../docs/DESIGN.md)
