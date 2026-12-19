---
id: py/lambda-assignment
title: "Define functions with `def`, not a lambda"
languages: [python]
fix: suggest
fix_reason: "an annotation on the assigned name is dropped by the rewrite"
stability: preview
ported_from: [ruff/E731, pylint/unnecessary-lambda-assignment]
since: 0.1.0
---

A name is bound to a function with `def`, not by assigning a `lambda`.

**Why:** A `def` has a real name in tracebacks, can have a docstring, and reads as a definition.

```snipe
native: py/lambda-assignment
message:
  why: "A `def` has a real name in tracebacks, can have a docstring, and reads as a definition"
  after_fix: "A `def` replaces the assigned lambda, so the function has its name in tracebacks"
```

## Examples

### Python

#### Don't

```py
double = lambda x: x * 2
```

#### Do

```py
def double(x):
    return x * 2
```
