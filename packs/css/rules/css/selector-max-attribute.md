---
id: css/selector-max-attribute
title: "No selector with too many attribute selectors"
languages: [css, scss]
fix: manual
fix_reason: "which attribute selectors to drop changes what the selector matches, so it is the author's call"
fix_exception: restructure
stability: preview
options:
  max: { type: "integer", default: 2, description: "the most allowed in one selector" }
ported_from: [stylelint/selector-max-attribute]
since: 0.5.0
---

A selector holds at most `max` attribute selectors (2 by default).

**Why:** A selector that specific is hard to override and ties the styles to the markup.

```snipe
native: css/selector-max-attribute
message:
  why: "A selector that specific is hard to override and ties the styles to the markup"
  after_fix: "The element is selected by a class of its own, so the selector is short and no longer breaks when the markup's attributes change"
```

## How to fix

1. Give the element a class of its own, and select it.

## Examples

### CSS

#### Don't

```css options={"max":1}
[a][b] {
  color: red;
}
```

#### Do

```css options={"max":1}
[a] {
  color: red;
}
```

### SCSS

#### Don't

```scss options={"max":1}
[a][b] {
  color: red;
}
```

#### Do

```scss options={"max":1}
[a] {
  color: red;
}
```
