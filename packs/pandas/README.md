# snipelint-rules-pandas

snipe's pandas rules — one of snipe's first-party rule packs
([SR-RULE-PACKS](../../records/0101_rule-packs.md)). It ships on PyPI only, as
`snipelint-rules-pandas` (pandas is a Python framework). Its rules use the namespace
`pandas`.

```toml
# snipe.toml
extends = ["snipe:py/recommended", "snipe:pandas/recommended"]
preview = true   # every rule is `preview` until a corpus run promotes it
```

Installing the pack is the opt-in: `snipe init` does not add it yet.

## Presets

<!-- docs-sync:presets -->

| preset | rules | ported from |
|---|---|---|
| `pandas/recommended` | 12 | pandas-vet, through Ruff's `PD` rules (Ruff 0.16.9): the ones Ruff calls stable, at `warn` |

<!-- /docs-sync:presets -->

## The fix ladder

Each rule's fix class ([SR-LAW-4](../../records/0006_LAW-4-every-rule-has-a-fix.md)): `manual` rules by their named exception. `snipe rules --fix-stats` prints the same table.

<!-- rule-docs:fix-ladder -->

| auto | suggest | manual | value | restructure | authored | security | waiting to move up |
|---|---|---|---|---|---|---|---|
| 1 | 9 | 2 | 2 | 0 | 0 | 0 | 0 |

<!-- /rule-docs:fix-ladder -->

Every rule is **reimplemented**, not vendored: the matchers, messages and docs
are written fresh, and each rule's `ported_from:` names the Ruff code.
