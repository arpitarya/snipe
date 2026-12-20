---
id: js/jsdoc-require-param-name
title: "@param names its parameter"
languages: [javascript, jsx, typescript, tsx]
fix: manual
fix_reason: "which parameter the tag is for is the author's to say"
fix_exception: value
stability: preview
ported_from: [eslint-plugin-jsdoc/require-param-name]
since: 0.5.0
---

A JSDoc `@param` tag names the parameter it documents.

**Why:** A `@param` with only a type cannot be matched to a parameter, so tools ignore it.

```snipe
match:
  kind: comment
  all:
  - regex: ^/\*\*[^*/]
  - regex: (?m)^[ \t]*(?:/\*\*|\*)[ \t]*@(?:param|arg|argument)\b[ \t]*(?:\{(?:[^{}\n]|\{(?:[^{}\n]|\{[^{}\n]*\})*\})*\})?[ \t]*(?:\*/|\r?\n[ \t]*\*(?:[ \t]*@|[ \t]*\r?\n|/))
at: { regex: '(?m)^[ \t]*(?:/\*\*|\*)[ \t]*(@(?:param|arg|argument)\b[ \t]*(?:\{(?:[^{}\n]|\{(?:[^{}\n]|\{[^{}\n]*\})*\})*\})?)[ \t]*(?:\*/|\r?\n[ \t]*\*(?:[ \t]*@|[ \t]*\r?\n|/))' }
message:
  what: "A JSDoc `@param` tag has a type but no parameter name (line $$LINE)"
  why: "A `@param` with only a type cannot be matched to a parameter, so tools ignore it and the parameter stays undocumented"
  after_fix: "You write the name of the parameter the tag documents after its type; tools can then match the tag to the signature. Which parameter it is for is yours to say"
```

## How to fix

1. Write the parameter's name after the `@param` type.

## Examples

### JavaScript

#### Don't

```js
/**
 * Greets someone.
 * @param {string}
 */
function greet(name) {}
```

#### Do

```js
/**
 * Greets someone.
 * @param {string} name Who to greet.
 */
function greet(name) {}
```

### JSX

#### Don't

```jsx
/**
 * Greets someone.
 * @param {string}
 */
function greet(name) {}
```

#### Do

```jsx
/**
 * Greets someone.
 * @param {string} name Who to greet.
 */
function greet(name) {}
```

### TypeScript

#### Don't

```ts
/**
 * Greets someone.
 * @param {string}
 */
function greet(name) {}
```

#### Do

```ts
/**
 * Greets someone.
 * @param {string} name Who to greet.
 */
function greet(name) {}
```

### TSX

#### Don't

```tsx
/**
 * Greets someone.
 * @param {string}
 */
function greet(name) {}
```

#### Do

```tsx
/**
 * Greets someone.
 * @param {string} name Who to greet.
 */
function greet(name) {}
```
