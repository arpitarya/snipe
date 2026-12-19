---
type: Standing Record
kind: law
name: SR-LAW-12
title: "SR-LAW-12 (0014) — L12 — every message explains itself"
description: "Every diagnostic message says what is off, what the actual issue is, and what happens when it is fixed. A rule whose message lacks any of the three does not load."
status: accepted
date: 2026-12-16
feature: "the three-part diagnostic message"
owns: []
laws: [L0, L4, L5, L12, L13]
timestamp: 2026-12-16T04:10:00Z
content_sha: ""
ratifies: "Arpit, 2026-12-16 (voice): let's write a law that all the error messages should contain what's off, what is the actual issue, and what happens if you fix it. All the message should contain these, all the rules, everything in spine lint should follow this convention. We'll create a law for this."
---

# SR-LAW-12 — L12 — every message explains itself

## §1 — For humans

**The law (L12).**

> **Every message snipe shows answers three questions:** **what's off** (here, specifically: which lines, how many, which names), **what the actual issue is** (the real problem, not a restatement of the rule's title), and **what happens if you fix it** (what changes, what stays the same, whether behaviour can change). This holds for every rule, every adapter finding, the formatter and the engine's own errors, in every output. A rule whose message is missing any of the three is refused at load.

**Ruled by Arpit, 2026-12-16 (voice):** *"All the error messages should contain what's off, what is the actual issue, and what happens if you fix it. All the rules, everything … should follow this convention."*

**Why it exists.** "The file is not formatted" tells you that something is wrong, not what or why, and not what the fix will do. A person has to run the fix blind or go and diff the file. An agent guesses. A message that names the spot, the cause and the effect of the fix can be acted on straight away, and trusted.

**The three parts:**

| Part | Answers | Bad | Good |
|---|---|---|---|
| `what` | What's off, and where | "File is not formatted" | "Lines 6–7 differ from the formatter's output" |
| `why` | The actual issue | "Formatting is required" | "List items are indented 4 spaces; expected 2" |
| `after_fix` | What fixing it does | "Run `snipe format`" | "Layout only; the content means exactly the same" |

```mermaid
flowchart LR
    D["a diagnostic"] --> W["what: the spot, specifically"]
    D --> Y["why: the real issue"]
    D --> A["after_fix: what the fix changes, and what it doesn't"]
```

<details>
<summary><b>ASCII twin</b></summary>

```text
   diagnostic --+-- what      : the spot, specifically
                +-- why       : the real issue
                +-- after_fix : what the fix changes, and what it doesn't
```

</details>

---

## §2 — For agents

### Context

Diagnostics like "The file is not formatted; `snipe format` formats it" restate the rule's name. They give no location detail, no cause and no account of the fix's effect. A reader can't judge the fix without running it, and an agent can't explain what it is about to change. [L4](0006_LAW-4-every-rule-has-a-fix.md) guarantees every diagnostic carries a fix; L12 guarantees the reader understands the finding and that fix before applying it.

### Decision

1. **A rule's `message:` has three required parts**: `what`, `why` and `after_fix`. Each is a template filled from the match with [SR-RULE-FORMAT](0112_rule-format.md)'s `$CAPTURE` interpolation (`$NAME`, `$PATH`, `$KEY`, `$VALUE`, …). A missing or empty part refuses the rule at load (exit code 2).
2. **`what` is specific.** It names the location and the concrete finding: line range, count, symbol, key or value. A `what` that renders identically for every match of the rule is a bug in the rule; `snipe test` fails it (decision 6).
3. **`why` states the actual issue**, not the rule's title reworded. Where a finding has several causes (for example the formatter's differences), `why` names the main ones found in *this* match.
4. **`after_fix` states the effect of the fix and matches its rung** ([L4](0006_LAW-4-every-rule-has-a-fix.md)):
   - `auto`: what changes and that behaviour does not ("layout only; meaning unchanged").
   - `suggest`: what changes and what behaviour may change, so the reader knows what they are accepting.
   - `manual`: what the reader will need to decide or touch, and what the result will be.
5. **Every output carries all three.**
   - Text and agent output: one line — `<what> — <why>. Fixing: <after_fix>.`
   - JSON, SARIF, MCP: three separate fields, plus the joined line as `message`.
   - LSP: the diagnostic message is the three parts on three lines (`what`, then `Why:`, then `After fix:`), which the editor shows as-is. snipe's hover card below it adds only the badges, the diff and the actions, and **never repeats** the message.
6. **`snipe test` proves the messages.** For every `Don't` example, it renders the message and fails if:
   - any part is empty or has an unfilled interpolation;
   - `what` is the same text for two examples that differ in the finding;
   - `why` equals the rule title or `what`.
