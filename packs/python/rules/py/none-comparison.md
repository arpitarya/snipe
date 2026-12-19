---
id: py/none-comparison
title: "Compare with `None` using `is`"
languages: [python]
fix: suggest
fix_reason: "an object whose `__eq__` treats itself as equal to `None` would compare differently"
stability: preview
ported_from: [ruff/E711, pylint/singleton-comparison]
since: 0.1.0
---

Comparisons with `None` use `is` / `is not`, not `==` / `!=`.

**Why:** `None` is a singleton; `==` calls the other object's `__eq__`, which may not return what you expect.

```snipe
native: py/none-comparison
message:
  why: "`None` is a singleton; `==` calls the other object's `__eq__`, which may not return what you expect"
  after_fix: "`is None` replaces `== None`, so the test no longer depends on how the other object defines `==`"
```

## Examples

### Python

#### Don't

```py
if user == None:
    login()
```

#### Do

```py
if user is None:
    login()
```
