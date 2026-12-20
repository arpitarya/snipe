---
type: Standing Record
kind: component
name: SR-EDITOR
title: "SR-EDITOR (0114) — the editor: an LSP server in the binary and a thin VS Code extension"
description: "snipe serves the Language Server Protocol from its own binary (diagnostics, quick fixes, formatting, rule hovers) and ships a thin VS Code extension — also on Open VSX for Kiro and Cursor — that prefers the project's own snipe."
status: accepted
date: 2026-10-18
feature: "editor integration"
owns:
  - crates/snipe-lsp
  - packaging/vscode
laws: [L0, L3, L5, L6, L7, L8]
timestamp: 2026-12-20T08:00:00Z
content_sha: ""
---

# SR-EDITOR — the editor: an LSP server in the binary and a thin VS Code extension

## §1 — For humans

**The decision in one line.** The editor experience is **`snipe lsp`**, a language server inside the same binary, plus a **thin VS Code extension** that only starts it and adds commands. Any LSP-capable editor (Neovim, Zed, Helix, JetBrains via LSP4IJ) works with the server alone.

| The editor shows | Comes from |
|---|---|
| Underlined problems, as you type | LSP diagnostics: file rules on edit, project rules on save |
| Quick fixes | LSP code actions: `auto` and `suggest` fixes, "Explain rule", "Ignore here with reason" |
| Format document / selection, format on save | LSP formatting ([SR-FORMATTER](0105_formatter.md)) |
| Rule docs on hover | the rule file's summary, Why and Do/Don't ([SR-RULE-FORMAT](0112_rule-format.md)) |
| Completion and live errors in `snipe.toml` | the schema, the installed packs and the config loader (decision 9) |

```mermaid
flowchart LR
    VS["VS Code / Kiro / Cursor<br/>extension (thin)"] --> L["snipe lsp (same binary)"]
    NV["Neovim · Zed · Helix · JetBrains"] --> L
    L --> E["engine: lint · format · fix"]
```

<details>
<summary><b>ASCII twin</b></summary>

```text
   VS Code / Kiro / Cursor extension --+
                                       +--> snipe lsp (same binary) --> engine
   Neovim / Zed / Helix / JetBrains  --+
```

</details>

---

## §2 — For agents

### Context

The decider asked for a VS Code extension as well as an LSP. Earlier records named the LSP only in passing (P3).

### Decision

