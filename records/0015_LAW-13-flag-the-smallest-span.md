---
type: Standing Record
kind: law
name: SR-LAW-13
title: "SR-LAW-13 (0015) — L13 — flag the smallest span"
description: "Every diagnostic highlights only the smallest span that has the problem; separate spots are separate diagnostics; a whole-document range is never drawn."
status: accepted
date: 2026-12-16
feature: "what a diagnostic highlights"
owns: []
laws: [L0, L4, L12, L13]
timestamp: 2026-12-16T04:20:00Z
content_sha: ""
ratifies: "Arpit, 2026-12-16 (voice): I don't want the whole file to be flagged. I just want particular lines or just a smallest section whatever has the error to be highlighted … create a separate law for what gets highlighted."
---

# SR-LAW-13 — L13 — flag the smallest span

## §1 — For humans

**The law (L13).**

> **snipe highlights only what is wrong.** Each diagnostic points at the **smallest span** that has the problem: a token, an expression, a line or a block, never more. **Separate spots are separate diagnostics.** A problem that truly belongs to the whole file gets **one marker on line 1 with no underline**. A range that covers the whole document is never drawn.

**Ruled by Arpit, 2026-12-16 (voice):** *"I don't want the whole file to be flagged. I just want particular lines or just a smallest section whatever has the error to be highlighted."*

**Why it exists.** When the whole file is underlined, every line looks wrong, every other warning is buried, and the reader can't see where to look. A tight highlight is the first half of "what's off" ([L12](0014_LAW-12-every-message-explains-itself.md)): the eye goes straight to the spot.

**Before and after, for an unformatted file:**

| | Before | After |
|---|---|---|
| Highlighted | Every line of the file | Lines 6–7, lines 9–10 and line 17, each separately |
| Diagnostics | 1 | 3, one per region |
| Fix offered | Format file | Format this region · Format file |

```mermaid
flowchart LR
    P["a problem"] --> S{"its extent"}
    S -->|"token / expression"| T["that token"]
    S -->|"lines / block"| L["those lines"]
    S -->|"several spots"| M["one diagnostic per spot"]
    S -->|"truly file-wide"| F["marker on line 1, no underline"]
```

<details>
<summary><b>ASCII twin</b></summary>

```text
   problem --> extent --+-- token / expression : that token
                        +-- lines / block      : those lines
                        +-- several spots      : one diagnostic each
                        +-- truly file-wide    : line 1 marker, no underline
```

</details>

---

## §2 — For agents

### Context

`format/unformatted` reported one diagnostic whose range was the entire document, so the editor drew a squiggle under every line. Readers could not tell what was wrong or where, and every other diagnostic in the file was hidden under it. Which span a diagnostic covers is a separate question from what its message says ([L12](0014_LAW-12-every-message-explains-itself.md)), so it has its own law.

### Decision

1. **The range is the smallest span that contains the problem**, in this order of preference: token → expression → line → block of lines. A rule never reports a wider range than its match.
2. **Separate spots are separate diagnostics.** Two problems separated by at least one line that is fine are two diagnostics, each with its own range and its own [L12](0014_LAW-12-every-message-explains-itself.md) message. Adjacent problem lines form one region.
3. **File-wide findings are declared, and drawn small.**
   - Only a rule with `file_wide: true` in its frontmatter may report a file-wide finding (a wrong encoding, say; a missing final newline is *not* one: it has a position). (**Ruled by Arpit, 2026-12-18** (W-202): *"Yes to both."* — `file_wide: true` in place of `scope: file`, since `scope:` already says per-file against project ([SR-RULE-FORMAT](0112_rule-format.md)).)
   - Such a finding is anchored at line 1, column 1, with an empty range, so the editor shows a marker and no underline.
