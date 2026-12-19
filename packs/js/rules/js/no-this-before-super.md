---
id: js/no-this-before-super
title: "this is not used before super() in a derived constructor"
languages: [javascript, jsx]
fix: suggest
fix_reason: "the `super(…)` call moves above the first statement using `this` when its arguments read neither `this` nor anything declared in between; the parent's constructor then runs earlier, which is the fix but is a change"
fix_exception: restructure
stability: preview
ported_from: [eslint/no-this-before-super]
since: 0.1.0
---

In the constructor of a class that extends another, `this` and `super.x` are used only after
`super()` has been called.

**Why:** Before `super()` runs, `this` is not initialised and touching it throws a ReferenceError.

```snipe
native: js/no-this-before-super
message:
  why: "Before `super()` runs, `this` is not initialised and touching it throws a ReferenceError"
  after_fix: "`super()` runs before `this` is used, so the constructor no longer throws a `ReferenceError`"
```

## How to fix

1. Move the `super(...)` call above the first use of `this`.
2. If the base class needs a value computed from `this`, compute it into a local first.

## Examples

### JavaScript

#### Don't

```js
class Cat extends Animal {
  constructor() {
    this.lives = 9;
    super();
  }
}
```

#### Do

```js
class Cat extends Animal {
  constructor() {
    super();
    this.lives = 9;
  }
}
```

### JSX

#### Don't

```jsx
class Cat extends Animal {
  constructor() {
    this.lives = 9;
    super();
  }
}
```

#### Do

```jsx
class Cat extends Animal {
  constructor() {
    super();
    this.lives = 9;
  }
}
```
