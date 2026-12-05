---
id: node/prefer-global-buffer
title: "Use the global Buffer"
languages: [javascript, jsx, typescript, tsx]
fix: suggest
fix_reason: "a bundler for the browser may resolve `buffer` to a polyfill package rather than Node's built-in, which the global is not"
stability: preview
ported_from: [eslint-plugin-n/prefer-global/buffer]
since: 0.5.0
---

Code uses the global `Buffer` rather than importing it from `buffer` (the upstream default, `"always"`). Reported: a `require` or `import` that binds only that name, which the fix removes; other shapes are left alone.

**Why:** The global is the same object as the module's export; the import is one more line that says nothing and invites the two to be confused.

```snipe
match:
  any:
    - any: [{kind: lexical_declaration}, {kind: variable_declaration}]
      has:
        kind: variable_declarator
        all:
          - has: { field: value, pattern: require($M) }
          - has:
              field: name
              kind: object_pattern
              has: { kind: shorthand_property_identifier_pattern }
              not: { has: { any: [{kind: pair_pattern}, {kind: rest_pattern}, {kind: object_assignment_pattern}, {kind: shorthand_property_identifier_pattern, not: { regex: '^(Buffer)$' }}] } }
      not: { has: { kind: variable_declarator, nthChild: { position: 2, ofRule: { kind: variable_declarator } } } }
    - kind: import_statement
      has: { field: source, pattern: $M }
      all:
        - has:
            kind: import_clause
            has: { kind: named_imports, has: { kind: import_specifier } }
            not: { has: { any: [{kind: identifier}, {kind: namespace_import}] } }
        - not: { has: { kind: import_clause, has: { kind: named_imports, has: { kind: import_specifier, any: [{has: {field: alias, regex: "."}}, {not: {regex: '^(Buffer)$'}}] } } } }
    - pattern: const Buffer = require($M).Buffer
    - pattern: let Buffer = require($M).Buffer
    - pattern: var Buffer = require($M).Buffer
constraints:
  M: { regex: '^.(node:)?buffer.$' }
message: "`Buffer` is a global; drop this import"
fix:
  - remove
```

## Examples

### JavaScript

#### Don't

```js
const { Buffer } = require("buffer");
const bytes = Buffer.from("hi");
```

#### Do

```js
const bytes = Buffer.from("hi");
```

### JSX

#### Don't

```jsx
const { Buffer } = require("buffer");
const bytes = Buffer.from("hi");
```

#### Do

```jsx
const bytes = Buffer.from("hi");
```

### TypeScript

#### Don't

```ts
const { Buffer } = require("buffer");
const bytes = Buffer.from("hi");
```

#### Do

```ts
const bytes = Buffer.from("hi");
```

### TSX

#### Don't

```tsx
const { Buffer } = require("buffer");
const bytes = Buffer.from("hi");
```

#### Do

```tsx
const bytes = Buffer.from("hi");
```
