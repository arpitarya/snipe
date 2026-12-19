---
id: py/ambiguous-variable-name
title: "No variables named `l`, `O` or `I`"
languages: [python]
fix: manual
fix_reason: "the new name is the author's choice"
fix_exception: value
stability: preview
ported_from: [ruff/E741]
since: 0.1.0
---

Variables, parameters and import aliases aren't named `l`, `O` or `I`.

**Why:** In many fonts they are indistinguishable from `1` and `0`.

```snipe
native: py/ambiguous-variable-name
message:
  why: "In many fonts they are indistinguishable from `1` and `0`"
  after_fix: "The variable has a name that cannot be misread as `1` or `0`, everywhere it is used"
```

## How to fix

1. Rename the variable to a descriptive name.
2. Update its uses.

## Examples

### Python

#### Don't

```py
l = len(items)
```

#### Do

```py
length = len(items)
```
