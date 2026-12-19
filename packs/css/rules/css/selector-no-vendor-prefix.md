---
id: css/selector-no-vendor-prefix
title: "No vendor-prefixed selectors"
languages: [css, scss]
fix: auto
fix_target: { browsers: "css-selector:$FIXED" }
fix_reason: "browsers that need the prefix lose the rule; automatic only where every target browser supports the result (fix_target)"
stability: preview
options:
  ignoreSelectors: { type: "string[]", default: [], description: "selectors to accept; `/regex/` for a pattern" }
ported_from: [stylelint/selector-no-vendor-prefix]
since: 0.1.0
---

Pseudo-classes and pseudo-elements a build tool prefixes, such as `::-moz-placeholder`, are written without the prefix.

**Why:** Prefixing is a build step; hand-written prefixes go stale and duplicate code.

```snipe
native: css/selector-no-vendor-prefix
message:
  why: "Prefixing is a build step; hand-written prefixes go stale and duplicate code"
  after_fix: "The unprefixed selector replaces the vendor one, so every current browser matches it"
```

## Examples

### CSS

#### Don't

```css
input::-moz-placeholder {
  color: gray;
}
```

#### Do

```css
input::placeholder {
  color: gray;
}
```
### SCSS

#### Don't

```scss
input::-moz-placeholder {
  color: gray;
}
```

#### Do

```scss
input::placeholder {
  color: gray;
}
```
