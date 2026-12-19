---
id: py/unused-annotation
title: "Every annotated local is used"
languages: [python]
fix: auto
on_edit: false
fix_reason: "Deletes a name a draft may be about to use, so save and the agent hook leave it for snipe fix."
stability: preview
ported_from: [ruff/F842]
since: 0.1.0
---

A local variable annotated without a value (`x: int`) is used somewhere in the function.

**Why:** A local annotation that nothing uses declares nothing; local annotations aren't even evaluated.

```snipe
native: py/unused-annotation
message:
  why: "A local annotation that nothing uses declares nothing; local annotations aren't even evaluated"
  after_fix: "The annotated local nothing uses is gone"
```

## Examples

### Python

#### Don't

```py
def total():
    count: int
    return 0
```

#### Do

```py
def total():
    return 0
```
