---
id: redux-toolkit/no-blind-payload-return
title: "A reducer builds its state, not the action's payload"
languages: [javascript, jsx, typescript, tsx]
fix: suggest
fix_reason: "`return action.payload` in a slice whose `initialState` is an object literal becomes one assignment per key of it; a payload with other keys then stops reaching the state, which the reviewer confirms. Any other return is manual"
fix_exception: value
stability: preview
since: 0.1.0
---

A reducer doesn't return `action.payload` as the new state, return an object spreading
`...action.payload`, or `Object.assign` the payload onto an Immer draft.

**Why:** Whoever dispatches the action then decides the shape of the state, and a payload with a missing or
extra field changes it without the reducer knowing. *Style Guide, Priority B: Reducers Should Own the
State Shape.* The guide allows a spread for a form that edits every field; `redux-toolkit/recommended`
warns rather than errs.

```snipe
native: redux-toolkit/no-blind-payload-return
message:
  why: "Whoever dispatches the action then decides the shape of the state, and a payload with a missing or extra field changes it without the reducer knowing. *Style Guide, Priority B: Reducers Should Own the State Shape.* The guide allows a spread for a form that edits every field; `redux-toolkit/recommended` warns rather than errs"
  after_fix: "The reducer builds its state from the fields it owns, so a payload with extra fields no longer becomes state"
```

## How to fix

1. Copy the fields the state owns from the payload by name: `state.name = action.payload.name`.
2. If replacing the whole state is the point (a cache reset), write that as its own case with a
   descriptive action name, and suppress the finding there.

## Examples

### JavaScript

#### Don't

```js
const userSlice = createSlice({
  name: 'user',
  initialState: { name: '', email: '' },
  reducers: {
    userUpdated(state, action) {
      return action.payload;
    },
  },
});
```

#### Do

```js
const userSlice = createSlice({
  name: 'user',
  initialState: { name: '', email: '' },
  reducers: {
    userUpdated(state, action) {
      state.name = action.payload.name;
      state.email = action.payload.email;
    },
  },
});
```

### JSX

#### Don't

```jsx
const userSlice = createSlice({
  name: 'user',
  initialState: { name: '', email: '' },
  reducers: {
    userUpdated(state, action) {
      return action.payload;
    },
  },
});
```

#### Do

```jsx
const userSlice = createSlice({
  name: 'user',
  initialState: { name: '', email: '' },
  reducers: {
    userUpdated(state, action) {
      state.name = action.payload.name;
      state.email = action.payload.email;
    },
  },
});
```

### TypeScript

#### Don't

```ts
const userSlice = createSlice({
  name: 'user',
  initialState: { name: '', email: '' },
  reducers: {
    userUpdated(state, action) {
      return action.payload;
    },
  },
});
```

#### Do

```ts
const userSlice = createSlice({
  name: 'user',
  initialState: { name: '', email: '' },
  reducers: {
    userUpdated(state, action) {
      state.name = action.payload.name;
      state.email = action.payload.email;
    },
  },
});
```

### TSX

#### Don't

```tsx
const userSlice = createSlice({
  name: 'user',
  initialState: { name: '', email: '' },
  reducers: {
    userUpdated(state, action) {
      return action.payload;
    },
  },
});
```

#### Do

```tsx
const userSlice = createSlice({
  name: 'user',
  initialState: { name: '', email: '' },
  reducers: {
    userUpdated(state, action) {
      state.name = action.payload.name;
      state.email = action.payload.email;
    },
  },
});
```
