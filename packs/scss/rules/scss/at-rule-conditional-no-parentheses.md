---
id: scss/at-rule-conditional-no-parentheses
title: "No parentheses around `@if` and `@while` conditions"
languages: [scss]
fix: auto
stability: preview
ported_from: [stylelint-scss/at-rule-conditional-no-parentheses]
since: 0.5.0
---

`@if ($a) {` is written `@if $a {`.

**Why:** Sass needs none; they read as CSS.

```snipe
native: scss/at-rule-conditional-no-parentheses
message:
  why: "Sass needs none; they read as CSS"
  after_fix: "The parentheses around the condition are gone; the result does not change"
```

## Examples

### SCSS

#### Don't

```scss
a {
  @if ($wide) {
    width: 100%;
  }
}
```

#### Do

```scss
a {
  @if $wide {
    width: 100%;
  }
}
```
