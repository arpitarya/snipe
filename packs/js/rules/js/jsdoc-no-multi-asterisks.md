---
id: js/jsdoc-no-multi-asterisks
title: "One asterisk per JSDoc line"
languages: [javascript, jsx, typescript, tsx]
fix: auto
stability: preview
ported_from: [eslint-plugin-jsdoc/no-multi-asterisks]
since: 0.5.0
---

Each line of a JSDoc block starts with a single `*`, and the block ends `*/`, not `**/`. Markdown bold after the `* ` (` * **Note**`) is fine.

**Why:** An extra asterisk becomes part of the description text (or bold markup) in rendered docs.

```snipe
match:
  kind: comment
  all:
    - regex: '^/\*\*[^*/]'
    - any:
        - regex: '\n[ \t]*\*\*'
        - regex: '[ \t]\*\*+/$'
at: { regex: '(?m)\n[ \t]*((?:\*\*)[^\n]*)' }
message:
  what: "A JSDoc line starts with more than one `*`, or the block ends with `**/` (line $$LINE)"
  why: "The extra asterisk is read as part of the description text or as bold markup, so rendered docs show stray characters"
  after_fix: "The extra asterisks are removed so each line starts with one `*` and the block ends `*/`; comment layout only, the wording and the code are unchanged"
fix:
  - edit-text: { pattern: '(\n[ \t]*)\*\*+([^/])', replace: '${1}*${2}' }
  - edit-text: { pattern: '([ \t\n])\*\*+/\z', replace: '${1}*/' }
```

## How to fix

1. Remove the extra `*` at the start of the line, or before the closing `/`.

## Examples

### JavaScript

#### Don't

```js
/**
 ** Starts the server.
 */
function start() {}
```

#### Do

```js
/**
 * Starts the server.
 */
function start() {}
```

### JSX

#### Don't

```jsx
/**
 ** Starts the server.
 */
function start() {}
```

#### Do

```jsx
/**
 * Starts the server.
 */
function start() {}
```

### TypeScript

#### Don't

```ts
/**
 ** Starts the server.
 */
function start() {}
```

#### Do

```ts
/**
 * Starts the server.
 */
function start() {}
```

### TSX

#### Don't

```tsx
/**
 ** Starts the server.
 */
function start() {}
```

#### Do

```tsx
/**
 * Starts the server.
 */
function start() {}
```
