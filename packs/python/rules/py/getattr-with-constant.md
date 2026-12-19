---
id: py/getattr-with-constant
title: "No `getattr` with a constant name"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/B009]
since: 0.1.0
---

`getattr(obj, "name")` with a constant, valid attribute name is written `obj.name`.

**Why:** `getattr` with a constant name is no safer than attribute access, only harder to read.

```snipe
native: py/getattr-with-constant
message:
  why: "`getattr` with a constant name is no safer than attribute access, only harder to read"
  after_fix: "Plain attribute access replaces `getattr` with a constant, so the name is checked and found by tools"
```

## Examples

### Python

#### Don't

```py
name = getattr(user, "name")
```

#### Do

```py
name = user.name
```
