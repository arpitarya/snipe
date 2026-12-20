---
id: py/abstract-class-instantiated
title: "A class with abstract methods is not instantiated"
languages: [python]
fix: manual
fix_reason: "which concrete subclass to build, or which method to implement, is the author's"
fix_exception: restructure
options: { follow_imports: { type: "boolean", default: false, description: "also read the classes the file imports from the project (`from m import Base`), from each file's graph facts; `py/project` sets it" } }
stability: preview
ported_from: [pylint/abstract-class-instantiated]
since: 0.5.0
---

A call `Cls(...)` where `Cls` is a class of this file built on `ABC` (or `metaclass=ABCMeta`) that still has an `@abstractmethod` no class on the way down implements. Read from the classes of this file; without the option, a base the file imports makes the ancestry open, and the rule then says nothing. With `follow_imports` on (`py/project` sets it), a class the file imports with `from m import Name` from a file of the project is read too, from that file's graph facts (its bases, decorators, metaclass, methods with their parameters and decorators, the names its body assigns and the attributes each method sets on `self`), followed through a package's re-exports and through the imported class's own imported bases, up to 16 files. A base that is not followed (a star import, `import m` then `m.Base`, a module outside the project, a call) leaves the ancestry open, and the rule then says nothing.

**Why:** Python raises `TypeError: Can't instantiate abstract class` at the call.

```snipe
native: py/abstract-class-instantiated
message:
  why: "Python raises `TypeError: Can't instantiate abstract class` at the call"
  after_fix: "A concrete subclass is instantiated, so the call no longer raises `TypeError`"
```

## How to fix

1. Instantiate a subclass that implements the abstract methods, or
2. implement them in this class.

## Examples

### Python

#### Don't

```python
from abc import ABC, abstractmethod


class Shape(ABC):
    @abstractmethod
    def area(self): ...


shape = Shape()
```

#### Do

```python
from abc import ABC, abstractmethod


class Shape(ABC):
    @abstractmethod
    def area(self): ...


class Square(Shape):
    def area(self):
        return 1


shape = Square()
```
