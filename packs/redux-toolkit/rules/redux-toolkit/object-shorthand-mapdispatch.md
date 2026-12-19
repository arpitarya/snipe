---
id: redux-toolkit/object-shorthand-mapdispatch
title: "connect's mapDispatch is an object of action creators"
languages: [javascript, jsx, typescript, tsx]
fix: suggest
fix_reason: "a `mapDispatch` whose every member is `(a) => dispatch(creator(a))` becomes the object `{ creator }`, and its `const` goes when nothing else reads it; `connect` then passes every argument to the creator, not only those named. Any other `mapDispatch` is manual"
fix_exception: restructure
stability: preview
since: 0.1.0
---

The second argument of `connect` from `react-redux` is an object of action creators, not a function
of `dispatch`. A function that takes `ownProps` too is left alone.

**Why:** `connect` binds an object of action creators to `dispatch` itself; the function form only repeats
that by hand. *Style Guide, Priority B: Use the Object Shorthand Form of mapDispatch with connect.*

```snipe
native: redux-toolkit/object-shorthand-mapdispatch
message:
  why: "`connect` binds an object of action creators to `dispatch` itself; the function form only repeats that by hand. *Style Guide, Priority B: Use the Object Shorthand Form of mapDispatch with connect.*"
  after_fix: "`mapDispatch` is an object of action creators, so the wiring is shorter and each creator is bound for you"
```

## How to fix

1. Replace the function with an object of the action creators it wraps: `{ todoAdded }`.
2. Remove the function.

## Examples

### JavaScript

#### Don't

```js
import { connect } from 'react-redux';

const mapDispatch = (dispatch) => ({
  todoAdded: (text) => dispatch(todoAdded(text)),
});

export default connect(mapState, mapDispatch)(TodoList);
```

#### Do

```js
import { connect } from 'react-redux';

export default connect(mapState, { todoAdded })(TodoList);
```

### JSX

#### Don't

```jsx
import { connect } from 'react-redux';

const mapDispatch = (dispatch) => ({
  todoAdded: (text) => dispatch(todoAdded(text)),
});

export default connect(mapState, mapDispatch)(TodoList);
```

#### Do

```jsx
import { connect } from 'react-redux';

export default connect(mapState, { todoAdded })(TodoList);
```

### TypeScript

#### Don't

```ts
import { connect } from 'react-redux';

const mapDispatch = (dispatch) => ({
  todoAdded: (text) => dispatch(todoAdded(text)),
});

export default connect(mapState, mapDispatch)(TodoList);
```

#### Do

```ts
import { connect } from 'react-redux';

export default connect(mapState, { todoAdded })(TodoList);
```

### TSX

#### Don't

```tsx
import { connect } from 'react-redux';

const mapDispatch = (dispatch) => ({
  todoAdded: (text) => dispatch(todoAdded(text)),
});

export default connect(mapState, mapDispatch)(TodoList);
```

#### Do

```tsx
import { connect } from 'react-redux';

export default connect(mapState, { todoAdded })(TodoList);
```
