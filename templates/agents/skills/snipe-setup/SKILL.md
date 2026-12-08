---
name: snipe-setup
description: Set snipe up in a repository — install the engine and the rule packs for the languages present, write the config, wire pre-commit and CI, and add agent files only if asked. Use when the user says "set up snipe", "add snipe to this repo", "add a linter that agents follow", "install snipe", or asks to lint and format a repo with snipe for the first time. Not for a repo that already has a snipe config (use snipe-upgrade or edit the config instead).
---

# snipe-setup — one repo, one config, the right packs

`snipe init` does the detection and writes the files; your job is to run it
with the right flags, finish what it prints, and verify the result.

## 1. Look before you run

- Is there already a config? `snipe.toml`, `[tool.snipe]` in
  `pyproject.toml`, or a `"snipe"` key in `package.json`. If so, stop:
  `init` refuses, and this is not a setup job.
- Which package manager does the repo use? A `package.json` with a lockfile
  (`pnpm-lock.yaml`, `yarn.lock`, `bun.lock`, `package-lock.json`) means npm
  packages; a `pyproject.toml` with `uv.lock`, `poetry.lock` or a
  `requirements*.txt` means PyPI. A repo with both takes the Python pack from
  PyPI and the rest from npm, unless the user picks one registry.
- Does the user want agent files, and for which agents? Do not add them
  unless asked.

## 2. Install the engine

- npm repo: add `snipe` as a dev dependency with the repo's own manager
  (`pnpm add -D snipelint`, `npm i -D snipelint`, `yarn add -D snipelint`,
  `bun add -d snipelint`).
- Python repo: `uv add --dev snipelint` (or `poetry add --group dev snipelint`,
  or `pip install snipelint` into the project's virtualenv).

Both packages are the same engine with identical output.

## 3. Run init

`snipe init` — detects the languages, writes `snipe.toml` with `extends`
set to the matching presets, creates `.snipe/rules/` with a README, adds
`.snipe/cache/` to `.gitignore`, and installs the rule packs
(`@snipelint/rules-*` on npm, `snipelint-rules-*` on PyPI) with the repo's
package manager. Not every pack is on both registries: `python` is on PyPI
only, and `ts`, `node` and `stencil` are on npm only. When init prints a
`note:` that it left a pack out, tell the user which registry has it.

Flags:

- `--registry npm` or `--registry pypi` — take every pack from one registry
  (a pack that registry does not publish is left out, with a `note:`);
- `--no-install` — print the install commands instead of running them (then
  run them yourself, or show them to the user);
- `--agents claude,cowork,copilot,codex,kiro` — only the agents the user
  named; it records them in `[agents] targets` and runs `snipe sync-agents`.

Read everything `init` prints; any command it says to run is part of setup.

## 4. Verify

1. `snipe rules` lists rules from the packs (not only `snipe/no-rules`).
2. `snipe check` runs. On an existing codebase it will find things; report
   the counts by rule (`--format json`, `summary` and `diagnostics[].rule`).
   Do **not** fix the whole repo as part of setup unless the user asks — offer
   `snipe fix` (auto fixes only) as the next step.
3. With agents: `snipe sync-agents --check` exits 0.

## 5. Wire pre-commit and CI (if the user wants it)

- Pre-commit: run `snipe check` on staged files (for example a
  `pre-commit` hook calling `snipe check $(git diff --cached --name-only)`,
  or the repo's existing hook tool).
- CI: a job that installs dependencies and runs `snipe check`; with agent
  files, also `snipe sync-agents --check`. Exit codes: `0` clean, `1`
  errors remain, `2` config, rule or usage error.

Follow the repo's existing CI layout; do not add a second CI system.

## Done when

Config written, packs installed, `snipe check` runs, and the user has a
summary: languages detected, presets enabled, finding counts, files written.

## Never

- **Never switch rules off to make the first run look clean.**
- **Never write agent files the user did not ask for**, and never edit files
  in the user's home directory (snipe prints user-level snippets instead).
