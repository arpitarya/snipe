---
id: py/arguments-renamed
title: "An override names its parameters like the method it overrides"
languages: [python]
fix: manual
fix_reason: "which name is right, the base's or the override's, is the author's"
fix_exception: restructure
options: { follow_imports: { type: "boolean", default: false, description: "also read the classes the file imports from the project (`from m import Base`), from each file's graph facts; `py/project` sets it" } }
stability: preview
ported_from: [pylint/arguments-renamed]
since: 0.5.0
---

A method overrides one from an ancestor in this file with the same number of positional parameters and a different name for one of them (names that start with an underscore are left alone). Other differences are `py/arguments-differ`; the same exemptions apply. Read from the classes of this file; without the option, a base the file imports makes the ancestry open, and the rule then says nothing. With `follow_imports` on (`py/project` sets it), a class the file imports with `from m import Name` from a file of the project is read too, from that file's graph facts (its bases, decorators, metaclass, methods with their parameters and decorators, the names its body assigns and the attributes each method sets on `self`), followed through a package's re-exports and through the imported class's own imported bases, up to 16 files. A base that is not followed (a star import, `import m` then `m.Base`, a module outside the project, a call) leaves the ancestry open, and the rule then says nothing.

**Why:** A caller that passes the argument by keyword (`obj.save(path='x')`) fails on the subclass.

```snipe
native: py/arguments-renamed
message:
  why: "A caller that passes the argument by keyword (`obj.save(path='x')`) fails on the subclass"
  after_fix: "The override names its parameters like the base, so keyword calls work on both"
```

## How to fix

1. Rename the override's parameter to the base's name.

## Examples

### Python

#### Don't

```python
class Base:
    def save(self, path):
        pass


class Child(Base):
    def save(self, target):
        pass
```

#### Do

```python
class Base:
    def save(self, path):
        pass


class Child(Base):
    def save(self, path):
        pass
```
