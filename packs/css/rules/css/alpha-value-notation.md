---
id: css/alpha-value-notation
title: "Alpha values are percentages"
languages: [css, scss]
fix: auto
fix_target: { browsers: "css-color:alpha-percentage" }
fix_reason: "old browsers accept only numbers for alpha in `rgba()`; automatic only where every target browser supports the result (fix_target)"
stability: preview
options:
  exceptProperties: { type: "string[]", default: ["opacity", "fill-opacity", "flood-opacity", "stop-opacity", "stroke-opacity"], description: "properties whose alpha is a number" }
ported_from: [stylelint/alpha-value-notation]
since: 0.1.0
---

The alpha channel of a colour function is written as a percentage (`50%`, not `0.5`). The opacity properties (`opacity`, `fill-opacity`, `flood-opacity`, `stop-opacity`, `stroke-opacity`) take numbers instead.

**Why:** One notation for alpha makes values easier to compare at a glance.

```snipe
native: css/alpha-value-notation
message:
  why: "One notation for alpha makes values easier to compare at a glance"
  after_fix: "The alpha value is written in the project's one notation, so colours read the same everywhere; the colour shown does not change"
```

## Examples

### CSS

#### Don't

```css
a {
  color: rgb(0 0 0 / 0.5);
}
```

#### Do

```css
a {
  color: rgb(0 0 0 / 50%);
}
```

### SCSS

#### Don't

```scss
a {
  color: rgb(0 0 0 / 0.5);
}
```

#### Do

```scss
a {
  color: rgb(0 0 0 / 50%);
}
```

## Differences from the source

Ported with stylelint-config-standard's setting, `percentage`; the `number` setting is not offered.
