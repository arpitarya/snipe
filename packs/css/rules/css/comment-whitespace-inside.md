---
id: css/comment-whitespace-inside
title: "A space inside comment delimiters"
languages: [css, scss]
fix: auto
stability: preview
ported_from: [stylelint/comment-whitespace-inside]
since: 0.5.0
---

A comment has a space after `/*` and before `*/`.

**Why:** The text reads apart from its delimiters.

```snipe
native: css/comment-whitespace-inside
message:
  why: "The text reads apart from its delimiters"
  after_fix: "A space sits inside the comment's delimiters, as in the rest of the stylesheet; nothing else changes"
```

## Examples

### CSS

#### Don't

```css
/*note*/
a {
  color: red;
}
```

#### Do

```css
/* note */
a {
  color: red;
}
```

### SCSS

#### Don't

```scss
/*note*/
a {
  color: red;
}
```

#### Do

```scss
/* note */
a {
  color: red;
}
```