1. **`snipe lsp`** speaks LSP over stdio from the same binary ([SR-PACKAGES](0107_packages.md) decision 2). It is the crate `snipe-lsp` on [`lsp-server`](https://crates.io/crates/lsp-server) (rust-analyzer's scaffold, MIT OR Apache-2.0) and [`lsp-types`](https://crates.io/crates/lsp-types) (MIT) — [L2](0004_LAW-2-foss-dependencies.md). `--stdio` is accepted (editors pass it) and is the only transport.
   - **Positions:** UTF-16 (`positionEncoding: utf-16`), converted from the engine's bytes in one module of the crate ([SR-ARCHITECTURE](0108_architecture.md) decision 13).
   - **Never writes:** fixes and formatting are `WorkspaceEdit`s and `TextEdit`s; the editor writes ([SR-ARCHITECTURE](0108_architecture.md) decision 12). The server's own checks read no cache and write none. The socket `snipe lsp` registers as a warm process, and any `--prefer-warm` command it serves through it (cache included), are [SR-ARCHITECTURE](0108_architecture.md) decision 21's and live in `snipe-cli`, so this crate still opens nothing for writing.
   - **Which project:** the config nearest the file, as `snipe check <file>` finds it; with none, the workspace folder that holds the file.
   - **Diagnostics:** pull and push, with codes linking to rule docs.
   - **Code actions:** `quickfix` for `auto` and `suggest` fixes (`auto` preferred), plus `source.fixAll.snipe` (the text `snipe fix` would write, as one edit, less the `auto` fixes of rules whose `on_edit` is `false` — save leaves those for `snipe fix`, [SR-LAW-4](0006_LAW-4-every-rule-has-a-fix.md) decision 12; their quick fixes are still offered; W-166) and `source.organizeImports` where a rule provides it.
   - **Formatting:** document and range ([SR-FORMATTER](0105_formatter.md)). Document formatting is built: the whole document comes back as one `TextEdit` holding what `snipe format` would write, with no edits when it is already formatted. When the text cannot be formatted the request returns nothing, and `format/failed` is among the document's diagnostics. Range formatting is built: `documentRangeFormattingProvider` is advertised, and the edits are the selection's lines of that same formatting, as [SR-FORMATTER](0105_formatter.md) decision 8 says.
   - **The same findings as `check`:** an editor's unsaved text gets `format/unformatted` as `check` gives it for the file on disk.
   - **Hover:** on a diagnostic: the card of decision 8.
   - **Workspace diagnostics:** for project rules.
   - **Watched files:** config, rules and baseline changes reload live; so does a saved `.editorconfig`, the base layer of the format options ([SR-FORMATTER](0105_formatter.md) decision 5).
2. **Incremental.**
   - An edit re-parses incrementally and re-runs that file's rules.
   - Project rules (the graph) re-run on save, or after 300 ms idle.
   - Everything stays warm in memory, within the tree-cache bound of [SR-ARCHITECTURE](0108_architecture.md) decision 24.
   - **Built (W-15):** incremental sync (`TextDocumentSyncKind::INCREMENTAL`). Each open document keeps its tree as a `DocumentTree`; an edit re-parses through tree-sitter's edit API; a whole-text change, or an edit that moves the byte-order mark, drops the tree; closing the document hands it to the closed files' tree cache of [SR-ARCHITECTURE](0108_architecture.md) decision 24 (its `[lsp] tree_cache` bound), and reopening the same text takes it back. Diagnostics equal a fresh parse's. Graph re-linking waits for project rules in the editor.
   - `lsp_after_edit` is an [L8](0010_LAW-8-performance-budgets.md) budget.
2a. **Plain-text config files (W-136, 2026-10-30):** a finding's copy in a text config file ([L3](0005_LAW-3-languages.md) decision 10, [SR-ARCHITECTURE](0108_architecture.md) decision 15d) is published on **that file's URI**, never on the L3 document checked — so `.nvmrc` shows it, in the Problems panel too, whenever `package.json` is open. An open text config file gets the copies its project's L3 files report into it, as they are on disk (`Project::check_text_config`); it is re-checked on open and save, not per keystroke, and a copy's edits are its quick fix. A text file's diagnostics are the union of what each source found; closing an L3 document withdraws what it found. The extension opens these files by name (a `pattern` in its document selector, any language id) and also activates on `dockerfile`.
3. **Same verdicts as the CLI ([L5](0007_LAW-5-no-model-in-the-engine.md)).** The server calls the same engine functions; the editor never shows a result that `snipe check` wouldn't.

   **Quick fixes per choice (W-156, 2026-10-31).** A `suggest` finding with labelled choices ([L4](0006_LAW-4-every-rule-has-a-fix.md) decision 4) gets one quick fix per choice, titled `Fix <rule>: <label> (suggested; check the result)`, the `default` one preferred.
   - **A person's editor runs the `local` profile** ([SR-CONFIG](0110_config.md) decision 10), whether or not `CI` is set in its environment, unless `SNIPE_PROFILE` names another: its verdicts are `snipe check --profile local`'s.
4. **The VS Code extension `snipe.snipe-vscode`:**
   - **Source:** `packaging/vscode`, TypeScript. **Contents:** an LSP client (`vscode-languageclient`, MIT; its tree is MIT, ISC and, since client 12 on 2026-12-20, BlueOak-1.0.0 for `minimatch` — [L2](0004_LAW-2-foss-dependencies.md) decision 2; client 12 needs VS Code 1.91 or later, so `engines.vscode` is `^1.91.0`), a status-bar item, the look of decision 8, and the commands *Fix all*, *Format*, *Explain rule* (runs `snipe explain`), *Restart server* and *Show output* and *Copy debug info*. Its build and test tools (`typescript`, Apache-2.0; `@types/*`, MIT) are dev-only; `crates/snipe-cli/tests/licences.rs` checks its lockfile.
   - **Settings:** `snipe.enable`, `snipe.path`, `snipe.fixOnSave`, `snipe.formatOnSave`, `snipe.logLevel`, `snipe.trace.server`, and decision 8's `snipe.view.*`, `snipe.sidebar`, `snipe.badges.clean`.
   - **Choosing a binary:**
     1. `snipe.path`;
     2. the workspace's `node_modules/.bin/snipe`;
     3. `.venv/bin/snipe` (or the selected Python interpreter's);
     4. the bundled binary of its platform-specific package.

     The project's own version wins, so the editor agrees with CI.
   - **snipe's own config (W-157):** `contributes.tomlValidation` registers the schema for `snipe.toml` with Even Better TOML, by the release tag's URL (Even Better TOML hands its server the `url` unresolved, so a relative one would not load; `scripts/version.py` writes its version), and the document selector takes `**/snipe.toml` under any language id, since VS Code has no TOML language of its own.
   - **Published to** the VS Code Marketplace and Open VSX, so Kiro, Cursor and VSCodium get it too.
     **Packaged, not yet published (W-95):** CI builds the eight platform `.vsix` files and checks them ([SR-PACKAGES](0107_packages.md) decision 6); the listing waits on the Marketplace publisher `snipe` and the Open VSX namespace `snipe`, which only the decider can create. The README is the listing page, so its links are absolute.
   - **Ruled 2026-10-29, built the same day (W-95): the extension is `snipe.snipe-vscode`** (the decider: *"write the email. You go ahead and write the email and send it out. In the meanwhile, let's go ahead and create the extension under a different name, so at least we can publish it."*). The Marketplace holds the name `snipe` since the 0.2.0 listing was removed, and *"Only Microsoft Marketplace Support can release a deleted extension name"*; Support was asked to release it (email to vsmarketplace@microsoft.com, 2026-10-29). `packaging/vscode/package.json`'s `name` is `snipe-vscode`; the publisher, the commands (`snipe.*`) and the settings (`snipe.*`) are unchanged. If Support releases `snipe`, returning to `snipe.snipe` is a new ruling.
   - **Display name:** `snipe (snipelint) - Rules for AI Agents: Lint, Format, Spell`, and `keywords` that carry `snipe`, `snipelint` and `lint` (W-203; the decider, 2026-12-16: *"Let's implement everything else"* on the search proposal), so a Marketplace search for "snipe lint" or "snipelint" can match. The rest is the decider's 2026-10-29 ruling (W-95): `snipe` alone is taken on the Marketplace; "for AI agents", not "AI-powered": the engine holds no model ([L5](0007_LAW-5-no-model-in-the-engine.md)).
5. **Other editors:** the docs give setup snippets for Neovim (`nvim-lspconfig`), Zed, Helix and JetBrains (LSP4IJ). No other first-party plugins are written.
6. **The repo recommends it.** `snipe init` adds `snipe.snipe-vscode` to `.vscode/extensions.json` ([SR-CONSUMER-LAYOUT](0111_consumer-layout.md)).
7. **The log (W-74).** The output channel is one VS Code `LogOutputChannel` (timestamps and levels, no dependency) carrying the extension's lines and the server's `window/logMessage`s; stdout is the transport, so the server never prints.
   - **Levels:** `snipe.logLevel` is `error`, `warn`, `info` (default) or `debug`. The extension passes it as `initializationOptions.logLevel` and changes it live with `workspace/didChangeConfiguration` (`settings.snipe.logLevel`); the server sends nothing above it. A debug line reaches the channel at its info level behind `[debug]`, so it shows without raising VS Code's own log level. `snipe.trace.server` (the raw protocol) is unchanged.
   - **At `info`:** the extension and VS Code versions, OS and architecture, workspace folders, every binary candidate with its verdict, the one chosen, and the server's version; per project the config and root it loaded and its rule count; per file the project that checks it, or why it gets nothing (no covered language, excluded or outside `include`, enabled languages, a config or project that does not load), each **once per file per reload**; every reload and what caused it. **At `debug`:** one line per check (file, language, rule count, diagnostics, milliseconds) and a request that returned nothing.
   - **Failures are always logged** (`error`): a request (method, file, error), a config or project that does not load (also shown once as a popup), `client.start()` rejecting, the server's exit (code, signal, last stderr lines), *Explain rule* with no binary.
   - **Never source text, never environment variables:** paths, rule ids, counts and timings only. *Copy debug info* puts the versions, binary and its source, the candidates, workspace folders, settings and the last 200 log lines on the clipboard.
8. **How a finding looks (W-137, ruled by the decider 2026-10-30; the design of record is [`docs/design/editor/`](../docs/design/editor/README.md)).** The server names each finding; it judges nothing new.
   - **One `data` shape** on every published diagnostic (`crates/snipe-lsp/src/card.rs`): `fix`, `source`, `rule`, `kind`, `view`, `title`, `badge`, and when known `grade`, `package`, `version`, `safe`, `latest`, `advisories`, `more`, `due`, `days`, `ticket`, `tag`, `flag`, `owner`, `baseline`, `ignored`, `fixable`, and `facts` (the rule's own `data`, verbatim). `kind` is one of `vulnerable`, `deprecated`, `licence`, `outdated`, `runtime`, `scan`, `expired`, `due`, `ticket`, `flag`, `flag-expired`, `focused`, `skipped`, `complexity`, `ownership`, `security`, `code`; `view` is `manifest` (any finding in `package.json`, `pyproject.toml`, their lockfiles, `.nvmrc`, `.node-version`, `.python-version`, `.tool-versions`), `marker` (TODO/FIXME/HACK/SKIP comments, skipped tests) or `code`. The facts come from the rule's `data` first, then from its message's words; a rule the mapping does not know is `code`, so a new rule never breaks the editor. `baseline` is the project's baseline holding the finding; `ignored` is a live `.snipeignore` line exempting it ([SR-BASELINE](0104_baseline-and-deprecations.md) decision 12), and the editor shows it as it shows a baseline finding (dotted grey, a hint, the card's `.snipeignore` chip); `days` counts from the as-of date (never the clock).
   - **The hover card** (board K): a plain title, the severity (a vulnerability's grade) and fix chips (`one-click fix`, `needs your call`, `baseline`), one sentence on why (the finding's own words for a fact-bearing kind, the rule's Why for code), an example — the fix's line before → after, the facts as rows (safe version, latest, ticket, due, owner) or the rule's first Don't/Do — and a meta line (rule id, CWE, new or in the baseline, fix class). Portable markdown; the VS Code extension adds the icon and the action links.
   - **Inlay hints:** at the end of each line holding a `manifest` or `marker` finding, its badge (the most severe first); `latest` beside a dependency no finding is on whose requirement names the latest version in the committed `.snipe/deps-snapshot.json` (read, never written). Never on `code` findings.
   - **CodeLens, manifests only:** a summary over the first finding's line (`snipe · 2 vulnerable · 1 deprecated · 2 outdated · 2 up to date`; the summary's command is empty) and the bulk fixes `Fix vulnerable (n)` and `Update minor and patch (n)`, which run `snipe.applyFixes [uri, kinds, grades]` (`executeCommandProvider`): every `auto`/`suggest` fix of those kinds as one `workspace/applyEdit` the editor applies — overlapping edits after the first wait for the next run.
   - **The extension draws it (VS Code and its forks), from the `data` alone** (`packaging/vscode/src/findings.ts` maps it, unit-tested; `decorations.ts`, `sidebar.ts`, `status.ts`, `actions.ts` draw it with the VS Code API — no UI library, [L11](0013_LAW-11-dependencies.md)). **Three settings, each `squiggles` or `badges`:** `snipe.view.code` (default `squiggles`), `snipe.view.manifests` (default `badges`), `snipe.view.markers` (default `badges`); and `snipe.sidebar` (default on), `snipe.badges.clean` (`latest`, default on).
     - **Squiggles:** the severity's own line; a finding snipe fixes on save (`snipe.fixOnSave` on, an `auto` fix) is drawn green and one the baseline holds dotted grey — each becomes a hint for the editor, so it leaves the Problems panel and its own squiggle. No glyph, tint, badge or CodeLens on code drawn as squiggles; the card shows only while the pointer is on the finding.
     - **Badges:** per line, its worst finding's glyph in the gutter (shield, circle-slash, arrow-up, check, clock, flag, target, pause, warning, person), a tint on error and warning lines, and the badge's words at the line's end; `latest` from the server's `clean` inlay hints; in markers, chips on the tag, the ticket and the date (late chips when the marker is expired or has no ticket). The server's inlay hints are not drawn twice; the summary CodeLens shows while manifests are badges.
     - **The card's foot:** an icon before the title and one primary action, then plain links — *Apply fix* / *Change to x* (the server's quick fix), *Ask agent to fix* (the editor's chat, else the clipboard), *Fix now* and *Stop fixing on save*, *Change date…*, *Add ticket…*, *Add reason…* (a `SKIP(ticket, date): why` line above), *Open the manifest*, *Open flags.toml*, *Pick a branch…* (the quick-fix menu), *Refresh* (`snipe deps refresh` in a terminal the person sees), *Rule page* (*Explain rule*), *Ignore with expiry…* (a dated `snipe-ignore` line above, or for a manifest a `[deps] ignore` entry ([SR-RULE-PACKS](0101_rule-packs.md)) on the clipboard). The markdown trusts those commands and no other. **Not built, as ruled:** a pop-up notification ("Fix both").
     - **The sidebar** `snipe.findings` in the `snipe` activity-bar container: Dependencies (Vulnerable, Deprecated, Licence denied, Outdated, Runtime mismatch), Deadlines (Expired, Due soon, Missing ticket), Tests (Focused, Skipped with no reason), Ownership; above them, while a `scan` finding is published, the banner *Scan incomplete* with *Refresh* and *Turn ⟨source⟩ off*. It lists what the server has published — the open files, and each workspace folder's `package.json` and `pyproject.toml`, which the extension opens without showing.
     - **The status bar and the tabs:** `$(shield) n vulnerable`, `$(arrow-up) n outdated`, `$(clock) n expired · n due`, and `snipe · scan incomplete` on the warning background; a `FileDecorationProvider` gives a file's count and its worst colour.
     - **Colours** are `contributes.colors` (`snipe.squiggle*`, `snipe.badge*`, `snipe.row*`, `snipe.chip*`, `snipe.file*`) with dark, light and both high-contrast defaults; badges always carry words. The gutter glyphs are images, so they carry the Dark+ and Light+ values of those colours.
     - **Repainting:** from the latest published diagnostics, visible editors only.

9. **The server completes and checks snipe's own config** (W-157, the decider 2026-10-30: *"Snipe could look into even its own snipe.toml file."*). `crates/snipe-lsp/src/config.rs`.
   - **Which files:** the three homes of [SR-CONFIG](0110_config.md) decision 1 — `snipe.toml`; `pyproject.toml` and `package.json` only inside `[tool.snipe]` and `"snipe"`. Completion is advertised with the trigger characters `"` `.` `[` `/` `:` `=`; anywhere else it returns nothing.
   - **The cursor's place** comes from a tolerant scan of the text before it — the table, the inline tables and arrays it is in, a key, a header or a value — never the loader, so a half-typed file still completes.
   - **Completions:** keys, tables, enums and booleans from `snipe.schema.json`, each with its description and record; in every rule table (`[rules]`, a scope's, a profile's) the rule ids of the installed packs, the local rules and the engine's own, each with title, fix rung and pack; a rule's keys from the schema, its `options` keys and boolean, `extend|replace` and default values from its frontmatter; the top-level `[rules]`'s own `require_reason` key (a boolean, never a rule id — the schema's `rootRules`, [SR-CONFIG](0110_config.md) decision 11c; W-170 made the server recognise that table again after W-158 split it from `rules`); severities; `fix` offering only the rule's own rung and those below it ([SR-LAW-4](0006_LAW-4-every-rule-has-a-fix.md) decision 16); `snipe:<ns>/<preset>` in `extends` from the installed packs; scope names under `[scope.` from the scopes the config's presets ship; `ci` and `local` under `[profile.`. **A first-party pack not installed** is one item, `<ns>/…` or `snipe:<ns>/…`, whose detail is its install command: its ids are never guessed.
   - **Hover:** a rule id shows its title, fix rung, default severity, pack and version, summary and a link to its page; a preset its pack and description; a key its type, description and record. A finding under the cursor keeps its card (decision 8).
   - **Live errors:** on open and every edit, the text as typed goes through the run's own load — `find_config_with` ([SR-CONFIG](0110_config.md) decision 6), then `Project::from_config` — and each error is a diagnostic (`source: snipe config`) at what it names: the parser's `line:column`, a rule loader's line, else the name in backticks the text holds (an unknown key, rule, option, preset or pack; a root-only key in a nested config names its keys). A warning that names something in the file is a warning there. An error of another file shows on the first line with that file's name. The loader's "did you mean `x`?" is a preferred quick fix, *Change to `x`*.
   - **No drift, no second list:** completions come from `snipe_engine::pack_search` — the search the run loads packs through ([SR-ARCHITECTURE](0108_architecture.md) decision 2) — and from the loaded project's rule set when it loads; errors come from the loader. The list of installed packs is built once per project and `extends`, and dropped on every reload.
   - **Tests:** `crates/snipe-lsp/tests/unit/config.rs`. (2026-11-08, W-169: two clippy findings in `config.rs` fixed — `append` for `extend(drain)` and a string compared without an owned copy; no behaviour changed.)

### Consequences

- **A bundled binary makes the extension larger** (one platform per package). The project's own binary is still preferred.
- **Project rules update on save, not per keystroke;** that's the price of keeping `lsp_after_edit` small.
- **2026-11-08 (W-162):** a multi-file fix is offered as one quick fix carrying a `WorkspaceEdit` over every file it touches; save never applies one ([SR-MULTI-FILE-FIXES](0119_multi-file-fixes.md)).

- **Built 2026-12-16.** The LSP message is `what`, `Why:` and `After fix:` on three lines and the hover card no longer repeats it ([L12](0014_LAW-12-every-message-explains-itself.md)); `format/unformatted` is one diagnostic per hunk with the code actions *Format this region* and *Format file* ([L13](0015_LAW-13-flag-the-smallest-span.md)); the VS Code extension reads the parts. (W-200 closed, W-202 built, 2026-12-16)

- **Built 2026-12-18.** The LSP parity test builds its expected text with the three editor lines of [L12](0014_LAW-12-every-message-explains-itself.md). (W-201, 2026-12-18)
- **Built 2026-12-19.** The LSP test's native rule fixture carries `why`/`after_fix` of [L12](0014_LAW-12-every-message-explains-itself.md). (W-201, 2026-12-19)

### Alternatives considered

- **Logic in the extension (TypeScript):** rejected. It would be a second engine and break the CLI/editor parity in decision 3.
- **No extension, LSP only:** rejected. VS Code users expect an installable extension, and binary discovery needs one.
- **A JetBrains-native plugin:** deferred. LSP4IJ covers it.

### Reference (required)

- [Language Server Protocol](https://microsoft.github.io/language-server-protocol/)
- [Open VSX](https://open-vsx.org/): the registry for Kiro, Cursor and VSCodium.
- [SR-ARCHITECTURE](0108_architecture.md) decisions 21–24: the warm-process model.

### Veto condition

**Reopen this decision if:** the editor shows a diagnostic or fix that `snipe check` on the same file doesn't, or the extension contains lint or format logic.

**How to check it:** the LSP parity test (`crates/snipe-lsp/tests/server.rs`: `check` vs LSP over every L3 fixture) and a review of the extension's source size (`W-09`).

---

## References

*Every source this record cites, gathered in one place. An archived document is never listed here.*

**Records** — [SR-FORMATTER](0105_formatter.md) · [SR-PACKAGES](0107_packages.md) · [SR-ARCHITECTURE](0108_architecture.md) · [SR-CONSUMER-LAYOUT](0111_consumer-layout.md) · [SR-RULE-FORMAT](0112_rule-format.md)

**Project docs** — [`docs/DESIGN.md`](../docs/DESIGN.md)
