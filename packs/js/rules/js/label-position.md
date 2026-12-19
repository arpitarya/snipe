---
id: js/label-position
title: "Only loops and switches are labelled"
languages: [javascript, jsx, typescript, tsx]
fix: manual
fix_reason: "what the label was for, and how to write it without one, is the author's"
fix_exception: restructure
stability: preview
ported_from: [eslint-plugin-sonarjs/label-position]
since: 0.5.0
---

A label is put only on a loop or a `switch`, where `break` and `continue` can use it.

**Why:** A label on any other statement is almost always a leftover, or an object literal's key mistaken for a statement.

```snipe
match:
  kind: labeled_statement
  has: {field: label, pattern: $LABEL}
  not:
    has:
      field: body
      any:
        - kind: for_statement
        - kind: for_in_statement
        - kind: while_statement
        - kind: do_statement
        - kind: switch_statement
at: "$LABEL"
message:
  what: "The label `$LABEL` is on a statement that is not a loop or a `switch`"
  why: "A `break` or `continue` can only use a label on a loop or `switch`; on any other statement it is almost always a leftover, or an object literal's key mistaken for a statement"
  after_fix: "You remove the label, or move it onto the loop it was meant to name; removing it changes nothing at run time unless a `break $LABEL` still points at it, which you must then rewrite"
```

## How to fix

1. Remove the label, or move it onto the loop it was meant to name.

## Examples

### JavaScript

#### Don't

```js
found: {
  if (ready) break found;
  run();
}
```

#### Do

```js
outer: for (const row of rows) {
  for (const cell of row) {
    if (cell) continue outer;
  }
}
```


### JSX

#### Don't

```jsx
found: {
  if (ready) break found;
  run();
}
```

#### Do

```jsx
outer: for (const row of rows) {
  for (const cell of row) {
    if (cell) continue outer;
  }
}
```


### TypeScript

#### Don't

```ts
found: {
  if (ready) break found;
  run();
}
```

#### Do

```ts
outer: for (const row of rows) {
  for (const cell of row) {
    if (cell) continue outer;
  }
}
```


### TSX

#### Don't

```tsx
found: {
  if (ready) break found;
  run();
}
```

#### Do

```tsx
outer: for (const row of rows) {
  for (const cell of row) {
    if (cell) continue outer;
  }
}
```
