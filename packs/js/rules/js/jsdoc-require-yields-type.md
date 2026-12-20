---
id: js/jsdoc-require-yields-type
title: "@yields has a type"
languages: [javascript, jsx, typescript, tsx]
fix: manual
fix_reason: "the type is the author's to name; snipe cannot infer it"
fix_exception: value
stability: preview
ported_from: [eslint-plugin-jsdoc/require-yields-type]
since: 0.5.0
---

A JSDoc `@yields` tag gives the `{type}` of the yielded values.

**Why:** Without the type, consumers of the generator cannot check what they receive.

```snipe
match:
  kind: comment
  all:
  - regex: ^/\*\*[^*/]
  - regex: (?m)^[ \t]*(?:/\*\*|\*)[ \t]*@yields?(?:[ \t]+[^{\s]|[ \t]*(?:\*/|\r?\n[ \t]*\*(?:[ \t]*@|[ \t]*\r?\n|/)))
at: { regex: '(?m)^[ \t]*(?:/\*\*|\*)[ \t]*((?:@yields?(?:[ \t]+[^{\s]|[ \t]*(?:\*/|$)))[^\n]*)' }
message:
  what: "A JSDoc `@yields` tag has no `{type}` for the yielded values (line $$LINE)"
  why: "Without the type, consumers of the generator cannot check what they receive, so a wrong use of the values is not caught"
  after_fix: "You write the yielded values' type in braces right after `@yields`; tools can then check consumers against it, so some uses may be reported. The type is yours to name"
```

## How to fix

1. Write the yielded values' type in braces right after `@yields`.

## Examples

### JavaScript

#### Don't

```js
/**
 * Counts from zero.
 * @yields The next id.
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
 * @yields The next id.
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
 * @yields The next id.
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
 * @yields The next id.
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
