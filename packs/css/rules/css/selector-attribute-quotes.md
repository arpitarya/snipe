---
id: css/selector-attribute-quotes
title: "Attribute selector values are quoted"
languages: [css, scss]
fix: auto
stability: preview
ported_from: [stylelint/selector-attribute-quotes]
since: 0.5.0
---

The value in an attribute selector is quoted: `[type=text]` is `[type="text"]`.

**Why:** A quoted value can hold any character.

```snipe
native: css/selector-attribute-quotes
message:
  why: "A quoted value can hold any character"
  after_fix: "The attribute selector's value is quoted; what it matches does not change"
```

## Examples

### CSS

#### Don't

```css
[type=text] {
  color: red;
}
```

#### Do

```css
[type="text"] {
  color: red;
}
```

### SCSS

#### Don't

```scss
[type=text] {
  color: red;
}
```

#### Do

```scss
[type="text"] {
  color: red;
}
```
