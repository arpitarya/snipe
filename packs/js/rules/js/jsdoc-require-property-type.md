---
id: js/jsdoc-require-property-type
title: "@property has a type"
languages: [javascript, jsx]
fix: manual
fix_reason: "the type is the author's to name; snipe cannot infer it"
fix_exception: value
stability: preview
ported_from: [eslint-plugin-jsdoc/require-property-type]
since: 0.5.0
---

In JavaScript, a JSDoc `@property` tag gives the property's `{type}`. TypeScript files are not checked (the plugin's TypeScript preset turns this rule off).

**Why:** The JSDoc type is the only type the property has in JavaScript; editors and `checkJs` read it.

```snipe
match:
  kind: comment
  all:
  - regex: ^/\*\*[^*/]
  - regex: (?m)^[ \t]*(?:/\*\*|\*)[ \t]*@(?:property|prop)(?:[ \t]+[^{\s]|[ \t]*(?:\*/|\r?\n[ \t]*\*(?:[ \t]*@|[ \t]*\r?\n|/)))
at: { regex: '(?m)^[ \t]*(?:/\*\*|\*)[ \t]*((?:@(?:property|prop)(?:[ \t]+[^{\s]|[ \t]*(?:\*/|$)))[^\n]*)' }
message:
  what: "A JavaScript JSDoc `@property` tag has no `{type}` (line $$LINE)"
  why: "The JSDoc type is the only type the property has in JavaScript, so without it editors and `checkJs` treat the property as `any`"
  after_fix: "You write the property's type in braces between `@property` and its name; `checkJs` then checks uses of the property against it, so some code may be reported. The type is yours to name"
```

## How to fix

1. Write the property's type in braces between `@property` and its name.

## Examples

### JavaScript

#### Don't

```js
/**
 * @typedef {object} Point
 * @property x Across.
 */
```

#### Do

```js
/**
 * @typedef {object} Point
 * @property {number} x Across.
 */
```

### JSX

#### Don't

```jsx
/**
 * @typedef {object} Point
 * @property x Across.
 */
```

#### Do

```jsx
/**
 * @typedef {object} Point
 * @property {number} x Across.
 */
```
