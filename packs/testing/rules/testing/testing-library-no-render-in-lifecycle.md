---
id: testing/testing-library-no-render-in-lifecycle
title: "No `render` in a setup hook"
languages: [javascript, jsx, tsx]
files: ["**/*.test.*", "**/*.spec.*", "**/__tests__/**", "**/test/**", "**/tests/**", "**/e2e/**"]
fix: manual
fix_reason: "the render moves into each test, or into a helper the tests call"
fix_exception: restructure
stability: preview
ported_from: ["eslint-plugin-testing-library/no-render-in-lifecycle"]
since: 0.5.0
---

`render(…)` is called in the test, not in `beforeEach` or `beforeAll`.

**Why:** Rendering in a hook shares one rendered tree across tests and hides what each one renders; Testing Library cleans up after every test, so a `beforeAll` render is gone by the second.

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
  all:
    - has: { field: function, pattern: $R, regex: '^(render|renderHook)$' }
    - inside: { stopBy: end, kind: call_expression, has: { field: function, pattern: $HOOK, regex: '^(beforeEach|beforeAll)$' } }
at: "$HOOK"
message:
  what: "`$R` is called inside `$HOOK`"
  why: "Rendering in a hook shares one setup across tests and hides what each test renders; Testing Library cleans up after every test, so a `beforeAll` render is already gone by the second test"
  after_fix: "You move the render into each test, or into a helper the tests call; each test then renders its own tree and states what it renders"
```

## How to fix

1. Move the `render` call into each test, or into a `setup()` helper the tests call.

## Examples

### JavaScript

#### Don't

```js
beforeEach(() => {
  render(<App />);
});
```

#### Do

```js
test("t", () => {
  render(<App />);
});
```

### JSX

#### Don't

```jsx
beforeEach(() => {
  render(<App />);
});
```

#### Do

```jsx
test("t", () => {
  render(<App />);
});
```

### TSX

#### Don't

```tsx
beforeEach(() => {
  render(<App />);
});
```

#### Do

```tsx
test("t", () => {
  render(<App />);
});
```
