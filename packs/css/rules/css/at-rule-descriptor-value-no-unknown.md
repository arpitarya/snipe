---
id: css/at-rule-descriptor-value-no-unknown
title: "No unknown keyword values for at-rule descriptors"
languages: [css, scss]
fix: suggest
fix_reason: "the descriptor's keywords within two edits are choices, nearest first; a value with none near is manual"
fix_exception: value
stability: stable
ported_from: [stylelint/at-rule-descriptor-value-no-unknown]
since: 0.1.0
---

Descriptors that take a fixed set of keywords — `font-display`, `system`, `inherits`, `navigation` and the like — use one of them, and the `syntax` of `@property` is a string.

**Why:** The browser drops a descriptor with a value it does not recognise, so the at-rule falls back to its default.

```snipe
native: css/at-rule-descriptor-value-no-unknown
message:
  why: "The browser drops a descriptor with a value it does not recognise, so the at-rule falls back to its default"
  after_fix: "The descriptor gets a value it accepts, so the browser applies it instead of dropping it"
```

## How to fix

1. Replace the value with one the descriptor accepts.

## Examples

### CSS

#### Don't

```css
@font-face {
  font-family: "Inter";
  src: url("inter.woff2");
  font-display: swp;
}
```

#### Do

```css
@font-face {
  font-family: "Inter";
  src: url("inter.woff2");
  font-display: swap;
}
```

### SCSS

#### Don't

```scss
@font-face {
  font-family: "Inter";
  src: url("inter.woff2");
  font-display: swp;
}
```

#### Do

```scss
@font-face {
  font-family: "Inter";
  src: url("inter.woff2");
  font-display: swap;
}
```

## Differences from the source

Checks keyword-valued descriptors and the `@property` `syntax` type only; stylelint validates every descriptor value against the full CSSTree grammar, whose data derives from MDN data (CC0), which snipe does not ship.
