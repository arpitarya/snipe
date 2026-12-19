---
id: js/no-case-declarations
title: "No let, const, function or class directly in a case"
languages: [javascript, jsx, typescript, tsx]
fix: suggest
fix_reason: "the braces end the declaration's scope at the case, so another case that reads it no longer can, which the fix does not check"
stability: preview
ported_from: [eslint/no-case-declarations]
since: 0.1.0
---

A `let`, `const`, `function` or `class` inside a `case` sits in a block `{ … }` of its own.

**Why:** Declarations in a case are scoped to the whole `switch`, so another case can see them
uninitialised.

```snipe
match:
  any:
    - kind: lexical_declaration
    - kind: class_declaration
    - kind: function_declaration
  inside:
    stopBy: neighbor
    any: [{ kind: switch_case }, { kind: switch_default }]
    pattern: $CASE
    has: { regex: '^:$', pattern: $$COLON }
at: "$COLON"
message:
  what: "A `let`, `const`, `function` or `class` sits directly in a `case` clause, so it belongs to the whole `switch` (line $$LINE)"
  why: "The declaration is scoped to the whole switch block, so another `case` can see its name before it is initialised and a repeated name in two cases is an error"
  after_fix: "Braces around the case body end the declaration's scope at that case; a later case that read the name no longer can, which the fix does not check"
fix:
  - insert-after: { target: $COLON, text: " {" }
  - insert-after: { target: $CASE, text: "}", line: true }
```

## How to fix

1. Wrap the case's statements in `{ … }`.
2. If another case uses the declaration, move it above the `switch`.

## Examples

### JavaScript

#### Don't

```js
switch (kind) {
  case "a":
    const n = 1;
    use(n);
    break;
}
```

#### Do

```js
switch (kind) {
  case "a": {
    const n = 1;
    use(n);
    break;
  }
}
```

### JSX

#### Don't

```jsx
switch (kind) {
  case "a":
    const n = 1;
    use(n);
    break;
}
```

#### Do

```jsx
switch (kind) {
  case "a": {
    const n = 1;
    use(n);
    break;
  }
}
```

### TypeScript

#### Don't

```ts
switch (kind) {
  case "a":
    const n = 1;
    use(n);
    break;
}
```

#### Do

```ts
switch (kind) {
  case "a": {
    const n = 1;
    use(n);
    break;
  }
}
```

### TSX

#### Don't

```tsx
switch (kind) {
  case "a":
    const n = 1;
    use(n);
    break;
}
```

#### Do

```tsx
switch (kind) {
  case "a": {
    const n = 1;
    use(n);
    break;
  }
}
```
