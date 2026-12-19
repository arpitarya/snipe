---
id: scss/selector-no-redundant-nesting-selector
title: "No redundant `&`"
languages: [scss]
fix: auto
stability: preview
ported_from: [stylelint-scss/selector-no-redundant-nesting-selector]
since: 0.5.0
---

A nested selector doesn't start with `& ` (a descendant of the parent is what nesting means): `& .b` is `.b`.

**Why:** The `&` adds nothing there.

```snipe
native: scss/selector-no-redundant-nesting-selector
message:
  why: "The `&` adds nothing there"
  after_fix: "The redundant `&` is gone; the output does not change"
```

## Examples

### SCSS

#### Don't

```scss
a {
  & .b {
    color: red;
  }
}
```

#### Do

```scss
a {
  .b {
    color: red;
  }
}
```
