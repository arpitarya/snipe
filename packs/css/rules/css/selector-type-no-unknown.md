---
id: css/selector-type-no-unknown
title: "No unknown type selectors"
languages: [css, scss]
fix: suggest
fix_reason: "the HTML, SVG and MathML element names within two edits are choices, nearest first; a name with none near is manual"
fix_exception: value
stability: stable
options:
  ignore: { type: "string[]", default: ["custom-elements"], description: "`custom-elements` allows hyphenated names; `default-namespace` skips un-namespaced types" }
  ignoreTypes: { type: "string[]", default: [], description: "type selectors to accept; `/regex/` for a pattern" }
ported_from: [stylelint/selector-type-no-unknown]
since: 0.1.0
---

Every type selector is an HTML, SVG or MathML element. Custom elements (a hyphenated lowercase name) are allowed by default, and namespaced selectors are skipped.

**Why:** A misspelt element name matches nothing.

```snipe
native: css/selector-type-no-unknown
message:
  why: "A misspelt element name matches nothing"
  after_fix: "The type selector names a real element, so the rule matches something"
```

## How to fix

1. Correct the element name.

## Examples

### CSS

#### Don't

```css
tabel {
  border-collapse: collapse;
}
```

#### Fixed

```css
label {
  border-collapse: collapse;
}
```

#### Do

```css
table {
  border-collapse: collapse;
}
```
### SCSS

#### Don't

```scss
tabel {
  border-collapse: collapse;
}
```

#### Fixed

```scss
label {
  border-collapse: collapse;
}
```

#### Do

```scss
table {
  border-collapse: collapse;
}
```
