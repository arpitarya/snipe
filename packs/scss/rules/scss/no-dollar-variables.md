---
id: scss/no-dollar-variables
title: "No Sass variables"
languages: [scss]
fix: manual
fix_reason: "what replaces the variable (a custom property, a literal) is the author's choice"
fix_exception: restructure
stability: preview
ported_from: [stylelint-scss/no-dollar-variables]
since: 0.5.0
---

No `$variable` is declared: the project uses custom properties instead.

**Why:** Custom properties are visible to the browser and its tools.

```snipe
native: scss/no-dollar-variables
message:
  why: "Custom properties are visible to the browser and its tools"
  after_fix: "A custom property replaces the Sass variable, as the project asks"
```

## How to fix

1. Use a custom property.

## Examples

### SCSS

#### Don't

```scss
$c: red;
```

#### Do

```scss
a {
  --c: red;
}
```
