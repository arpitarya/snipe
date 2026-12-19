---
id: css/string-no-newline
title: "No line breaks inside selector strings"
languages: [css, scss]
fix: suggest
fix_reason: "the choices are a space or an escaped line break (`\\A`) the string keeps; each makes a selector the browser drops today start to match, and only the author knows which was meant"
stability: stable
options:
  ignore: { type: "string[]", default: ["at-rule-preludes", "declaration-values"], description: "contexts not to check: `at-rule-preludes`, `declaration-values`" }
ported_from: [stylelint/string-no-newline]
since: 0.1.0
---

A string in a selector does not contain an unescaped line break. With the default options, strings in at-rule preludes and declaration values are not checked.

**Why:** A raw line break ends a CSS string early, so the selector is invalid and the rule is dropped.

```snipe
native: css/string-no-newline
message:
  why: "A raw line break ends a CSS string early, so the selector is invalid and the rule is dropped"
  after_fix: "The string is on one line or its break is escaped, so the selector parses instead of being dropped"
```

## How to fix

1. Join the string onto one line, or escape the line break as `\A`.

## Examples

### CSS

#### Don't

```css
[title="one
two"] {
  color: red;
}
```

#### Fixed (space)

```css
[title="one two"] {
  color: red;
}
```

#### Fixed (escape)

```css
[title="one\A two"] {
  color: red;
}
```

#### Do

```css
[title="one two"] {
  color: red;
}
```
### SCSS

#### Don't

```scss
[title="one
two"] {
  color: red;
}
```

#### Fixed (space)

```scss
[title="one two"] {
  color: red;
}
```

#### Fixed (escape)

```scss
[title="one\A two"] {
  color: red;
}
```

#### Do

```scss
[title="one two"] {
  color: red;
}
```
