---
id: testing/playwright-no-hooks
title: "No setup and teardown hooks"
languages: [javascript, jsx, typescript, tsx]
files: ["**/*.test.*", "**/*.spec.*", "**/__tests__/**", "**/test/**", "**/tests/**", "**/e2e/**"]
fix: manual
fix_reason: "the hook's work moves into each test or a helper the tests call"
fix_exception: restructure
stability: preview
ported_from: ["eslint-plugin-playwright/no-hooks"]
since: 0.5.0
---

A test file has no `beforeAll`, `beforeEach`, `afterEach` or `afterAll`: each test sets up what it needs. Opt-in; a style some teams choose. The Playwright Test counterpart of `testing/no-hooks`, for `test`, `test.describe` and `test.beforeEach`.

**Why:** Setup in hooks is shared state that each test reads implicitly; a helper the test calls makes it explicit.

```snipe
utils:
  expect-call:
    kind: call_expression
    has:
      field: function
      any:
        - { kind: identifier, regex: '^expect$' }
        - kind: member_expression
          all:
            - has: { field: property, regex: '^(soft|poll)$' }
            - has: { field: object, kind: identifier, regex: '^expect$' }
  expect-chain:
    any:
      - matches: expect-call
      - kind: member_expression
        has:
          field: object
          any:
            - matches: expect-call
            - { kind: member_expression, has: { field: object, matches: expect-call } }
  matcher-call:
    kind: call_expression
    has:
      field: function
      kind: member_expression
      has: { field: object, matches: expect-chain }
  test-name:
    any:
      - { kind: identifier, regex: '^(it|test|xit|xtest|fit)$' }
      - kind: member_expression
        all:
          - has: { field: property, regex: '^(only|skip|concurrent|failing|todo|fixme|fail|slow)$' }
          - regex: '^(it|test|xit|xtest|fit)(\.(only|skip|concurrent|failing|todo|fixme|fail|slow))+$'
  describe-name:
    any:
      - { kind: identifier, regex: '^(describe|xdescribe|fdescribe|suite)$' }
      - kind: member_expression
        all:
          - has: { field: property, regex: '^(describe|only|skip|serial|parallel|concurrent|fixme)$' }
          - regex: '^(describe|xdescribe|fdescribe|test\.describe|suite)(\.(only|skip|serial|parallel|concurrent|fixme))*$'
  test-call:
    kind: call_expression
    has:
      field: function
      any:
        - matches: test-name
        - kind: call_expression
          has:
            field: function
            kind: member_expression
            all:
              - has: { field: property, regex: '^each$' }
              - regex: '^(it|test|xit|xtest|fit)(\.(only|skip|concurrent|failing))*\.each$'
  describe-call:
    kind: call_expression
    has:
      field: function
      any:
        - matches: describe-name
        - kind: call_expression
          has:
            field: function
            kind: member_expression
            all:
              - has: { field: property, regex: '^each$' }
              - regex: '^(describe|xdescribe|fdescribe|suite)(\.(only|skip|concurrent))*\.each$'
  hook-call:
    kind: call_expression
    has:
      field: function
      any:
        - { kind: identifier, regex: '^(beforeAll|beforeEach|afterAll|afterEach)$' }
        - kind: member_expression
          all:
            - has: { field: property, regex: '^(beforeAll|beforeEach|afterAll|afterEach)$' }
            - has: { field: object, kind: identifier, regex: '^test$' }
  test-fn:
    any: [{ kind: arrow_function }, { kind: function_expression }]
    inside: { kind: arguments, inside: { matches: test-call } }
  describe-fn:
    any: [{ kind: arrow_function }, { kind: function_expression }]
    inside: { kind: arguments, inside: { matches: describe-call } }
  in-test:
    inside: { stopBy: end, any: [{ matches: test-call }, { matches: hook-call }] }
  block-level:
    kind: expression_statement
    any:
      - inside: { kind: program }
      - inside: { kind: statement_block, inside: { matches: describe-fn } }
match:
  kind: call_expression
  matches: hook-call
  has: { field: function, pattern: $HOOK }
at: "$HOOK"
message:
  what: "`$HOOK` sets up state shared by every test in its block"
  why: "Setup in a hook is shared state that each test reads implicitly, so a reader cannot see from the test what it starts with and a change to the hook silently alters every test below it"
  after_fix: "A helper function that each test calls makes the setup explicit and local; the tests then repeat that call, and any teardown the hook did must be handled by hand"
```

## How to fix

1. Write a function that returns what the hook prepared.
2. Call it at the start of each test that needs it, and delete the hook.

## Examples

### JavaScript

#### Don't

```js
beforeEach(() => {
  db.reset();
});
```

#### Do

```js
test("a", () => {
  const db = freshDb();
});
```

### JSX

#### Don't

```jsx
beforeEach(() => {
  db.reset();
});
```

#### Do

```jsx
test("a", () => {
  const db = freshDb();
});
```

### TypeScript

#### Don't

```ts
beforeEach(() => {
  db.reset();
});
```

#### Do

```ts
test("a", () => {
  const db = freshDb();
});
```

### TSX

#### Don't

```tsx
beforeEach(() => {
  db.reset();
});
```

#### Do

```tsx
test("a", () => {
  const db = freshDb();
});
```
