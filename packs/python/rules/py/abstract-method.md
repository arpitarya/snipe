---
id: py/abstract-method
title: "A concrete class implements the abstract methods it inherits"
languages: [python]
fix: manual
fix_reason: "what the method should do is the author's to write"
fix_exception: authored
options: { follow_imports: { type: "boolean", default: false, description: "also read the classes the file imports from the project (`from m import Base`), from each file's graph facts; `py/project` sets it" } }
stability: preview
ported_from: [pylint/abstract-method]
since: 0.5.0
---

A class that is not itself abstract (it neither lists `ABC` or `Protocol` as a base nor sets `metaclass=ABCMeta` nor declares an `@abstractmethod`) inherits an `@abstractmethod` from a class of this file and does not override it. One finding for each such method. Read from the classes of this file; without the option, a base the file imports makes the ancestry open, and the rule then says nothing. With `follow_imports` on (`py/project` sets it), a class the file imports with `from m import Name` from a file of the project is read too, from that file's graph facts (its bases, decorators, metaclass, methods with their parameters and decorators, the names its body assigns and the attributes each method sets on `self`), followed through a package's re-exports and through the imported class's own imported bases, up to 16 files. A base that is not followed (a star import, `import m` then `m.Base`, a module outside the project, a call) leaves the ancestry open, and the rule then says nothing.

**Why:** The class cannot be instantiated, and a reader cannot tell from it which methods are missing.

```snipe
native: py/abstract-method
message:
  why: "The class cannot be instantiated, and a reader cannot tell from it which methods are missing"
  after_fix: "The class implements every abstract method it inherits, so it can be instantiated without a `TypeError`"
```

## How to fix

1. Implement the method in the class.

## Examples

### Python

#### Don't

```python
from abc import ABC, abstractmethod


class Shape(ABC):
    @abstractmethod
    def area(self): ...


class Square(Shape):
    pass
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
```