7. **Adapter findings** (oxlint, Ruff, stylelint, html-validate) are mapped onto the three parts: the tool's message and location become `what`, the tool's rule summary becomes `why`, and `after_fix` comes from the mapped rung (L4 decision 14). Where the tool gives no summary, the adapter's mapping table supplies one; a mapping with none is refused.
8. **The formatter obeys L12 too.** For each changed region ([L13](0015_LAW-13-flag-the-smallest-span.md) decides the regions), `format/unformatted` gives the lines that differ (`what`), the kinds of difference in that region, such as indentation, quotes, wrapping or trailing whitespace (`why`), and that the change is layout only (`after_fix`). The hover shows that region's change as a short diff.
9. **The engine's own errors obey L12** (config errors, load refusals, crashes reported to the user): what failed, why, and what the suggested action will do.
10. **No model writes the message** ([L5](0007_LAW-5-no-model-in-the-engine.md)). Messages are templates filled deterministically from the match; the same input always gives the same text.
11. **What a message highlights is not this law's subject.** The span each diagnostic covers is ruled by [L13](0015_LAW-13-flag-the-smallest-span.md).

#### How L12 is enforced

- Rule loader: decision 1.
- `snipe test`: decisions 2, 3 and 6, run in CI over every first-party and local rule.
- Adapter mapping check: decision 7, at load.
- Output schema test: decision 5, every format.

### Consequences

- **Every existing rule needs its message rewritten** into the three parts before it loads. That is a one-time migration across the first-party packs and the adapter mappings.
- **Messages get longer.** The joined line stays one line; detail lives in the structured fields and the hover card.
- **The formatter must name the kinds of difference in each region** (indentation, quotes, wrapping, …) instead of a yes/no. That cost is accepted.
- **Built 2026-12-16 (W-200, closed).** Decision 1: the loader takes `message:` as a mapping of `what`, `why` and `after_fix` and refuses a missing or empty part; a plain string no longer loads: the migration switch `snipe_rules::PLAIN_MESSAGES_ALLOWED` was turned off 2026-12-18 and deleted, with the plain form, 2026-12-19 (W-201). Decision 5: `Diagnostic` carries the three parts and `message` is their joined line; JSON has `what`/`why`/`after_fix` beside `message`, SARIF `properties.what`/`why`/`afterFix`, the LSP message is three lines and the hover card no longer says it again; the text, agent and CI formats print the joined line. Decisions 6 (`snipe test`: empty part, unfilled `$CAPTURE`, `why` equal to the title or `what`, and `what` identical across `Don't` examples that differ; on every rule, native ones included, since 2026-12-19), 7 (an adapter's `why` falls back on its manifest's, which must exist), 8 (`format/unformatted`) and 9. Decision 9 is built in the types: `ConfigError`, `LoadError` and `EngineError::Usage` have no constructor with fewer than three parts, the CLI's `fail` takes only an error that already has them (a bare string does not compile), and the MCP server's argument errors say it too; `laws.rs` runs a bad config, a bad rule and a wrong command through the binary. A string that comes up from a library crate (the baseline reader, the deps registry code, the migrate readers) is given its three parts where the command takes it, with that command's reason, not the library's. **Built 2026-12-18 (W-201, in part):** the 1,952 pattern, graph and target rules of the 27 packs carry the three parts and the veto command below prints nothing; 312 of them name the spot by `$$LINE` (the line the match starts on) because their match has nothing short to capture. **Built 2026-12-19 (W-201, closed):** the 1,023 `native:` rules carry `why` and `after_fix` in their `message:` and the engine's text is their `what` ([SR-RULE-FORMAT](0112_rule-format.md) decision 3); five natives whose text was the same for different findings now name the spot (`js/max-lines`, `js/jsdoc-type-formatting`, `js/prefer-get-or-insert-computed`, `react/no-context`, `react/error-boundaries`). Every first-party rule's finding now has the three parts.

### Alternatives considered

- **A style guide for messages, not a law:** rejected. Guidance without a load-time check drifts; "File is not formatted" shipped under exactly that.
- **One free-text message, reviewed by people:** rejected. Not checkable by a command, and reviewers miss a missing `after_fix`.
- **Put the explanation only on the rule page:** rejected. The reader acts from the hover or the CLI line; the explanation has to be where they act.

### Reference (required)

- [SR-LAW-4](0006_LAW-4-every-rule-has-a-fix.md) decision 8: the fields every diagnostic already carries, which L12 extends.
- [SR-RULE-FORMAT](0112_rule-format.md): the rule frontmatter schema and interpolation the `message:` block uses.
- [SR-EDITOR](0114_editor.md): the hover card under the diagnostic message.
- [SR-LAW-13](0015_LAW-13-flag-the-smallest-span.md): the span each message is attached to.
- The decider's ruling of 2026-12-16, quoted in `ratifies:`.

### Veto condition

**Reopen this decision if:** any rule in a first-party pack or under `.snipe/rules` has a `message:` without all three of `what`, `why` and `after_fix`.

**How to check it:** `for f in $(grep -rl '^message:' packs/*/rules .snipe/rules 2>/dev/null); do for k in what why after_fix; do grep -qE "^\s+$k:" "$f" || echo "$f missing $k"; done; done   # prints nothing`

---

## References

*Every source this record cites, gathered in one place. An archived document is never listed here.*

**Records** — [SR-LAW-4](0006_LAW-4-every-rule-has-a-fix.md) · [SR-LAW-5](0007_LAW-5-no-model-in-the-engine.md) · [SR-LAW-13](0015_LAW-13-flag-the-smallest-span.md) · [SR-RULE-FORMAT](0112_rule-format.md) · [SR-EDITOR](0114_editor.md)
