---
id: py/access-member-before-definition
title: "An attribute is assigned before `self` reads it"
languages: [python]
fix: manual
fix_reason: "where the attribute should first be assigned, or what the read should see before then, is the author's"
fix_exception: restructure
options: { follow_imports: { type: "boolean", default: false, description: "also read the classes the file imports from the project (`from m import Base`), from each file's graph facts; `py/project` sets it" } }
stability: preview
ported_from: [pylint/access-member-before-definition]
since: 0.5.0
---

A method reads `self.x` on a line before the line that first assigns it in the same method, and no other method of the class or of an in-file ancestor assigns `x`, and the class has no class-level `x`. Also in `__init__`: a `self.method()` call before the line that assigns an attribute `method` reads without assigning it first. A read inside a `try` whose handler catches `AttributeError` (or everything), a read in a nested function or lambda, a bare `self.x: int` annotation, a class whose name ends in `Mixin`, and, without the option, a class with a base the file imports are not read. With `follow_imports` on (`py/project` sets it), a class the file imports with `from m import Name` from a file of the project is read too, from that file's graph facts (its bases, decorators, metaclass, methods with their parameters and decorators, the names its body assigns and the attributes each method sets on `self`), followed through a package's re-exports and through the imported class's own imported bases, up to 16 files. A base that is not followed (a star import, `import m` then `m.Base`, a module outside the project, a call) leaves the ancestry open, and the rule then says nothing.

**Why:** The first read raises `AttributeError` (or reads whatever a subclass assigned), so the code only works by accident.

```snipe
native: py/access-member-before-definition
message:
  why: "The first read raises `AttributeError` (or reads whatever a subclass assigned), so the code only works by accident"
  after_fix: "The attribute is assigned before it is read, so the read no longer raises `AttributeError`"
```

## How to fix

1. Assign the attribute before the first read, or
2. give it a class-level default.

## Examples

### Python

#### Don't

```python
class Counter:
    def __init__(self):
        total = self.count
        self.count = 0
        self.total = total
```

#### Do

```python
class Counter:
    def __init__(self):
        self.count = 0
        total = self.count
        self.total = total
```
