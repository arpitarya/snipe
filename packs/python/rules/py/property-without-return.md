---
id: py/property-without-return
title: "A property returns a value"
languages: [python]
fix: manual
fix_reason: "what the property returns is the author's"
fix_exception: authored
stability: preview
ported_from: [ruff/RUF066]
since: 0.5.0
---

A function decorated `@property` contains a `return` with a value, a `raise` or a `yield` (stubs whose body is `...` or `pass` are left alone).

**Why:** Without one, every read of the attribute gives `None`.

```snipe
match:
  kind: function_definition
  all:
    - not: {has: {stopBy: end, any: [{kind: return_statement, regex: '^return\s+\S'}, {kind: raise_statement}, {kind: yield}]}}
    - has: {field: body, kind: block, not: {regex: '^(\.\.\.|pass)$'}}
  inside: {kind: decorated_definition, has: {kind: decorator, regex: '^@(\w+\.)*(property|cached_property)$'}}
at: { regex: '\bdef\b' }
message:
  what: "This `@property` function has no `return` with a value, no `raise` and no `yield` (line $$LINE)"
  why: "The body never produces a value, so every read of the attribute runs the body and gives `None`, and callers get `None` where they expect the property's value"
  after_fix: "Returning the value the attribute should have makes each read give that value and not `None`; callers that tested for the `None` need a second look"
```

## How to fix

1. Return the value the attribute should have.

## Examples

### Python

#### Don't

```python
class A:
    @property
    def size(self):
        self._size
```

#### Do

```python
class A:
    @property
    def size(self):
        return self._size
```
