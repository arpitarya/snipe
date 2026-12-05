---
id: py/mutable-class-default
title: "Mutable class attribute is ClassVar"
languages: [python]
fix: suggest
fix_reason: "whether sharing the value across instances was meant is the author's: the fix says it was; `ClassVar` is imported from `typing` where the file does not"
stability: preview
ported_from: [ruff/RUF012]
since: 0.5.0
---

A class attribute whose default is a list, dict or set literal and whose annotation is not `ClassVar` is reported (outside dataclasses, which RUF008 covers).

**Why:** The one value is shared by every instance; annotating it `ClassVar` makes that visible to readers and type checkers.

```snipe
match:
  kind: assignment
  all:
    - has: {field: type, pattern: $T}
    - has: {field: right, any: [{kind: list}, {kind: dictionary}, {kind: set}]}
    - inside: {kind: expression_statement, inside: {kind: block, inside: {kind: class_definition}}}
    - not: {inside: {kind: decorated_definition, stopBy: end, has: {kind: decorator, regex: '^@(dataclasses\.)?dataclass\b'}}}
constraints:
  T: {not: {regex: '^(typing\.)?(ClassVar|Final)\b'}}
message: "A mutable class default is shared; annotate it `ClassVar[...]`"
fix:
  - replace: { target: $T, with: "ClassVar[$T]" }
  - ensure-import: { module: typing, name: ClassVar }
```

## How to fix

1. Annotate it `ClassVar[<type>]`, or make it immutable (a tuple or `frozenset`).

## Examples

### Python

#### Don't

```python
class Registry:
    names: list[str] = []
```

#### Do

```python
from typing import ClassVar

class Registry:
    names: ClassVar[list[str]] = []
```
