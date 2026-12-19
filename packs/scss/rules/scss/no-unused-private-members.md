---
id: scss/no-unused-private-members
title: "No private member that is never used"
languages: [scss]
fix: manual
fix_reason: "whether the member is dead or should be used is the author's call"
fix_exception: restructure
stability: preview
ported_from: [stylelint-scss/no-unused-private-members]
since: 0.5.0
---

A private (`-` or `_`) variable, mixin, function or placeholder is used in the file that declares it.

**Why:** Nobody else can use it.

```snipe
native: scss/no-unused-private-members
message:
  why: "Nobody else can use it"
  after_fix: "The private member nothing uses is gone, or is used where it was meant to be"
```

## How to fix

1. Remove it, or use it.

## Examples

### SCSS

#### Don't

```scss
$-unused: 1px;
a {
  color: red;
}
```

#### Do

```scss
$-gap: 1px;
a {
  margin: $-gap;
}
```
