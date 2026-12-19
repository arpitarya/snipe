---
id: css/no-important
title: "No `!important`"
languages: [css, scss]
fix: suggest
fix_reason: "`!important` goes; the declaration may then lose to another, which the reviewer checks"
fix_exception: restructure
stability: preview
ported_from: [stylelint/declaration-no-important]
since: 0.1.0
---

No declaration is marked `!important`.

**Why:** `!important` overrides the cascade, and the only way to override it is another `!important`, which escalates.

```snipe
native: css/no-important
message:
  why: "`!important` overrides the cascade, and the only way to override it is another `!important`, which escalates"
  after_fix: "The rule wins by specificity, order or layer instead of `!important`, so later styles can still override it the normal way"
```

## How to fix

1. Find the rule `!important` was overriding.
2. Make this rule win by specificity, order or a cascade layer instead.
3. Remove `!important`.

## Examples

### CSS

#### Don't

```css
a {
  color: red !important;
}
```

#### Fixed

```css
a {
  color: red;
}
```

#### Do

```css
a.highlight {
  color: red;
}
```
### SCSS

#### Don't

```scss
a {
  color: red !important;
}
```

#### Fixed

```scss
a {
  color: red;
}
```

#### Do

```scss
a.highlight {
  color: red;
}
```
