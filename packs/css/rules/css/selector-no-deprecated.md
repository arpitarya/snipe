---
id: css/selector-no-deprecated
title: "No deprecated selectors"
languages: [css, scss]
fix: auto
stability: preview
ported_from: [stylelint/selector-no-deprecated]
since: 0.5.0
---

A selector uses `:is()`, not its deprecated forms `:matches()`, `:-webkit-any()` or `:-moz-any()`.

**Why:** The old forms are kept only for compatibility.

```snipe
native: css/selector-no-deprecated
message:
  why: "The old forms are kept only for compatibility"
  after_fix: "The deprecated selector is replaced by its current form, so browsers that dropped it still match the elements"
```

## Examples

### CSS

#### Don't

```css
:matches(a, b) {
  color: red;
}
```

#### Do

```css
:is(a, b) {
  color: red;
}
```

### SCSS

#### Don't

```scss
:matches(a, b) {
  color: red;
}
```

#### Do

```scss
:is(a, b) {
  color: red;
}
```
