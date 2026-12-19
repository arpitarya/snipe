---
id: css/at-rule-no-unknown
title: "No unknown at-rules"
languages: [css]
fix: suggest
fix_reason: "the known names within two edits are choices, nearest first; a name with none near is manual"
fix_exception: value
stability: stable
options:
  ignoreAtRules: { type: "string[]", default: [], description: "at-rules to accept, such as a preprocessor's; `/regex/` for a pattern" }
ported_from: [stylelint/at-rule-no-unknown]
since: 0.1.0
---

Every at-rule is one the CSS specifications define (a vendor prefix is allowed).

**Why:** A browser skips an at-rule it does not know, block and all, so a typo silently disables its contents.

```snipe
native: css/at-rule-no-unknown
message:
  why: "A browser skips an at-rule it does not know, block and all, so a typo silently disables its contents"
  after_fix: "The at-rule is one browsers or the project's build tool know, so its block is no longer thrown away"
```

## How to fix

1. Correct the at-rule name.
2. If a build tool handles it (`@tailwind`, `@include`), add it to `ignoreAtRules`.

## Examples

### CSS

#### Don't

```css
@keyframe fade {
  from {
    opacity: 0;
  }
}
```

#### Do

```css
@keyframes fade {
  from {
    opacity: 0;
  }
}
```

## Differences from the source

On `.scss` files `scss/at-rule-no-unknown` takes this rule's place: it knows Sass's own at-rules.
