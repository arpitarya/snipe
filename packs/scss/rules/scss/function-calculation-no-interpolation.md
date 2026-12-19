---
id: scss/function-calculation-no-interpolation
title: "No interpolation in CSS math functions"
languages: [scss]
fix: auto
stability: preview
ported_from: [stylelint-scss/function-calculation-no-interpolation]
since: 0.5.0
---

Inside `calc()`, `min()`, `max()` and `clamp()`, a variable is written plainly: `calc($a + 1px)`, not `calc(#{$a} + 1px)`.

**Why:** Sass reads variables there directly.

```snipe
native: scss/function-calculation-no-interpolation
message:
  why: "Sass reads variables there directly"
  after_fix: "The interpolation is gone from the CSS math function, so Sass can check and simplify the calculation"
```

## Examples

### SCSS

#### Don't

```scss
a {
  width: calc(#{$w} + 1px);
}
```

#### Do

```scss
a {
  width: calc($w + 1px);
}
```
