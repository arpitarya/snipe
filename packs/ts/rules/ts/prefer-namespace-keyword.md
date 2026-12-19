---
id: ts/prefer-namespace-keyword
title: "namespace, not module, for a TypeScript namespace"
languages: [typescript, tsx]
fix: auto
stability: preview
ported_from: [typescript-eslint/prefer-namespace-keyword]
since: 0.1.0
---

A TypeScript namespace is declared with `namespace`, not `module`; `declare module "x"` is
unaffected.

**Why:** `module Foo {}` is the old spelling and is easy to confuse with an external module
declaration.

```snipe
match:
  kind: module
  all:
    - has: { field: name, kind: identifier, pattern: $NAME }
    - has: { field: body, pattern: $BODY }
at: "$NAME"
message:
  what: "`module $NAME` uses the old spelling of a namespace"
  why: "`module Foo {}` is the old spelling and is easy to confuse with an external module declaration such as `declare module \"x\"`"
  after_fix: "It becomes `namespace $NAME`, the same declaration; only the keyword changes"
fix: "namespace $NAME $BODY"
```

## Examples

### TypeScript

#### Don't

```ts
module Shapes {
  export const sides = 4;
}
```

#### Do

```ts
namespace Shapes {
  export const sides = 4;
}
```

### TSX

#### Don't

```tsx
module Shapes {
  export const sides = 4;
}
```

#### Do

```tsx
namespace Shapes {
  export const sides = 4;
}
```
