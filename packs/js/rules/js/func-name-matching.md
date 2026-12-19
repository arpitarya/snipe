---
id: js/func-name-matching
title: "A named function expression has the name it is assigned to"
languages: [javascript, jsx, typescript, tsx]
fix: manual
fix_reason: "which of the two names is right is the author's"
fix_exception: value
stability: preview
ported_from: [eslint/func-name-matching]
since: 0.5.0
---

A function expression with a name, assigned to a variable, a property or an object key, has that same name: `const save = function save() {}`, not `function store() {}`.

**Why:** Stack traces show the function's own name; when it differs from the binding, the trace points nowhere a reader can search.

```snipe
match:
  any:
    - kind: variable_declarator
      has: { field: name, pattern: $BINDING }
      all: [{ has: { field: value, kind: function_expression, has: { field: name, kind: identifier, pattern: $FN } } }]
      not: { pattern: { context: "var $X = function $X($$$P) { $$$S }", selector: variable_declarator } }
    - pattern: "$O.$BINDING = function $FN($$$P) { $$$S }"
      not: { pattern: "$Q.$X = function $X($$$R) { $$$T }" }
    - kind: pair
      has: { field: key, pattern: $BINDING }
      all: [{ has: { field: value, kind: function_expression, has: { field: name, kind: identifier, pattern: $FN } } }]
      not: { pattern: { context: "({ $X: function $X($$$P) { $$$S } })", selector: pair } }
at: "$BINDING"
message:
  what: "`$BINDING` is assigned a function expression named `$FN`"
  why: "A stack trace shows the function's own name, not the variable's, so a name that differs from the binding sends the reader to something they cannot search for"
  after_fix: "Giving both the same name, or dropping the function's own name, makes traces match the code; behaviour is unchanged unless the function refers to itself as `$FN`, which you then update"
```

## How to fix

1. Give the function expression the name it is assigned to, or drop its own name so it takes that one.

## Examples

### JavaScript

#### Don't

```js
const save = function store(record) {
  db.put(record);
};
```

#### Do

```js
const save = function save(record) {
  db.put(record);
};
```


### JSX

#### Don't

```jsx
const save = function store(record) {
  db.put(record);
};
```

#### Do

```jsx
const save = function save(record) {
  db.put(record);
};
```


### TypeScript

#### Don't

```ts
const save = function store(record) {
  db.put(record);
};
```

#### Do

```ts
const save = function save(record) {
  db.put(record);
};
```


### TSX

#### Don't

```tsx
const save = function store(record) {
  db.put(record);
};
```

#### Do

```tsx
const save = function save(record) {
  db.put(record);
};
```
