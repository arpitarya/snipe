---
id: css/selector-pseudo-element-no-unknown
title: "No unknown pseudo-elements"
languages: [css, scss]
fix: suggest
fix_reason: "the known names within two edits are choices, nearest first; a name with none near is manual"
fix_exception: value
stability: stable
options:
  ignorePseudoElements: { type: "string[]", default: [], description: "pseudo-elements to accept; `/regex/` for a pattern" }
ported_from: [stylelint/selector-pseudo-element-no-unknown]
since: 0.1.0
---

Every `::` pseudo-element is one the specifications define. Vendor-prefixed ones are skipped.

**Why:** A browser drops a whole rule whose selector has a pseudo-element it does not know.

```snipe
native: css/selector-pseudo-element-no-unknown
message:
  why: "A browser drops a whole rule whose selector has a pseudo-element it does not know"
  after_fix: "The pseudo-element is one browsers know, so the selector list is no longer dropped"
```

## How to fix

1. Correct the pseudo-element name.

## Examples

### CSS

#### Don't

```css
a::befor {
  content: "";
}
```

#### Do

```css
a::before {
  content: "";
}
```
### SCSS

#### Don't

```scss
a::befor {
  content: "";
}
```

#### Do

```scss
a::before {
  content: "";
}
```
