---
id: js/no-unused-private-class-members
title: "Every private class member is read"
languages: [javascript, jsx, typescript, tsx]
fix: auto
fix_reason: "auto for a member nothing names: a method, or a field with no value or a value that can do nothing (a literal, a function, …); a field whose value could have an effect, or one that is still written, keeps its writes and is removed by hand"
fix_exception: restructure
stability: preview
ported_from: [eslint/no-unused-private-class-members]
since: 0.1.0
---

A private field, method or accessor (`#name`) is read somewhere in its class; only being written
doesn't count.

**Why:** A private member nothing reads is dead code, since nothing outside the class can reach it.

```snipe
native: js/no-unused-private-class-members
message:
  why: "A private member nothing reads is dead code, since nothing outside the class can reach it"
  after_fix: "The unused private member is gone, so the class holds only what it uses"
```

## How to fix

1. Check that nothing needs the member's value.
2. Remove the member and the writes to it, or read it where it was meant to be used.

## Examples

### JavaScript

#### Don't

```js
class Counter {
  #count = 0;
  #unused = 1;
  get value() {
    return this.#count;
  }
}
```

#### Do

```js
class Counter {
  #count = 0;
  get value() {
    return this.#count;
  }
}
```

### JSX

#### Don't

```jsx
class Counter {
  #count = 0;
  #unused = 1;
  get value() {
    return this.#count;
  }
}
```

#### Do

```jsx
class Counter {
  #count = 0;
  get value() {
    return this.#count;
  }
}
```

### TypeScript

#### Don't

```ts
class Counter {
  #count = 0;
  #unused = 1;
  get value() {
    return this.#count;
  }
}
```

#### Do

```ts
class Counter {
  #count = 0;
  get value() {
    return this.#count;
  }
}
```

### TSX

#### Don't

```tsx
class Counter {
  #count = 0;
  #unused = 1;
  get value() {
    return this.#count;
  }
}
```

#### Do

```tsx
class Counter {
  #count = 0;
  get value() {
    return this.#count;
  }
}
```
