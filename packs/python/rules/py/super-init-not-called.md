---
id: py/super-init-not-called
title: "`__init__` calls its base class's `__init__`"
languages: [python]
fix: manual
fix_reason: "the arguments the base's `__init__` takes are the author's"
fix_exception: value
options: { follow_imports: { type: "boolean", default: false, description: "also read the classes the file imports from the project (`from m import Base`), from each file's graph facts; `py/project` sets it" } }
stability: preview
ported_from: [pylint/super-init-not-called]
since: 0.5.0
---

A class defines `__init__` and has an ancestor in this file that defines one too, but its `__init__` has no `super(...)` call and no `Base.__init__(...)` call. Read from the classes of this file; without the option, a base the file imports makes the ancestry open, and the rule then says nothing. With `follow_imports` on (`py/project` sets it), a class the file imports with `from m import Name` from a file of the project is read too, from that file's graph facts (its bases, decorators, metaclass, methods with their parameters and decorators, the names its body assigns and the attributes each method sets on `self`), followed through a package's re-exports and through the imported class's own imported bases, up to 16 files. A base that is not followed (a star import, `import m` then `m.Base`, a module outside the project, a call) leaves the ancestry open, and the rule then says nothing.

**Why:** The base's attributes are never set up, so methods it provides fail later with `AttributeError`.

```snipe
native: py/super-init-not-called
message:
  why: "The base's attributes are never set up, so methods it provides fail later with `AttributeError`"
  after_fix: "`__init__` calls its base's, so the base's attributes are set up"
```

## How to fix

1. Call `super().__init__(...)` with the base's arguments, at the start of `__init__`.

## Examples

### Python

#### Don't

```python
class Base:
    def __init__(self):
        self.ready = True


class Child(Base):
    def __init__(self):
        self.name = 'child'
```

#### Do

```python
class Base:
    def __init__(self):
        self.ready = True


class Child(Base):
    def __init__(self):
        super().__init__()
        self.name = 'child'
```
