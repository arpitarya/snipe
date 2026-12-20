---
id: css/no-self-nested-layer
title: "No `@layer` inside a layer of the same name"
languages: [css]
fix: manual
fix_reason: "the inner layer is renamed or merged into the outer one, which the author decides"
fix_exception: restructure
stability: preview
ported_from: [biome/nursery/noSelfNestedLayer]
since: 0.5.1
---

A `@layer name { … }` block that holds another `@layer name` block is reported at the inner one. Behaviour of Biome's `noSelfNestedLayer`.

**Why:** The inner layer is `name.name`, a different layer from the outer one, which is almost never what the author meant.

```snipe
match:
  kind: at_rule
  all:
    - has: {nthChild: 1, pattern: $AT_SPAN}
    - has: { kind: at_keyword, regex: '^@layer$' }
    - has: { kind: keyword_query, pattern: $N }
    - inside:
        stopBy: end
        kind: at_rule
        all:
          - has: { kind: at_keyword, regex: '^@layer$' }
          - has: { kind: keyword_query, pattern: $N }
at: "$AT_SPAN"
message:
  what: "`@layer $N` is nested inside another `@layer $N`"
  why: "The inner block is a different layer called `$N.$N`, not a continuation of the outer one, so its rules sit in a layer that is ordered differently from what the author most likely meant"
  after_fix: "You choose between renaming the inner layer and merging its rules into the outer one; after that the rules sit in the layer you named and win or lose against others by that layer's order"
```

## How to fix

1. Rewrite the code as the message says.

## Examples

### CSS

#### Don't

```css
@layer base {
  @layer base {
    a { color: red; }
  }
}
```

#### Do

```css
@layer base {
  @layer links {
    a { color: red; }
  }
}
```
