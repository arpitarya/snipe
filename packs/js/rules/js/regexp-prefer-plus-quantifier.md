---
id: js/regexp-prefer-plus-quantifier
title: "`{1,}` is written `+`"
languages: [javascript, jsx, typescript, tsx]
fix: auto
stability: preview
ported_from: [eslint-plugin-regexp/prefer-plus-quantifier]
since: 0.5.0
---

The quantifier `{1,}` is written `+`.

**Why:** It is the usual form.

```snipe
native: js/regexp-prefer-plus-quantifier
message:
  why: "It is the usual form"
  after_fix: "`{1,}` is written `+`; what matches does not change"
```

## Examples

### JavaScript

#### Don't

```js
const re = /a{1,}/;
```

#### Do

```js
const re = /a+/;
```

### JSX

#### Don't

```jsx
const re = /a{1,}/;
```

#### Do

```jsx
const re = /a+/;
```

### TypeScript

#### Don't

```ts
const re = /a{1,}/;
```

#### Do

```ts
const re = /a+/;
```

### TSX

#### Don't

```tsx
const re = /a{1,}/;
```

#### Do

```tsx
const re = /a+/;
```
