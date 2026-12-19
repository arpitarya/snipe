---
id: js/no-dupe-class-members
title: "No two class members share a name"
languages: [javascript, jsx]
fix: suggest
fix_reason: "the later member is the one the class keeps, so the choices are deleting the earlier (the default, which keeps behaviour) or the later"
fix_exception: value
stability: preview
ported_from: [eslint/no-dupe-class-members]
since: 0.1.0
---

A class declares each method and field name once, separately for static and instance members; a
getter and a setter may share a name.

**Why:** The later declaration replaces the earlier one, so one of them is dead code.

```snipe
native: js/no-dupe-class-members
message:
  why: "The later declaration replaces the earlier one, so one of them is dead code"
  after_fix: "Each member has its own name, so no later declaration silently replaces an earlier one"
```

## How to fix

1. Decide which declaration is right.
2. Remove or rename the other.

## Examples

### JavaScript

#### Don't

```js
class Cart {
  total() {
    return 1;
  }
  total() {
    return 2;
  }
}
```

#### Fixed

```js
class Cart {
  total() {
    return 2;
  }
}
```

#### Do

```js
class Cart {
  total() {
    return 1;
  }
  subtotal() {
    return 2;
  }
}
```

### JSX

#### Don't

```jsx
class Cart {
  total() {
    return 1;
  }
  total() {
    return 2;
  }
}
```

#### Fixed

```jsx
class Cart {
  total() {
    return 2;
  }
}
```

#### Do

```jsx
class Cart {
  total() {
    return 1;
  }
  subtotal() {
    return 2;
  }
}
```
