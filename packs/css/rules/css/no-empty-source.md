---
id: css/no-empty-source
title: "No empty stylesheets"
languages: [css, scss]
fix: manual
fix_reason: "whether to delete the file or fill it is the author's call"
fix_exception: value
stability: preview
ported_from: [stylelint/no-empty-source]
since: 0.1.0
---

A stylesheet (or `<style>` element) holds something besides whitespace.

**Why:** An empty stylesheet is a wasted request or a file left behind.

```snipe
native: css/no-empty-source
message:
  why: "An empty stylesheet is a wasted request or a file left behind"
  after_fix: "The empty stylesheet is gone or holds its styles, so nothing links a file that does nothing"
```

## How to fix

1. Delete the file and what links it, or add the styles it was meant to hold.

## Examples

### CSS

#### Don't

```css

```

#### Do

```css
a {
  color: red;
}
```
### SCSS

#### Don't

```scss

```

#### Do

```scss
a {
  color: red;
}
```
