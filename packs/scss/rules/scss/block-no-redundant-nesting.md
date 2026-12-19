---
id: scss/block-no-redundant-nesting
title: "No block that only holds one nested block"
languages: [scss]
fix: auto
stability: preview
ported_from: [stylelint-scss/block-no-redundant-nesting]
since: 0.5.0
---

`.a { .b { … } }` is `.a .b { … }`.

**Why:** The nesting adds a level and nothing else.

```snipe
native: scss/block-no-redundant-nesting
message:
  why: "The nesting adds a level and nothing else"
  after_fix: "The block that only held one nested block is merged into it; the output does not change"
```

## Examples

### SCSS

#### Don't

```scss
.a {
  .b {
    color: red;
  }
}
```

#### Do

```scss
.a .b {
    color: red;
  }
```
