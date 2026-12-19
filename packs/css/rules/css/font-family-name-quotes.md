---
id: css/font-family-name-quotes
title: "Font family names are quoted where they should be"
languages: [css, scss]
fix: auto
stability: preview
ported_from: [stylelint/font-family-name-quotes]
since: 0.5.0
---

A family name of several words is quoted, and a generic family keyword (`serif`, `sans-serif`) is not.

**Why:** A quoted keyword names a font called “serif”, not the generic family.

```snipe
native: css/font-family-name-quotes
message:
  why: "A quoted keyword names a font called “serif”, not the generic family"
  after_fix: "Font family names are quoted only where they must be, so every name parses the same in every browser"
```

## Examples

### CSS

#### Don't

```css
a {
  font-family: Times New Roman, "serif";
}
```

#### Do

```css
a {
  font-family: "Times New Roman", serif;
}
```

### SCSS

#### Don't

```scss
a {
  font-family: Times New Roman, "serif";
}
```

#### Do

```scss
a {
  font-family: "Times New Roman", serif;
}
```
