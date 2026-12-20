---
id: py/property-with-parameters
title: "A property takes only self"
languages: [python]
fix: manual
fix_reason: "the property becomes a method, and every read of it a call"
fix_exception: restructure
stability: preview
ported_from: [ruff/PLR0206]
since: 0.5.0
---

A method marked `@property` takes no parameter besides `self`.

**Why:** A property is read as `obj.name`; there is no way to pass it an argument.

```snipe
match:
  kind: function_definition
  has: {field: parameters, has: {nthChild: 2}}
  inside: {kind: decorated_definition, has: {kind: decorator, regex: '^@(functools\.cached_)?property$'}}
at: { regex: '\bdef\b[^\n]*' }
message:
  what: "A `@property` method takes a parameter besides `self` (line $$LINE)"
  why: "A property is read as `obj.name`, so there is no way to pass it an argument; reading it raises a `TypeError` for the missing one"
  after_fix: "Make it a plain method and call it, or move the parameter onto the object; every read of the property becomes a call, so each use of it needs a look"
```

## How to fix

1. Make it a plain method and call it, or move the parameter onto the object.

## Examples

### Python

#### Don't

```python
class A:
    @property
    def size(self, unit):
        return self.n
```

#### Do

```python
class A:
    def size(self, unit):
        return self.n
```
