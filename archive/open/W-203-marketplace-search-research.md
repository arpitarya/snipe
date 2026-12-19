---
type: Handoff
name: W-203
description: "Arpit, 2026-12-16 (Cowork voice): research why searching 'snipe lint' on the VS Code Marketplace finds nothing, and what would make the extension show up."
item: W-203
filed: 2026-12-16
filed_by: "Arpit (Cowork voice, Opus 5.5)"
updated: 2026-12-19
updated_by: "Claude Code (Opus 5.5)"
ball: cowork
---

# W-203 — Research: why "snipe lint" finds nothing on the VS Code Marketplace or GitHub

## At a glance

| step | what we do | what it gives us | state |
|---|---|---|---|
| 1 | Search the Marketplace (site and in VS Code) for "snipe lint", "snipelint", "snipe"; confirm the listing is public and its state | what users actually see | ✅ 2026-12-16 — public and validated, but absent from every VS Code-filtered search (unfiltered: #1) — [proposal](../proposals/marketplace-search.md) §1 |
| 2 | Find how Marketplace search ranks and matches: display name, `keywords`, `preview`, publisher verification, installs | why we don't show up | 🟡 three likely causes listed; the cause is not proven yet ([proposal](../proposals/marketplace-search.md) §2) |
| 3 | Propose listing changes (name, keywords, tags, verified publisher, description) | a fix the decider can pick | ✅ 2026-12-16 — [proposal](../proposals/marketplace-search.md) §3 (draft) |
| 3b | The same for GitHub: why `arpitarya/snipe` is absent from "snipe lint" | the repo found too | ✅ 2026-12-16 — no description, no topics, no website link ([proposal](../proposals/marketplace-search.md) §5) |
| 4 | The decider picks; the builder changes `packaging/vscode/package.json` in a release and the repo's GitHub settings | users find it | 🟡 2026-12-16 ruled *"implement everything else"* (no support email); keywords, display name, README title and the Action's name built; the GitHub About fields, domain verification and social image are the decider's by hand ([proposal](../proposals/marketplace-search.md) §6) |
| 5 | After the next release, re-run the searches | proof it worked | ✅ 2026-12-19 at 0.7.0 — #1 on the Marketplace and on GitHub for "snipe lint" ([proposal](../proposals/marketplace-search.md) §7) |

**Arpit, 2026-12-16 (voice):** *"Create another work item for research. When I search for snipe lint in VS Code Marketplace, nothing comes up."*

**Arpit, 2026-12-16 (voice), the goal:** *"I want whenever snipe lint is searched … this plugin to be present in marketplace of VS Code, so i want those things research on how or what changes we can make."* And: *"Search is very important."*

**Arpit, 2026-12-16 (voice), GitHub too:** *"Even github research should also happen because if somebody searches for snipe lint github … this github repo should come up."*

**Model:** Cowork: research and a proposal, no code (SR-WORK-OPEN-QUEUE rule 37a).

## Goal

Searching "snipe lint" (and "snipelint", "snipe") on the VS Code Marketplace, on the website and inside VS Code, shows this extension, ideally first. Know why it doesn't today, and what changes make it do so.

## What we know today

- Listing: publisher `snipe`, name `snipe-vscode`, display name "snipe - Rules for AI Agents: Lint, Format, Spell", `preview: true`, version 0.6.4, categories Linters and Formatters (`packaging/vscode/package.json`).
- `keywords` holds languages and "linter"/"formatter", but not `snipe`, `snipelint` or `lint`. The npm and PyPI name is `snipelint`.
- W-95 notes the id SR-EDITOR names is `snipe.snipe`; the manifest's name is `snipe-vscode`. Check which id is live.

## Definition of done

| DoD | what | state |
|---|---|---|
| 1 · finding | the cause, with evidence (screenshots or API responses) | ✅ the 0.6.4 listing's name and keywords; fixed by §6, proven by §7 |
| 2 · proposal | a proposal in `work/proposals/` with ranked fixes | ✅ [marketplace-search.md](../proposals/marketplace-search.md) |

## Blockers

None.

## Record affected

No SR affected until the decider picks (then SR-EDITOR, possibly SR-PACKAGES).

## Hazards

- A rename of the extension id strands existing installs; prefer display name and keywords first.

## Closed 2026-12-19

Arpit, 2026-12-19 (voice): *"for the research one, let's research and tell me whether now it ranks up or not. Because we have published the version."* It does: see the proposal's §7. Publisher domain verification and the social image stay the decider's own, by hand, and are not needed for the ranking.
