---
id: py/undocumented-public-class
title: "A public class has a docstring"
languages: [python]
exclude: ["**/*.pyi"]
fix: manual
fix_reason: "what the code does, in words, is the author's"
fix_exception: authored
stability: preview
ported_from: [ruff/D101, pylint/missing-class-docstring]
since: 0.5.0
---

A class at module level whose name does not start with `_` has a docstring.

**Why:** A docstring is what `help()`, editors and generated documentation show; a public name without one makes its reader guess.

```snipe
match:
  kind: class_definition
  not: {has: {field: body, has: {nthChild: 1, kind: expression_statement, has: {nthChild: 1, any: [{kind: string}, {kind: concatenated_string}]}}}}
  has: {field: name, pattern: $N, regex: '^[^_]'}
  any: [{inside: {kind: module}}, {inside: {kind: decorated_definition, inside: {kind: module}}}]
at: { regex: '\bclass\b' }
message:
  what: "The public class `$N` has no docstring"
  why: "`help()`, editors and generated docs show the docstring; without one, users of the class must read its source to learn what it is for"
  after_fix: "Write a docstring as the first statement of `$N`: one line on what it represents, then details if needed; the code is unchanged"
```

## How to fix

1. Write a docstring as the first statement: one line saying what it does, then a blank line and the details if any.

## Examples

### Python

#### Don't

```python
class Store:
    pass
```

#### Do

```python
class Store:
    """The users, keyed by id."""
```
