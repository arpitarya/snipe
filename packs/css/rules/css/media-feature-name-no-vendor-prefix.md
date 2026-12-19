---
id: css/media-feature-name-no-vendor-prefix
title: "No vendor-prefixed media features"
languages: [css, scss]
fix: suggest
fix_reason: "a plain number becomes that many `dppx` on the standard feature (`-webkit-min-device-pixel-ratio: 2` is `min-resolution: 2dppx`); a browser that knows only the prefixed feature (Safari before 16) stops matching, so it is a suggestion, not `auto`. A ratio or a range is manual, as its `dppx` value is the author's call"
fix_exception: value
stability: stable
ported_from: [stylelint/media-feature-name-no-vendor-prefix]
since: 0.1.0
---

Media queries use no vendor-prefixed `device-pixel-ratio` feature.

**Why:** The standard `resolution` feature covers it in every current browser.

```snipe
native: css/media-feature-name-no-vendor-prefix
message:
  why: "The standard `resolution` feature covers it in every current browser"
  after_fix: "The standard `resolution` feature replaces the prefixed one, so every current browser evaluates the query"
```

## How to fix

1. Replace the feature with `min-resolution`, `max-resolution` or `resolution`, and its value `n` with `ndppx`.

## Examples

### CSS

#### Don't

```css
@media (-webkit-min-device-pixel-ratio: 2) {
  a {
    color: red;
  }
}
```

#### Do

```css
@media (min-resolution: 2dppx) {
  a {
    color: red;
  }
}
```

### SCSS

#### Don't

```scss
@media (-webkit-min-device-pixel-ratio: 2) {
  a {
    color: red;
  }
}
```

#### Do

```scss
@media (min-resolution: 2dppx) {
  a {
    color: red;
  }
}
```

## Differences from the source

Reported without a fix: stylelint only drops the prefix, which leaves a non-standard feature.
