---
id: css/value-no-vendor-prefix
title: "No vendor-prefixed values"
languages: [css, scss]
fix: auto
fix_target: { browsers: "css-value:$FIXED" }
fix_reason: "browsers that need the prefix lose the value; automatic only where every target browser supports the result (fix_target)"
stability: preview
options:
  ignoreValues: { type: "string[]", default: ["box", "inline-box"], description: "values to accept, without their prefix; `/regex/` for a pattern" }
ported_from: [stylelint/value-no-vendor-prefix]
since: 0.1.0
---

Values a build tool prefixes, such as `-webkit-flex` or `-moz-calc()`, are written without the prefix. `-webkit-box` and `-webkit-inline-box` are allowed, as line clamping still needs them.

**Why:** Prefixing is a build step; hand-written prefixes go stale and duplicate code.

```snipe
native: css/value-no-vendor-prefix
message:
  why: "Prefixing is a build step; hand-written prefixes go stale and duplicate code"
  after_fix: "The unprefixed value replaces the vendor one, so every current browser applies it"
```

## Examples

### CSS

#### Don't

```css
a {
  display: -webkit-flex;
}
```

#### Do

```css
a {
  display: flex;
}
```
### SCSS

#### Don't

```scss
a {
  display: -webkit-flex;
}
```

#### Do

```scss
a {
  display: flex;
}
```
