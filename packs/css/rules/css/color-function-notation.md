---
id: css/color-function-notation
title: "Space-separated colour functions"
languages: [css, scss]
fix: auto
fix_target: { browsers: "css-color:space-separated-functions" }
fix_reason: "browsers before 2018 understand only the comma syntax; automatic only where every target browser supports the result (fix_target)"
stability: preview
ported_from: [stylelint/color-function-notation]
since: 0.1.0
---

`rgb()`, `rgba()`, `hsl()` and `hsla()` use the modern space-separated syntax, with ` / ` before the alpha, not commas.

**Why:** The modern syntax is the one newer colour functions (`lab()`, `oklch()`) share.

```snipe
native: css/color-function-notation
message:
  why: "The modern syntax is the one newer colour functions (`lab()`, `oklch()`) share"
  after_fix: "The colour function uses space-separated arguments, the current syntax; the colour does not change"
```

## Examples

### CSS

#### Don't

```css
a {
  color: rgb(0, 0, 0);
}
```

#### Do

```css
a {
  color: rgb(0 0 0);
}
```

### SCSS

#### Don't

```scss
a {
  color: rgb(0, 0, 0);
}
```

#### Do

```scss
a {
  color: rgb(0 0 0);
}
```

## Differences from the source

Ported with stylelint-config-standard's setting, `modern`; values with `var()` inside are skipped.