4. **A whole-document range is never emitted.** The engine refuses to emit a diagnostic whose range covers the whole file; it is a bug in the rule and is reported as an engine error (exit code 2).
5. **The formatter reports by region.** `format/unformatted` emits one diagnostic per hunk of its diff against the formatted output (contiguous changed lines, zero context lines). Each diagnostic covers only that hunk's lines in the current file.
6. **Each diagnostic's fix touches only its own range** ([L4](0006_LAW-4-every-rule-has-a-fix.md) decision 10). The formatter therefore offers two fixes on every region: **Format this region** (that hunk only) and **Format file** (every hunk). The region fix is verified like any fix (L4 decision 9); if a hunk can't be applied alone, that diagnostic offers only Format file.
7. **The same range in every output.** Text output prints `line:col–line:col`; JSON and MCP carry `range`; SARIF carries `region`; LSP carries `range`. No output widens it.
8. **`snipe test` proves the ranges.** For every `Don't` example, each diagnostic's range must lie within the lines that differ from the paired `Do` example, and two separated differences must produce two diagnostics. A finding on a line the `Do` leaves alone, where the `Do` only adds a line elsewhere (an import at the top, a definition first), is not too wide and passes. A rule narrows its range with `at:` ([SR-RULE-FORMAT](0112_rule-format.md) decision 3g). **Ruled by Arpit, 2026-12-18** (W-202): *"Yes to both."* — the check fails, not warns, once the 205 wider rules are retuned (one pack per session); until then it warns. **Built 2026-12-19 (W-202):** the lines that differ are a line-level longest common subsequence of `Don't` and `Do`, so a `Do` that only adds lines leaves every `Don't` line alone and its findings pass; `at:` is built and 65 rules use it. Left: 110 `match:` rules (62 flag one comment or string token whose problem is one line inside it, which no capture can narrow), 87 native rules and 3 graph rules; 474 warnings. **Ruled by Arpit, 2026-12-20** (W-202, decision card: *"Let one-line findings pass"*): **a finding on one line passes wherever it is**, even when the `Do` changes a different line — it is already small, and such a finding usually names the class or function the `Do` adds to. **Built 2026-12-20.** **Ruled by Arpit, 2026-12-20** (decision card: *"Add a regex span to at:"*): a rule flagging one line inside a comment or string narrows with `at:`'s `regex:` (SR-RULE-FORMAT decision 3g); built the same day for the 31 JSDoc rules and `react/jsx-no-comment-textnodes`, and `js/jsdoc-check-examples` flags the line of the example's first syntax error. **Built 2026-12-20 (W-202 closed):** the last 50 rules narrowed the same way; every first-party rule passes, and the check **fails** (`snipe test` exits non-zero). The second clause — two separated differences give two diagnostics — is not built (B-088).

#### How L13 is enforced

- Engine: decision 4, on every run.
- Rule loader: decision 3 (`file_wide: true` is the only way to report file-wide).
- `snipe test`: decisions 1, 2 and 8, in CI over every first-party and local rule.
- Output schema test: decision 7, every format.

### Consequences

- **A badly formatted file shows several small warnings** instead of one big one, each on the lines that actually change.
- **The formatter must compute its diff by hunk**, not just compare equal or not. That cost is accepted.
- **Region fixes add a code action per diagnostic** and a verification per hunk.
- **Built 2026-12-16 (W-202), in part.** Decision 5 and 6: `format/unformatted` is one finding per hunk of a line diff (`similar`, D-21, now also in `snipe-engine`), on that hunk's lines; the LSP offers *Format this region* and *Format file*; on Python, YAML and Markdown a hunk is applied alone only if the formatter then reaches the same text (else only *Format file*, note `format-region-unavailable`). Decision 4: a finding whose range covers the whole file **and** more than one top-level node is an engine error (`snipe/internal-error`, exit 2); a file that is one construct is that construct, so it is not refused. Decision 3: `scope: file` is already the default meaning of `scope:` ([SR-RULE-FORMAT](0112_rule-format.md)), so the declaration is a new frontmatter key, **`file_wide: true`**, which draws the finding as an empty range at line 1 (three rules carry it: `js/no-barrel-files`, `js/no-restricted-syntax`, `py/unsorted-imports`). Decision 8: `snipe test` warns (never fails) when a `Don't` finding lies outside the lines that differ from its `Do`. **Audited 2026-12-16:** over all 27 packs the check warns on 324 rules, with no failure — 205 report a whole statement, loop, function or class where the `Do` differs on one line (604 findings), and 119 report one line while the `Do` edits another (an import added, a `@keyframes` defined), which is not too wide. A `snipe` block has no way to name the part of a match to flag, so tightening the 205 waits on the decider's ruling on an `at: $CAPTURE` key and on rewording decision 8 for the 119 (W-202). **Not built:** that key and the retuning; and the "two separated differences give two diagnostics" check.

### Alternatives considered

- **One file-level diagnostic with the diff in the hover:** rejected. The highlight still covers the file, or covers nothing; either way the eye can't find the spot.
- **Highlight the whole file but at `hint` severity:** rejected. Hides the noise without pointing at the problem.
- **Merge regions closer than N lines:** rejected. N is a tuning knob with no right value; "separated by a clean line" is exact and deterministic.

### Reference (required)

- [SR-LAW-12](0014_LAW-12-every-message-explains-itself.md): the message each highlighted span carries.
- [SR-LAW-4](0006_LAW-4-every-rule-has-a-fix.md) decisions 9 and 10: fix verification and fixes touching only their own ranges.
- [SR-FORMATTER](0105_formatter.md): the formatter whose diff is reported by hunk.
- [SR-EDITOR](0114_editor.md): the LSP ranges and code actions.
- The decider's ruling of 2026-12-16, quoted in `ratifies:`.

### Veto condition

**Reopen this decision if:** any rule without `file_wide: true` can report a finding with no position, or the engine emits a range covering a whole file.

**How to check it:** `grep -rlE '^file_wide: true' packs/*/rules .snipe/rules 2>/dev/null   # every file listed reports only true file-wide findings`

---

## References

*Every source this record cites, gathered in one place. An archived document is never listed here.*

**Records** — [SR-LAW-4](0006_LAW-4-every-rule-has-a-fix.md) · [SR-LAW-12](0014_LAW-12-every-message-explains-itself.md) · [SR-FORMATTER](0105_formatter.md) · [SR-EDITOR](0114_editor.md)
