---
id: react/no-unsafe
title: "No UNSAFE_ lifecycle methods"
languages: [javascript, jsx, tsx]
fix: manual
fix_reason: "restructure: each legacy method has a different modern replacement"
fix_exception: restructure
stability: preview
ported_from: [eslint-plugin-react/no-unsafe]
since: 0.5.0
---

Class components do not define `UNSAFE_componentWillMount`, `UNSAFE_componentWillReceiveProps` or `UNSAFE_componentWillUpdate`.

**Why:** These methods misbehave under concurrent rendering, which is why React renamed them.

```snipe
match:
  kind: method_definition
  has: { field: name, regex: '^UNSAFE_component(WillMount|WillReceiveProps|WillUpdate)$', pattern: $N }
at: "$N"
message:
  what: "`$N` is a legacy `UNSAFE_` lifecycle method"
  why: "These methods misbehave under concurrent rendering, where they can run more than once or on renders that are thrown away, which is why React renamed them"
  after_fix: "You move the work to the lifecycle that replaces `$N` (constructor or `componentDidMount`, `getDerivedStateFromProps` or a key, `getSnapshotBeforeUpdate`); each has different timing, so the behaviour must be re-checked"
```

## How to fix

1. `UNSAFE_componentWillMount`: move the code to the constructor or `componentDidMount`.
2. `UNSAFE_componentWillReceiveProps`: use `getDerivedStateFromProps` or a key.
3. `UNSAFE_componentWillUpdate`: use `getSnapshotBeforeUpdate` with `componentDidUpdate`.

## Examples

### JavaScript

#### Don't

```js
class A extends Component {
  UNSAFE_componentWillMount() {
    this.load();
  }
}
```

#### Do

```js
class A extends Component {
  componentDidMount() {
    this.load();
  }
}
```

### JSX

#### Don't

```jsx
class A extends Component {
  UNSAFE_componentWillMount() {
    this.load();
  }
}
```

#### Do

```jsx
class A extends Component {
  componentDidMount() {
    this.load();
  }
}
```

### TSX

#### Don't

```tsx
class A extends Component {
  UNSAFE_componentWillMount() {
    this.load();
  }
}
```

#### Do

```tsx
class A extends Component {
  componentDidMount() {
    this.load();
  }
}
```
