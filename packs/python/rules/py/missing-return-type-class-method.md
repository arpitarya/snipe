---
id: py/missing-return-type-class-method
title: "A class method annotates its return type"
languages: [python]
fix: suggest
fix_reason: "suggest when the function returns no value, annotated `-> None`; one that returns a value is manual: its type is the author's"
fix_exception: value
stability: preview
ported_from: [ruff/ANN206]
since: 0.5.0
---

A method marked `@classmethod` has a return annotation.

**Why:** An annotated return type lets a type checker check every caller, and tells the reader what comes back.

```snipe
match:
  kind: function_definition
  all:
    - not: {has: {field: return_type, kind: type}}
    - not: {inside: {kind: decorated_definition, has: {kind: decorator, regex: '^@(typing\.)?overload$'}}}
    - {inside: {kind: decorated_definition, has: {kind: decorator, regex: '^@classmethod$'}}}
    - has: {field: name, pattern: $NAME}
  any:
    - all: [{not: {has: {field: body, has: {stopBy: {any: [{kind: function_definition}, {kind: lambda}, {kind: class_definition}]}, any: [{kind: return_statement, regex: '^return\s*\S'}, {kind: yield}]}}}}, {has: {field: parameters, pattern: $P}}]
    - {has: {field: body, has: {stopBy: {any: [{kind: function_definition}, {kind: lambda}, {kind: class_definition}]}, any: [{kind: return_statement, regex: '^return\s*\S'}, {kind: yield}]}}}
at: "$NAME"
message:
  what: "Class method `$NAME` has no return annotation"
  why: "Without a return type a type checker cannot check the callers of `$NAME`, and the reader cannot tell what comes back"
  after_fix: "For a method that returns nothing, `-> None` is added; behaviour is unchanged, but a method that does return a value needs its real type written by you"
fix:
  - insert-after: {target: $P, text: " -> None"}
```

## Examples

### Python

#### Don't

```python
class Cache:
    @classmethod
    def clear(cls):
        cls.store.clear()
```

#### Do

```python
class Cache:
    @classmethod
    def clear(cls) -> None:
        cls.store.clear()
```
