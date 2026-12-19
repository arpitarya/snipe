---
id: css/named-grid-areas-no-invalid
title: "Named grid areas are rectangles"
languages: [css, scss]
fix: suggest
fix_reason: "rows of unequal length are padded with empty `.` cells when every area is then a rectangle, which makes the template valid again with a layout the author may not have meant; an empty row or an area that is not a rectangle is manual, as the intended layout is the author's call"
fix_exception: value
stability: stable
ported_from: [stylelint/named-grid-areas-no-invalid]
since: 0.1.0
---

In `grid-template-areas` (and `grid-template`, `grid`), every row string has at least one cell, every row has the same number of cells, and each named area forms one filled-in rectangle.

**Why:** The browser drops an invalid `grid-template-areas` declaration, and the grid loses all its named areas.

```snipe
native: css/named-grid-areas-no-invalid
message:
  why: "The browser drops an invalid `grid-template-areas` declaration, and the grid loses all its named areas"
  after_fix: "Every named area is a rectangle and every row has the same cells, so the browser applies the grid template instead of dropping it"
```

## How to fix

1. Give every row the same number of cells.
2. Make each name cover a rectangle of cells.

## Examples

### CSS

#### Don't

```css
a {
  grid-template-areas:
    "head head"
    "side main main";
}
```

#### Fixed

```css
a {
  grid-template-areas:
    "head head ."
    "side main main";
}
```

#### Do

```css
a {
  grid-template-areas:
    "head head head"
    "side main main";
}
```
### SCSS

#### Don't

```scss
a {
  grid-template-areas:
    "head head"
    "side main main";
}
```

#### Fixed

```scss
a {
  grid-template-areas:
    "head head ."
    "side main main";
}
```

#### Do

```scss
a {
  grid-template-areas:
    "head head head"
    "side main main";
}
```
