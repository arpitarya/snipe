---
id: testing/require-local-test-context-for-concurrent-snapshots
title: "Concurrent snapshot tests use their own `expect`"
languages: [javascript, jsx, typescript, tsx]
files: ["**/*.test.*", "**/*.spec.*", "**/__tests__/**", "**/test/**", "**/tests/**", "**/e2e/**"]
fix: manual
fix_reason: "the test takes its context's `expect` as a parameter, which changes the callback's signature"
fix_exception: restructure
stability: preview
ported_from: ["@vitest/eslint-plugin/require-local-test-context-for-concurrent-snapshots"]
since: 0.5.0
---

A snapshot assertion in a `test.concurrent` (or `describe.concurrent`) test uses the `expect` from the test's context, `({ expect }) => …`, not the global one.

**Why:** Concurrent tests share the global `expect`, so snapshots can be written into the wrong test's file.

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
  matches: matcher-call
  all:
    - has: { field: function, has: { field: property, regex: '^(toMatchSnapshot|toMatchInlineSnapshot|toMatchFileSnapshot|toThrowErrorMatchingSnapshot|toThrowErrorMatchingInlineSnapshot)$' } }
    - inside:
        stopBy: end
        any: [{ kind: arrow_function }, { kind: function_expression }]
        not: { has: { field: parameters, has: { stopBy: end, kind: shorthand_property_identifier_pattern, regex: '^expect$' } } }
        inside: { kind: arguments, inside: { kind: call_expression, has: { field: function, regex: '\.concurrent' } } }
message: "Use the test context's `expect` for a snapshot in a concurrent test"
```

## How to fix

1. Take `expect` from the context: `test.concurrent("…", async ({ expect }) => { … })`.

## Examples

### JavaScript

#### Don't

```js
test.concurrent("renders", async () => {
  expect(html()).toMatchSnapshot();
});
```

#### Do

```js
test.concurrent("renders", async ({ expect }) => {
  expect(html()).toMatchSnapshot();
});
```

### JSX

#### Don't

```jsx
test.concurrent("renders", async () => {
  expect(html()).toMatchSnapshot();
});
```

#### Do

```jsx
test.concurrent("renders", async ({ expect }) => {
  expect(html()).toMatchSnapshot();
});
```

### TypeScript

#### Don't

```ts
test.concurrent("renders", async () => {
  expect(html()).toMatchSnapshot();
});
```

#### Do

```ts
test.concurrent("renders", async ({ expect }) => {
  expect(html()).toMatchSnapshot();
});
```

### TSX

#### Don't

```tsx
test.concurrent("renders", async () => {
  expect(html()).toMatchSnapshot();
});
```

#### Do

```tsx
test.concurrent("renders", async ({ expect }) => {
  expect(html()).toMatchSnapshot();
});
```
