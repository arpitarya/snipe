---
id: py/redefined-while-unused
title: "A definition isn't replaced before it is used"
languages: [python]
fix: auto
fix_reason: "auto for the same import twice, the later alone on its statement: it goes, and the name stays bound to the same object; an unused definition before a redefinition is deleted as a suggestion, since its decorators and defaults no longer run; any other redefinition is manual"
fix_exception: restructure
stability: preview
ported_from: [ruff/F811, pylint/function-redefined]
since: 0.1.0
---

A function, class or import isn't redefined (by another `def`, `class`, import or assignment) before anything reads it.

**Why:** The first definition is dead: usually a copy-paste mistake, or a name clash with an import.

```snipe
native: py/redefined-while-unused
message:
  why: "The first definition is dead: usually a copy-paste mistake, or a name clash with an import"
  after_fix: "One definition remains, so the name means what was meant instead of the later one silently winning"
```

## How to fix

1. Decide which definition is meant.
2. Rename or remove the other one.

## Examples

### Python

#### Don't

```py
def load():
    return 1


def load():
    return 2
```

#### Fixed

```py


def load():
    return 2
```

#### Do

```py
def load():
    return 1


def reload():
    return 2
```

## Differences from the source

A read anywhere between the two definitions counts as a use, including inside a function body Python only runs later.
