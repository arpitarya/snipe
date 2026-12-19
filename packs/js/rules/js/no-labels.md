---
id: js/no-labels
title: "No labels"
languages: [javascript, jsx, typescript, tsx]
fix: manual
fix_reason: "replacing a labelled jump means restructuring the loops, often into a function with a `return`"
fix_exception: restructure
stability: preview
ported_from: [eslint/no-labels]
since: 0.5.0
---

Statements are not labelled, and `break`/`continue` take no label.

**Why:** Labels are rare enough that readers misread them, and they are mostly a `goto` in disguise.

```snipe
match:
  kind: labeled_statement
  has: { field: label, pattern: $L }
at: "$L"
message:
  what: "The statement is labelled `$L`"
  why: "Labels are rare enough that readers misread them, and a labelled `break` or `continue` is mostly a `goto` in disguise that hides where control goes"
  after_fix: "You move the nested loops into a function and `return` from it, which means restructuring them; control flow then reads top to bottom without a jump"
```

## How to fix

1. Move the nested loops into a function and `return` from it.

## Examples

### JavaScript

#### Don't

```js
outer: for (const a of as) {
  for (const b of bs) {
    if (a === b) break outer;
  }
}
```

#### Do

```js
function find() {
  for (const a of as) {
    for (const b of bs) {
      if (a === b) return;
    }
  }
}
```

### JSX

#### Don't

```jsx
outer: for (const a of as) {
  for (const b of bs) {
    if (a === b) break outer;
  }
}
```

#### Do

```jsx
function find() {
  for (const a of as) {
    for (const b of bs) {
      if (a === b) return;
    }
  }
}
```

### TypeScript

#### Don't

```ts
outer: for (const a of as) {
  for (const b of bs) {
    if (a === b) break outer;
  }
}
```

#### Do

```ts
function find() {
  for (const a of as) {
    for (const b of bs) {
      if (a === b) return;
    }
  }
}
```

### TSX

#### Don't

```tsx
outer: for (const a of as) {
  for (const b of bs) {
    if (a === b) break outer;
  }
}
```

#### Do

```tsx
function find() {
  for (const a of as) {
    for (const b of bs) {
      if (a === b) return;
    }
  }
}
```
