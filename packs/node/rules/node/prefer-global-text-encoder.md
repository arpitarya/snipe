---
id: node/prefer-global-text-encoder
title: "Use the global TextEncoder"
languages: [javascript, jsx, typescript, tsx]
fix: suggest
fix_reason: "a bundler for the browser may resolve `util` to a polyfill package rather than Node's built-in, which the global is not"
stability: preview
ported_from: [eslint-plugin-n/prefer-global/text-encoder]
since: 0.5.0
---

Code uses the global `TextEncoder` rather than importing it from `util` (the upstream default, `"always"`). Reported: a `require` or `import` that binds only that name, which the fix removes; other shapes are left alone.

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
              not: { has: { any: [{kind: pair_pattern}, {kind: rest_pattern}, {kind: object_assignment_pattern}, {kind: shorthand_property_identifier_pattern, not: { regex: '^(TextEncoder)$' }}] } }
      not: { has: { kind: variable_declarator, nthChild: { position: 2, ofRule: { kind: variable_declarator } } } }
    - kind: import_statement
      has: { field: source, pattern: $M }
      all:
        - has:
            kind: import_clause
            has: { kind: named_imports, has: { kind: import_specifier } }
            not: { has: { any: [{kind: identifier}, {kind: namespace_import}] } }
        - not: { has: { kind: import_clause, has: { kind: named_imports, has: { kind: import_specifier, any: [{has: {field: alias, regex: "."}}, {not: {regex: '^(TextEncoder)$'}}] } } } }
    - pattern: const TextEncoder = require($M).TextEncoder
    - pattern: let TextEncoder = require($M).TextEncoder
    - pattern: var TextEncoder = require($M).TextEncoder
constraints:
  M: { regex: '^.(node:)?util.$' }
message: "`TextEncoder` is a global; drop this import"
fix:
  - remove
```

## Examples

### JavaScript

#### Don't

```js
const { TextEncoder } = require("util");
const bytes = new TextEncoder().encode(text);
```

#### Do

```js
const bytes = new TextEncoder().encode(text);
```

### JSX

#### Don't

```jsx
const { TextEncoder } = require("util");
const bytes = new TextEncoder().encode(text);
```

#### Do

```jsx
const bytes = new TextEncoder().encode(text);
```

### TypeScript

#### Don't

```ts
const { TextEncoder } = require("util");
const bytes = new TextEncoder().encode(text);
```

#### Do

```ts
const bytes = new TextEncoder().encode(text);
```

### TSX

#### Don't

```tsx
const { TextEncoder } = require("util");
const bytes = new TextEncoder().encode(text);
```

#### Do

```tsx
const bytes = new TextEncoder().encode(text);
```
