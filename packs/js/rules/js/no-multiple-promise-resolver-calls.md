---
id: js/no-multiple-promise-resolver-calls
title: "A promise executor calls `resolve` or `reject` once on each path"
languages: [javascript, jsx, typescript, tsx]
fix: manual
fix_reason: "whether the late call needs a `return` before it, an `else`, or should go is the author's"
fix_exception: restructure
stability: preview
ported_from: [eslint-plugin-unicorn/no-multiple-promise-resolver-calls]
since: 0.8.0
---

Inside the executor of `new Promise((resolve, reject) => …)`, a call to `resolve` or `reject` is reported when an earlier call to either can reach it on some path: a missing `return` after `reject(error)`, a call in a loop that can run again, or `reject` in a `catch` that code after `resolve` can throw into. Mutually exclusive branches pass, and so does `resolve(mayThrow())` with `reject` in the `catch`, because the throw comes before `resolve` runs. A call to the global `process.exit()` ends its path. Only an inline executor that is the only argument to the global `Promise`, and only direct calls to its first two parameters, are checked; callbacks inside the executor are their own functions and are not followed. Behaviour of eslint-plugin-unicorn's rule as its documentation describes it (read, not copied), on snipe's JavaScript flow walk.

**Why:** A promise settles once: every call after the first is silently ignored, so the code that looks like it rejects or resolves does nothing, and the bug is usually a missing `return`.

```snipe
native: js/no-multiple-promise-resolver-calls
message:
  why: "A promise settles once, so this call is silently ignored on the paths where an earlier `resolve` or `reject` already ran"
  after_fix: "Each path calls `resolve` or `reject` once, so the call that settles the promise is the one the code means"
```

## How to fix

1. Add a `return` after the earlier call, or put the two calls in branches that exclude each other (`if`/`else`).
2. In a `try`, move code that can throw before `resolve`, or out of the `try`.

## Examples

### JavaScript

#### Don't

```js
new Promise((resolve, reject) => {
  if (error) {
    reject(error);
  }
  resolve(value);
});
```

#### Do

```js
new Promise((resolve, reject) => {
  if (error) {
    reject(error);
    return;
  }
  resolve(value);
});
```

### JSX

#### Don't

```jsx
new Promise((resolve, reject) => {
  if (error) {
    reject(error);
  }
  resolve(value);
});
```

#### Do

```jsx
new Promise((resolve, reject) => {
  if (error) {
    reject(error);
    return;
  }
  resolve(value);
});
```

### TypeScript

#### Don't

```ts
new Promise<string>((resolve, reject) => {
  if (error) {
    reject(error);
  }
  resolve(value);
});
```

#### Do

```ts
new Promise<string>((resolve, reject) => {
  if (error) {
    reject(error);
    return;
  }
  resolve(value);
});
```

### TSX

#### Don't

```tsx
new Promise<string>((resolve, reject) => {
  if (error) {
    reject(error);
  }
  resolve(value);
});
```

#### Do

```tsx
new Promise<string>((resolve, reject) => {
  if (error) {
    reject(error);
    return;
  }
  resolve(value);
});
```
