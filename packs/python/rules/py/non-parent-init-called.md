---
id: py/non-parent-init-called
title: "`__init__` is called only on a base class"
languages: [python]
fix: manual
fix_reason: "which base was meant, or whether the class should derive from it, is the author's"
fix_exception: restructure
options: { follow_imports: { type: "boolean", default: false, description: "also read the classes the file imports from the project (`from m import Base`), from each file's graph facts; `py/project` sets it" } }
stability: preview
ported_from: [pylint/non-parent-init-called]
since: 0.5.0
---

`Other.__init__(self, ...)` in a class's `__init__`, where `Other` is a class of this file that is not among the class's ancestors. Read from the classes of this file; without the option, a base the file imports makes the ancestry open, and the rule then says nothing. With `follow_imports` on (`py/project` sets it), a class the file imports with `from m import Name` from a file of the project is read too, from that file's graph facts (its bases, decorators, metaclass, methods with their parameters and decorators, the names its body assigns and the attributes each method sets on `self`), followed through a package's re-exports and through the imported class's own imported bases, up to 16 files. A base that is not followed (a star import, `import m` then `m.Base`, a module outside the project, a call) leaves the ancestry open, and the rule then says nothing.

**Why:** `Other.__init__` initialises attributes of a class `self` is not an instance of, or runs an `__init__` the class never meant to inherit.

```snipe
native: py/non-parent-init-called
message:
  why: "`Other.__init__` initialises attributes of a class `self` is not an instance of, or runs an `__init__` the class never meant to inherit"
  after_fix: "`__init__` is called on a real base, so the object is initialised along its method resolution order"
```

## How to fix

1. Call `__init__` of a real base (`super().__init__(...)`), or
2. add the class to the bases if it is meant to be one.

## Examples

### Python

#### Don't

```python
class A:
    def __init__(self):
        self.a = 1


class B:
    def __init__(self):
        A.__init__(self)
```

#### Do

```python
class A:
    def __init__(self):
        self.a = 1


class B(A):
    def __init__(self):
        A.__init__(self)
```
