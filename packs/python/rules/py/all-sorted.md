---
id: py/all-sorted
title: "`__all__` is sorted"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/RUF022]
since: 0.1.0
---

A module's `__all__` lists its names in isort's order: CONSTANTS, then Classes, then other names, each group in natural order.

**Why:** A sorted `__all__` is easy to scan and to keep in sync with the module.

```snipe
native: py/all-sorted
message:
  why: "A sorted `__all__` is easy to scan and to keep in sync with the module"
  after_fix: "`__all__` is sorted, so a name is quick to find; what the module exports does not change"
```

## Examples

### Python

#### Don't

```py
__all__ = ["save", "Loader", "load", "VERSION"]
```

#### Do

```py
__all__ = ["VERSION", "Loader", "load", "save"]
```
