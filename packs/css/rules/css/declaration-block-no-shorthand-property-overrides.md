---
id: css/declaration-block-no-shorthand-property-overrides
title: "No shorthand after a longhand it resets"
languages: [css, scss]
fix: suggest
fix_reason: "the choices are deleting the overridden longhand (the default, which renders the same) or moving it after the shorthand, which makes it apply"
stability: preview
ported_from: [stylelint/declaration-block-no-shorthand-property-overrides]
since: 0.1.0
---

A shorthand property does not follow, in the same block, a longhand it covers.

**Why:** The shorthand resets the longhand declared before it, so the longhand never applies.

```snipe
native: css/declaration-block-no-shorthand-property-overrides
message:
  why: "The shorthand resets the longhand declared before it, so the longhand never applies"
  after_fix: "The longhand comes after the shorthand or is folded into it, so its value is no longer reset and takes effect"
```

## How to fix

1. Move the longhand after the shorthand, or fold its value into the shorthand.

## Examples

### CSS

#### Don't

```css
a {
  padding-left: 10px;
  padding: 20px;
}
```

#### Fixed

```css
a {
  padding: 20px;
}
```

#### Do

```css
a {
  padding: 20px;
  padding-left: 10px;
}
```
### SCSS

#### Don't

```scss
a {
  padding-left: 10px;
  padding: 20px;
}
```

#### Fixed

```scss
a {
  padding: 20px;
}
```

#### Do

```scss
a {
  padding: 20px;
  padding-left: 10px;
}
```
