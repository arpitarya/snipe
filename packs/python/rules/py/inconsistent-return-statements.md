---
id: py/inconsistent-return-statements
title: "Either every return gives a value or none does"
languages: [python]
fix: manual
fix_reason: "what the bare paths should return is the author's"
fix_exception: value
stability: preview
ported_from: [pylint/inconsistent-return-statements]
since: 0.5.0
---

A function does not mix `return value` with a bare `return`.

**Why:** A bare `return` returns `None`; mixed with value returns it reads like a forgotten value.

```snipe
match:
  kind: function_definition
  all:
    - has: {field: body, has: {kind: return_statement, regex: '^return\s*\S', stopBy: {any: [{kind: function_definition}, {kind: lambda}, {kind: class_definition}]}}}
    - has: {field: body, has: {kind: return_statement, regex: '^return\s*$', stopBy: {any: [{kind: function_definition}, {kind: lambda}, {kind: class_definition}]}}}
at: { regex: '(?m)\breturn[ \t]*$' }
message:
  what: "This function returns a value on one path and a bare `return` on another (line $$LINE)"
  why: "A bare `return` hands back `None`, so callers get a value on some paths and `None` on others, which reads like a forgotten return value and breaks code that uses the result without checking"
  after_fix: "Writing `return None`, or the value that was meant, on the bare paths makes every exit explicit; which value those paths should give is yours to decide, and callers may need to handle it"
```

## How to fix

1. Write `return None` (or the value meant) where the function returns without one.

## Examples

### Python

#### Don't

```python
def find(xs, k):
    for x in xs:
        if x == k:
            return x
    return
```

#### Do

```python
def find(xs, k):
    for x in xs:
        if x == k:
            return x
    return None
```
