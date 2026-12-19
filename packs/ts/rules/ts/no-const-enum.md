---
id: ts/no-const-enum
title: "enum, not const enum"
languages: [typescript, tsx]
fix: auto
stability: preview
ported_from: [biome/suspicious/noConstEnum]
since: 0.5.0
---

An enum is declared without `const`.

**Why:** A `const enum` is erased at compile time, which breaks under `isolatedModules` (Babel, esbuild, SWC) and across package boundaries.

```snipe
match:
  pattern: "const enum $NAME { $$$BODY }"
at: "$NAME"
message:
  what: "`const enum $NAME` is erased at compile time"
  why: "A `const enum` is inlined and erased, which breaks under `isolatedModules` (Babel, esbuild, SWC) and across package boundaries where the enum's source is not compiled together"
  after_fix: "`$NAME` becomes a plain `enum` with the same members; it now exists at run time, so it adds a little emitted code but works under every compiler"
fix: "enum $NAME { $$$BODY }"
```

## Examples

### TypeScript

#### Don't

```ts
const enum Color {
  Red,
  Blue,
}
```

#### Do

```ts
enum Color {
  Red,
  Blue,
}
```

#### Fixed

```ts
enum Color { Red,
  Blue, }
```

### TSX

#### Don't

```tsx
const enum Color {
  Red,
  Blue,
}
```

#### Do

```tsx
enum Color {
  Red,
  Blue,
}
```

#### Fixed

```tsx
enum Color { Red,
  Blue, }
```
