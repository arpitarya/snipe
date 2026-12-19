---
id: js/prefer-while
title: "while rather than for(;;) with only a condition"
languages: [javascript, jsx, typescript, tsx]
fix: auto
stability: preview
ported_from: [eslint-plugin-sonarjs/prefer-while]
since: 0.5.0
---

A `for` loop with no initialiser and no update is written as `while`.

**Why:** `while` says the same with less punctuation.

```snipe

match:
  kind: for_statement
  pattern: "for (; $C; ) $B"
at: "$C"
message:
  what: "A `for` loop with only the condition `$C` and no initialiser or update"
  why: "The two empty semicolons carry no information, so the loop looks like a full `for` and the reader has to notice that it is a plain condition loop"
  after_fix: "`while ($C)` replaces the head; the loop behaves the same"
fix: "while ($C) $B"
```

## Examples

### JavaScript

#### Don't

```js
for (; queue.length > 0; ) {
  run(queue.shift());
}
```

#### Do

```js
while (queue.length > 0) {
  run(queue.shift());
}
```

### JSX

#### Don't

```jsx
for (; queue.length > 0; ) {
  run(queue.shift());
}
```

#### Do

```jsx
while (queue.length > 0) {
  run(queue.shift());
}
```

### TypeScript

#### Don't

```ts
for (; queue.length > 0; ) {
  run(queue.shift());
}
```

#### Do

```ts
while (queue.length > 0) {
  run(queue.shift());
}
```

### TSX

#### Don't

```tsx
for (; queue.length > 0; ) {
  run(queue.shift());
}
```

#### Do

```tsx
while (queue.length > 0) {
  run(queue.shift());
}
```
