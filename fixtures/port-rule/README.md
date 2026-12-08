# port-rule fixture — three rules ported on demand (W-140)

What the `snipe-port-rule` skill writes, kept green in CI. Each rule was ported on 2026-10-30 by
following the skill: step 2 found no snipe rule whose `ported_from:` names the source; the source's
public documentation was read (nothing was run); the rule was scaffolded with `snipe new-rule`, given
`ported_from:` and `stability: preview`, and its examples and cases were written fresh.

Since W-139 (2026-10-30) two of the three sources have first-party ports too — `js/no-nested-ternary`
(ESLint `no-nested-ternary`) and `css/no-important`, whose `ported_from:` now names stylelint
`declaration-no-important` — so the skill's step 2 would find them today and stop. The fixture keeps
the three project rules as the loop's evidence, as each one's `**Why:**` foresees.

| source rule | licence | snipe rule | fix | `snipe test` |
|---|---|---|---|---|
| ESLint core `no-nested-ternary` | MIT | `acme/no-nested-ternary` (JS, JSX, TS, TSX) | `manual` — ESLint has no autofix | 22 checks, 0 failed |
| Pylint `global-statement` (W0603) | GPL-2.0: no text or test of its taken | `acme/no-global-statement` (Python) | `manual` | 9 checks, 0 failed |
| stylelint `declaration-no-important` | MIT | `acme/no-important` (CSS, SCSS) | `manual` — no autofix; removing it changes the cascade | 12 checks, 0 failed |

`acme/no-important` has one gap, under its `## Differences from the source`: `! important` written
apart does not parse as a declaration in snipe's CSS grammar.

`snipe.toml` turns on `snipe:css/recommended`, so the step-2 lookup also has a first-party rule to
find: `css/declaration-block-no-duplicate-properties`, whose card carries
`ported_from: [stylelint/declaration-block-no-duplicate-properties]`. `src/` holds one violation of each
port.

`crates/snipe-cli/tests/port_rule.rs` copies this folder, with `packs/css` as
`node_modules/@snipelint/rules-css`, into a temporary folder and runs:

| command | expect |
|---|---|
| `snipe rules lint` | 0 problems |
| `snipe test <id>`, for each port | 0 failed |
| `snipe check --rule <id>` | the one file in `src/` for that rule |
| `snipe rules --format json` | each port's card carries its `ported_from`, and so does the css rule's |
| MCP `list_rules` | the same cards |

Not this repo's own lint config: `acme/` is a project namespace, as a consumer's would be.
