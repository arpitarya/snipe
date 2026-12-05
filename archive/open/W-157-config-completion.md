---
type: Handoff
name: W-157
description: "Arpit, 2026-10-30: autocomplete and live checks in snipe.toml — keys, real rule ids from the installed packs, presets, severities, options, the down-only fix key — from snipe's own language server."
item: W-157
filed: 2026-10-30
filed_by: "Arpit (Claude app, Opus 5.5)"
updated: 2026-10-31
updated_by: "Claude Code (Opus 5.5)"
ball: done
---

# W-157 — snipe completes and checks its own `snipe.toml` as you type

## At a glance

| step | what we do | what it gives us | state |
|---|---|---|---|
| 1 | The extension registers `snipe.schema.json` for `snipe.toml`, and `init` writes the `#:schema` line | keys and values complete today, through Even Better TOML | ✅ |
| 2 | The language server opens `snipe.toml` itself: completions from the installed packs | real rule ids, presets, options; nothing a fixed schema can't know | ✅ |
| 3 | The config loader's errors appear as you type, with "did you mean" quick fixes | a typo is red before the run, not at exit 2 | ✅ |

**Arpit, 2026-10-30 (voice):** *"Is there a way whosoever is using it can get suggestions that, okay, this is the property you can add … this is the value that you should use … like autocomplete."* On the language server reading its own config: *"I would love that. Snipe could look into even its own snipe.toml file."*

**Model:** Sonnet: each completion source and error has a test, and the LSP already serves completions and diagnostics for code.

## Goal

Writing `snipe.toml` is as guided as writing code: every key, rule id, preset, severity, option and `fix` value is offered from what is actually installed, and every config error shows at the line while typing.

## Definition of done

| DoD | what | state |
|---|---|---|
| 1 · schema now | the extension contributes `snipe.schema.json` for `snipe.toml` (Even Better TOML's `tomlValidation` contribution; check it before relying on it); `snipe init`'s template writes `#:schema ./node_modules/snipelint/snipe.schema.json`, or the PyPI path, by registry (L10) | ✅ |
| 2 · the server opens it | the LSP handles `snipe.toml`, `[tool.snipe]` in `pyproject.toml` and `"snipe"` in `package.json` (SR-CONFIG's three homes) | ✅ |
| 3 · completions | section and key names from the schema; rule ids in `[rules]` and scope `rules` from the loaded packs and `.snipe/rules`; `snipe:<ns>/<preset>` in `extends` from the installed packs; severities; a rule's `options` keys and enum values from its frontmatter; `fix` offering only the rule's rung and below (SR-LAW-4 decision 16); scope names in `[scope.<name>]` from the presets' scopes | ✅ |
| 4 · hover | a rule id shows its title, fix rung, pack and version, and the link to its page; a key shows its schema description | ✅ |
| 5 · live errors | every config load error (SR-CONFIG: unknown key, wrong type, unknown rule, missing pack, root-only key in a nested config, a raised `fix`) is a diagnostic at its line, with a "did you mean" quick fix where the loader has one | ✅ |
| 6 · no drift | completions and errors come from the same loader and pack search the run uses (SR-PACK-LOOKUP), never a second list | ✅ |

## Blockers

None. DoD 3's `fix` values wait on W-156 A6.

## Record affected

SR-EDITOR (the server handles the config files: a new decision); SR-CONFIG (the `#:schema` line in `init`'s template); SR-LAW-10 (the template change).

## Hazards

- **TOML positions.** Completion needs the cursor's table path, even in a half-typed file that doesn't parse. Use a tolerant read, not the strict loader.
- **Three homes.** In `pyproject.toml` and `package.json`, offer snipe's keys only inside its own table or object.
- **Missing packs.** If a pack isn't installed, its rule ids can't be completed. Say so in the completion list's detail; don't guess ids.

## Reference

- `packaging/vscode/package.json`: no schema contribution today.
- `crates/snipe-lsp/src/`: the server, which handles code files only today.
- `templates/init/snipe.toml`: no `#:schema` line.
- [SR-CONFIG](../../records/0110_config.md) §1: its own example already starts with `#:schema`.

## Outcome (2026-10-31, closed)

All six DoD rows built; SR-EDITOR decision 9 is the spec.

- **Step 1:** `templates/init/snipe.toml` opens with `#:schema {{schema}}`: `./node_modules/snipelint/snipe.schema.json` from npm, `https://raw.githubusercontent.com/arpitarya/snipe/v<version>/crates/snipe-config/snipe.schema.json` from PyPI (the wheel holds no schema and its path names the Python version). The extension contributes `tomlValidation` for `snipe.toml`. **Checked before relying on it:** Even Better TOML reads `contributes.tomlValidation` from every extension (`fileMatch`, `regexMatch`, `url`) and hands `url` to its server unresolved, so the URL is absolute, at the release tag; `scripts/version.py` writes and checks its version.
- **Steps 2–3:** `crates/snipe-lsp/src/config.rs` — a tolerant scan of the cursor's place; completions from the schema, from `snipe_engine::pack_search` (the run's own search; the engine's `from_config` now calls it) and the loaded rule set; hovers; every load error of the text as typed through `snipe_config::find_config_with` and `Project::from_config`, at what it names, with *Change to `x`* for the loader's "did you mean". `fix` completes the rule's rung and below; the key itself waits on W-156 A6 adding it to the schema, after which it completes with no change here.
- **Tests:** `crates/snipe-lsp/tests/unit/config.rs` (8), `crates/snipe-cli/tests/commands.rs` init (the `#:schema` line, both registries).

### For Arpit — SchemaStore, prepared, not submitted

Registering the schema with SchemaStore makes every TOML/JSON editor (Even Better TOML, taplo, JetBrains, VS Code's JSON) find it for `snipe.toml` with no `#:schema` line and no extension. Outward-facing, so not sent. The entry for `src/api/json/catalog.json` in `SchemaStore/schemastore`:

```json
{
  "name": "snipe",
  "description": "snipe configuration: snipe.toml",
  "fileMatch": ["snipe.toml"],
  "url": "https://raw.githubusercontent.com/arpitarya/snipe/main/crates/snipe-config/snipe.schema.json"
}
```

A second, optional PR: `"snipe": { "$ref": "https://raw.githubusercontent.com/arpitarya/snipe/main/crates/snipe-config/snipe.schema.json" }` under `properties.tool.properties` of SchemaStore's `pyproject.json`, for `[tool.snipe]`.
