---
id: py/format-unused-positional-argument
title: "Every positional argument to `.format` is used"
languages: [python]
fix: auto
on_edit: false
fix_reason: "Deletes a name a draft may be about to use, so save and the agent hook leave it for snipe fix."
stability: preview
ported_from: [ruff/F523, pylint/unused-format-string-argument]
since: 0.1.0
---

A `.format()` call has no positional arguments the string never refers to.

**Why:** An extra argument is usually a missing `{}` field.

```snipe
native: py/format-unused-positional-argument
message:
  why: "An extra argument is usually a missing `{}` field"
  after_fix: "The positional argument no field uses is gone; the string produced does not change"
```

## Examples

### Python

#### Don't

```py
message = "{}".format("Ada", 36)
```

#### Do

```py
message = "{}".format("Ada")
```

## Differences from the source

The fix removes unused arguments only from the end of the list, and only plain names or literals.
