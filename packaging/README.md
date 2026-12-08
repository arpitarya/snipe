# snipe

**Your team's rules, enforced on every AI edit.** Deterministic: no AI in the
engine — the same verdict in CI, the editor and pre-commit, with or without an
agent.

A linter and formatter whose rules are Markdown files — for JavaScript,
TypeScript, Python, JSON, YAML, TOML, Markdown, CSS and HTML, alone or mixed.

**One engine, two registries, identical output.** The same native binary ships
as `snipelint` on npm and on PyPI; neither needs the other.

## Install

| your repo | engine | rules for its languages |
|---|---|---|
| Node | `npm i -D snipelint` | `npx snipelint init` adds the `@snipelint/rules-*` packs |
| Python | `uv add --dev snipelint` or `pip install snipelint` | `snipe init` adds the `snipelint-rules-*` packs |

`snipe` installed alone lints nothing until a rule pack is installed — it
says so (`snipe/no-rules`).

**Agent files** — skills, steering, instructions, hooks and MCP registration for
Claude Code, Cowork, Copilot, Codex and Kiro — are a package of their own, at
snipe's exact version: `npm i -D @snipelint/skills` or `pip install snipelint-skills`.
`snipe init --agents` installs it; `snipe sync-agents` needs it.

**Rule packs** — each registry carries the packs its users install:

<!-- docs-sync:registries -->

| registry | named | packs |
|---|---|---|
| npm | `@snipelint/rules-<name>` | `js` · `ts` · `react` · `node` · `stencil` · `html` · `css` · `scss` · `css-modules` · `data` · `tanstack-query` · `redux-toolkit` · `security-js` · `security-ts` · `security-html` · `spell` · `deps` · `nextjs` · `testing` · `tailwind` |
| PyPI | `snipelint-rules-<name>` | `js` · `react` · `html` · `css` · `scss` · `python` · `data` · `security-js` · `security-html` · `security-python` · `spell` · `deps` · `django` · `fastapi` · `airflow` · `numpy` · `pandas` · `tailwind` |

<!-- /docs-sync:registries -->

## Use

```bash
snipe check            # lint the project
snipe fix              # apply the safe fixes
snipe check --format json
```

**Programmatic API** — runs the bundled binary and returns its JSON report:

```js
import { check, fix, format, rulesFor } from "snipelint";
const report = check(["src"]);
const rules = rulesFor("src/app.ts");
```

```python
import snipe
report = snipe.check(["src"])
rules = snipe.rules_for("app/main.py")
```

| npm | Python | what it returns |
|---|---|---|
| `check(paths, options)` | `check(paths, …)` | `snipe check --format json` |
| `fix(paths, options)` | `fix(paths, …)` | `snipe fix --format json`; `unsafe`, `dryRun` / `dry_run` |
| `format(paths, options)` | `format(paths, …)` | `snipe format --format json`; `check` writes nothing |
| `rulesFor(path)` | `rules_for(path)` | the rules that apply to one file, as `snipe rules --for` lists them |
| `binaryPath()`, `platformKey()` | `binary_path()` | the bundled binary, and the platform key it was chosen by |

## Platforms

macOS arm64 and x64 · Linux x64 and arm64, glibc and musl · Windows x64 and
arm64. Any other platform fails with an error naming these — snipe never
compiles from source at install time.

## Licence

MIT — <https://github.com/arpitarya/snipe>
