---
id: stencil/decorators-context
title: "Stencil decorators only inside @Component classes"
languages: [typescript, tsx]
fix: suggest
fix_reason: "a Stencil decorator outside a @Component class does nothing, so it is removed; the reviewer confirms the class was not meant to be a component"
fix_exception: restructure
stability: preview
ported_from: [stencil/decorators-context]
since: 0.1.0
---

`@Prop`, `@State`, `@Element`, `@Method`, `@Watch`, `@Listen`, `@Event` and `@AttachInternals`
appear only in a class decorated with `@Component`.

**Why:** Outside a component Stencil ignores them, so the code silently does nothing.

```snipe
native: stencil/decorators-context
message:
  why: "Outside a component Stencil ignores them, so the code silently does nothing"
  after_fix: "The decorators sit in a `@Component` class, so Stencil applies them instead of ignoring them"
```

## How to fix

1. Make the class a `@Component`, or remove the Stencil decorators.

## Examples

### TypeScript

#### Don't

```ts
export class Store {
  @State() count = 0;
}
```

#### Do

```ts
export class Store {
  count = 0;
}
```

### TSX

#### Don't

```tsx
export class Store {
  @State() count = 0;
}
```

#### Do

```tsx
export class Store {
  count = 0;
}
```
