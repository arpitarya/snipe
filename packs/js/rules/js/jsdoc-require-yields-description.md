---
id: js/jsdoc-require-yields-description
title: "@yields says what is yielded"
languages: [javascript, jsx, typescript, tsx]
fix: manual
fix_reason: "the description is the author's words"
fix_exception: authored
stability: preview
ported_from: [eslint-plugin-jsdoc/require-yields-description]
since: 0.5.0
---

A JSDoc `@yields` tag carries a description of the yielded values.

**Why:** A type alone rarely says what each yielded value means.

```snipe
match:
  kind: comment
  all:
  - regex: ^/\*\*[^*/]
  - regex: (?m)^[ \t]*(?:/\*\*|\*)[ \t]*@yields?\b[ \t]*(?:\{(?:[^{}\n]|\{(?:[^{}\n]|\{[^{}\n]*\})*\})*\}[ \t]*)?[ \t]*(?:\*/|\r?\n[ \t]*\*(?:[ \t]*@|[ \t]*\r?\n|/))
at: { regex: '(?m)^[ \t]*(?:/\*\*|\*)[ \t]*(@yields?\b[ \t]*(?:\{(?:[^{}\n]|\{(?:[^{}\n]|\{[^{}\n]*\})*\})*\}[ \t]*)?)[ \t]*(?:\*/|\r?\n[ \t]*\*(?:[ \t]*@|[ \t]*\r?\n|/))' }
message:
  what: "A JSDoc `@yields` tag has a type but no description of the yielded values (line $$LINE)"
  why: "A type alone rarely says what each yielded value means, so consumers must read the generator's body to find out"
  after_fix: "You write what each yielded value is after the type; documentation only, and the wording is yours to decide"
```

## How to fix

1. After the `@yields` type, write what each yielded value is.

## Examples

### JavaScript

#### Don't

```js
/**
 * Counts from zero.
 * @yields {number}
 */
function* ids() {
  let n = 0;
  while (true) yield n++;
}
```

#### Do

```js
/**
 * Counts from zero.
 * @yields {number} The next id.
 */
function* ids() {
  let n = 0;
  while (true) yield n++;
}
```

### JSX

#### Don't

```jsx
/**
 * Counts from zero.
 * @yields {number}
 */
function* ids() {
  let n = 0;
  while (true) yield n++;
}
```

#### Do

```jsx
/**
 * Counts from zero.
 * @yields {number} The next id.
 */
function* ids() {
  let n = 0;
  while (true) yield n++;
}
```

### TypeScript

#### Don't

```ts
/**
 * Counts from zero.
 * @yields {number}
 */
function* ids() {
  let n = 0;
  while (true) yield n++;
}
```

#### Do

```ts
/**
 * Counts from zero.
 * @yields {number} The next id.
 */
function* ids() {
  let n = 0;
  while (true) yield n++;
}
```

### TSX

#### Don't

```tsx
/**
 * Counts from zero.
 * @yields {number}
 */
function* ids() {
  let n = 0;
  while (true) yield n++;
}
```

#### Do

```tsx
/**
 * Counts from zero.
 * @yields {number} The next id.
 */
function* ids() {
  let n = 0;
  while (true) yield n++;
}
```
