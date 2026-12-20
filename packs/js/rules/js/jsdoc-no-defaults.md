---
id: js/jsdoc-no-defaults
title: "Defaults in the signature, not in JSDoc"
languages: [javascript, jsx, typescript, tsx]
fix: suggest
fix_reason: "the default leaves the documentation; the author checks the signature carries the same one"
stability: preview
ported_from: [eslint-plugin-jsdoc/no-defaults]
since: 0.5.0
---

A `@param` is not given a default in JSDoc (`[name=value]`); the default is written in the function signature and the tag says `[name]`.

**Why:** A default written only in the comment can drift from the one the code applies, and TypeScript ignores it.

```snipe
match:
  kind: comment
  all:
    - regex: '^/\*\*[^*/]'
    - regex: '(^/\*\*|\n)[ \t]*(\*[ \t]*)?@(param|arg|argument)[ \t]*(\{[^}\n]*\}[ \t]*)?\[[^\]=\s]+='
at: { regex: '(?m)(?:^/\*\*|\n)[ \t]*(?:\*[ \t]*)?((?:@(?:param|arg|argument)[ \t]*(?:\{[^}\n]*\}[ \t]*)?\[[^\]=\s]+=)[^\n]*)' }
message:
  what: "A JSDoc `@param` gives its parameter a default as `[name=value]` (line $$LINE)"
  why: "A default written only in the comment can drift from the one the code applies, and TypeScript ignores it, so the doc can state a value the function does not use"
  after_fix: "The tag becomes `[name]` and the default is left to the signature; the code is unchanged, but check that the signature already carries the same default, since the comment's value is dropped"
fix:
  - edit-text: { pattern: '(@(?:param|arg|argument)[ \t]*(?:\{[^}\n]*\}[ \t]*)?\[[^\]=\s]+)=[^\[\]\n]*\]', replace: '${1}]' }
```

## How to fix

1. Put the default in the signature: `function greet(name = "you")`.
2. Remove `=value` from the tag, leaving `@param {string} [name]`.

## Examples

### JavaScript

#### Don't

```js
/**
 * Greets someone.
 * @param {string} [name="you"] who to greet
 */
function greet(name = "you") {}
```

#### Do

```js
/**
 * Greets someone.
 * @param {string} [name] who to greet
 */
function greet(name = "you") {}
```

### JSX

#### Don't

```jsx
/**
 * Greets someone.
 * @param {string} [name="you"] who to greet
 */
function greet(name = "you") {}
```

#### Do

```jsx
/**
 * Greets someone.
 * @param {string} [name] who to greet
 */
function greet(name = "you") {}
```

### TypeScript

#### Don't

```ts
/**
 * Greets someone.
 * @param {string} [name="you"] who to greet
 */
function greet(name = "you") {}
```

#### Do

```ts
/**
 * Greets someone.
 * @param {string} [name] who to greet
 */
function greet(name = "you") {}
```

### TSX

#### Don't

```tsx
/**
 * Greets someone.
 * @param {string} [name="you"] who to greet
 */
function greet(name = "you") {}
```

#### Do

```tsx
/**
 * Greets someone.
 * @param {string} [name] who to greet
 */
function greet(name = "you") {}
```
