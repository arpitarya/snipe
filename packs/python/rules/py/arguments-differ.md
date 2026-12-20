---
id: py/arguments-differ
title: "An override takes the arguments of the method it overrides"
languages: [python]
fix: manual
fix_reason: "which signature is right, the base's or the override's, is the author's"
fix_exception: restructure
options: { follow_imports: { type: "boolean", default: false, description: "also read the classes the file imports from the project (`from m import Base`), from each file's graph facts; `py/project` sets it" } }
stability: preview
ported_from: [pylint/arguments-differ]
since: 0.5.0
---

A method overrides one from an ancestor in this file with fewer positional parameters, with more that have no default, or without a keyword-only parameter the base has (unless the override takes `**kwargs`). `__init__`, `__new__`, `__init_subclass__`, `__post_init__`, `__call__` and `__class_getitem__`, static methods, properties, overloads, and methods where either side takes `*args` are not read. Renamed parameters are `py/arguments-renamed`. Read from the classes of this file; without the option, a base the file imports makes the ancestry open, and the rule then says nothing. With `follow_imports` on (`py/project` sets it), a class the file imports with `from m import Name` from a file of the project is read too, from that file's graph facts (its bases, decorators, metaclass, methods with their parameters and decorators, the names its body assigns and the attributes each method sets on `self`), followed through a package's re-exports and through the imported class's own imported bases, up to 16 files. A base that is not followed (a star import, `import m` then `m.Base`, a module outside the project, a call) leaves the ancestry open, and the rule then says nothing.

**Why:** A call written for the base (`obj.save(path, mode)`) fails or misbehaves on the subclass.

```snipe
native: py/arguments-differ
message:
  why: "A call written for the base (`obj.save(path, mode)`) fails or misbehaves on the subclass"
  after_fix: "The override takes the base method's arguments, so callers of the base can call it too"
```

## How to fix

1. Give the override the base's parameters (extra ones with defaults), or
2. change the base and every caller.

## Examples

### Python

#### Don't

```python
class Base:
    def save(self, path, mode):
        pass


class Child(Base):
    def save(self, path):
        pass
```

#### Do

```python
class Base:
    def save(self, path, mode):
        pass


class Child(Base):
    def save(self, path, mode, flush=False):
        pass
```
