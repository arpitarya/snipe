---
id: py/signature-differs
title: "An override keeps the defaults of the method it overrides"
languages: [python]
fix: manual
fix_reason: "whether the base's default or the override's requirement is right is the author's"
fix_exception: restructure
options: { follow_imports: { type: "boolean", default: false, description: "also read the classes the file imports from the project (`from m import Base`), from each file's graph facts; `py/project` sets it" } }
stability: preview
ported_from: [pylint/signature-differs]
since: 0.5.0
---

A method overrides one from an ancestor in this file with the same parameters, but one the base makes optional (it has a default) the override requires. A call written for the base (`obj.run(1)`) fails on the subclass. Fewer, more or renamed parameters are `py/arguments-differ` and `py/arguments-renamed`; this is the case where the count agrees and only the defaults do not. `__init__`, `__new__`, `__call__` and the other dunders `py/arguments-differ` skips, static methods, properties, overloads, and methods where either side takes `*args` are not read. Read from the classes of this file; without the option, a base the file imports makes the ancestry open, and the rule then says nothing. With `follow_imports` on (`py/project` sets it), a class the file imports with `from m import Name` from a file of the project is read too, from that file's graph facts (its bases, decorators, metaclass, methods with their parameters and decorators, the names its body assigns and the attributes each method sets on `self`), followed through a package's re-exports and through the imported class's own imported bases, up to 16 files. A base that is not followed (a star import, `import m` then `m.Base`, a module outside the project, a call) leaves the ancestry open, and the rule then says nothing.

**Why:** `Base().run()` works and `Child().run()` raises `TypeError`, though a `Child` is meant to be usable wherever a `Base` is.

```snipe
native: py/signature-differs
message:
  why: "`Base().run()` works and `Child().run()` raises `TypeError`, though a `Child` is meant to be usable wherever a `Base` is"
  after_fix: "The override keeps the base's defaults, so calls that rely on them behave the same on both"
```

## How to fix

1. Give the override the base's default, or
2. remove the default from the base and update its callers.

## Examples

### Python

#### Don't

```python
class Base:
    def run(self, retries=3, delay=None):
        pass


class Child(Base):
    def run(self, retries, delay=None):
        pass
```

#### Do

```python
class Base:
    def run(self, retries=3, delay=None):
        pass


class Child(Base):
    def run(self, retries=3, delay=None):
        pass
```
