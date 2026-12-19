---
id: css/property-no-deprecated
title: "No deprecated properties"
languages: [css, scss]
fix: auto
fix_target: { browsers: "css-property:$FIXED" }
fix_reason: "older browsers may support only the deprecated name; automatic only where every target browser supports the result (fix_target)"
stability: preview
options:
  ignoreProperties: { type: "string[]", default: [], description: "properties to accept; `/regex/` for a pattern" }
ported_from: [stylelint/property-no-deprecated]
since: 0.1.0
---

The sheet uses no property the specifications deprecated, such as `word-wrap`, `grid-gap`, `page-break-*` or `clip`.

**Why:** Deprecated properties are kept only as aliases or not at all, and may stop working.

```snipe
native: css/property-no-deprecated
message:
  why: "Deprecated properties are kept only as aliases or not at all, and may stop working"
  after_fix: "The deprecated property is replaced by its current one, so browsers that dropped it keep applying the style"
```

## Examples

### CSS

#### Don't

```css
a {
  word-wrap: break-word;
}
```

#### Do

```css
a {
  overflow-wrap: break-word;
}
```
### SCSS

#### Don't

```scss
a {
  word-wrap: break-word;
}
```

#### Do

```scss
a {
  overflow-wrap: break-word;
}
```
