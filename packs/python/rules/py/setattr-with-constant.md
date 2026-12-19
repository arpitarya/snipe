---
id: py/setattr-with-constant
title: "No `setattr` with a constant name"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/B010]
since: 0.1.0
---

`setattr(obj, "name", value)` as a statement, with a constant, valid attribute name, is written `obj.name = value`.

**Why:** `setattr` with a constant name is no safer than an assignment, only harder to read.

```snipe
native: py/setattr-with-constant
message:
  why: "`setattr` with a constant name is no safer than an assignment, only harder to read"
  after_fix: "Plain assignment replaces `setattr` with a constant, so the attribute is checked and found by tools"
```

## Examples

### Python

#### Don't

```py
setattr(user, "name", "Ada")
```

#### Do

```py
user.name = "Ada"
```
