# @snipelint/rules-stencil

snipe's Stencil rules — one of snipe's first-party rule packs
([SR-RULE-PACKS](../../records/0101_rule-packs.md)). It ships on
npm only, as `@snipelint/rules-stencil`; PyPI has no copy (L6 decision 11).

```toml
# snipe.toml
extends = ["snipe:js/recommended", "snipe:stencil/recommended"]
preview = true   # every rule is `preview` until a corpus run promotes it
```

## Presets

<!-- docs-sync:presets -->

| preset | rules | ported from |
|---|---|---|
| `stencil/recommended` | 17 | @stencil/eslint-plugin 1.4.0 `recommended` — 16 of the 23 rules it turns on, and `stencil/prop-readonly` (upstream `props-must-be-readonly`) |
| `stencil/conventions` | 1 | snipe's starter catalogue: `stencil/tag-prefix` — opt in |

<!-- /docs-sync:presets -->

## The fix ladder

Each rule's fix class ([SR-LAW-4](../../records/0006_LAW-4-every-rule-has-a-fix.md)): `manual` rules by their named exception. `snipe rules --fix-stats` prints the same table.

<!-- rule-docs:fix-ladder -->

| auto | suggest | manual | value | restructure | authored | security | waiting to move up |
|---|---|---|---|---|---|---|---|
| 8 | 4 | 6 | 4 | 1 | 1 | 0 | 0 |

<!-- /rule-docs:fix-ladder -->

Every rule is **reimplemented**, not vendored: the matchers, messages and docs
are written fresh, and each rule's `ported_from:` names the source rule.

## How the ports differ

Every rule matches its source's documented behaviour on the source's own
examples. Where snipe differs, the rule's `## Differences from the source`
section says so. The larger ones:

| rule | difference |
|---|---|
| `stencil/tag-prefix` | with no `prefix` option set, a tag only needs some prefix |
| `stencil/prop-readonly` | the starter id for upstream `props-must-be-readonly` |

## Not ported, and why

| rule | why |
|---|---|
| `stencil/async-methods`, `stencil/render-returns-host`, `stencil/single-export`, `stencil/strict-boolean-conditions` | need type information |
| `stencil/element-type` | needs the component's tag mapped to its element type name |
| `stencil/decorators-style` | layout: the formatter owns it |
| `stencil/dependency-suggestions` | advisory, with no fixed check to port |
