---
id: ts/type-error
title: "TypeScript's own errors"
languages: [typescript, tsx]
fix: manual
fix_reason: "TypeScript 7.1's API offers no code fixes yet, so each error is fixed by hand"
fix_pending: "suggest-choices; needs TS language-service code fixes (W-105)"
stability: preview
tags: [types]
since: 0.3.0
---

A file has none of the errors the project's own TypeScript reports for it.

**Why:** These are the errors `tsc` would stop on; reporting them with the rest of the check means
one run, one report, and no second tool to wire up.

```snipe
native: ts-type-error
message:
  why: "These are the errors `tsc` would stop on, so the code does not type-check and may fail or misbehave at run time"
  after_fix: "Read the `TS` code and message in the finding and fix the code, or the type it is checked against, as `tsc` would ask; no automatic fix is offered yet"
```

## How to fix

1. Read the TypeScript error code and message in the finding (`TS2322: …`).
2. Fix the code, or the type it is checked against, the way `tsc` would ask you to.

## Examples

### TypeScript

#### Don't

```ts
export const port: number = "8080";
```

#### Do

```ts
export const port: number = 8080;
```

### TSX

#### Don't

```tsx
export const port: number = "8080";
```

#### Do

```tsx
export const port: number = 8080;
```
