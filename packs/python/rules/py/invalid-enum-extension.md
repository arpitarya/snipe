---
id: py/invalid-enum-extension
title: "An enum that defines members is not subclassed"
languages: [python]
fix: manual
fix_reason: "whether the members belong in a base or the subclass should not be one is the author's"
fix_exception: restructure
options: { follow_imports: { type: "boolean", default: false, description: "also read the classes the file imports from the project (`from m import Base`), from each file's graph facts; `py/project` sets it" } }
stability: preview
ported_from: [pylint/invalid-enum-extension]
since: 0.5.0
---

A class of this file derives from an enum class of this file that already defines members (`Enum`, `IntEnum`, `StrEnum`, `Flag` and `IntFlag` count; so do enums derived from them). Only an enum without members can be a base. Read from the classes of this file; without the option, a base the file imports makes the ancestry open, and the rule then says nothing. With `follow_imports` on (`py/project` sets it), a class the file imports with `from m import Name` from a file of the project is read too, from that file's graph facts (its bases, decorators, metaclass, methods with their parameters and decorators, the names its body assigns and the attributes each method sets on `self`), followed through a package's re-exports and through the imported class's own imported bases, up to 16 files. A base that is not followed (a star import, `import m` then `m.Base`, a module outside the project, a call) leaves the ancestry open, and the rule then says nothing.

**Why:** Python raises `TypeError: cannot extend enumeration`.

```snipe
native: py/invalid-enum-extension
message:
  why: "Python raises `TypeError: cannot extend enumeration`"
  after_fix: "The shared behaviour moves to a base enum without members, so subclassing no longer raises `TypeError`"
```

## How to fix

1. Put the shared behaviour in a base enum with no members, or
2. use a plain class or a new enum with all the members.

## Examples

### Python

#### Don't

```python
from enum import Enum


class Color(Enum):
    RED = 1


class Shade(Color):
    DARK = 2
```

#### Do

```python
from enum import Enum


class Color(Enum):
    RED = 1
    DARK = 2
```
