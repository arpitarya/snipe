---
id: py/invalid-overridden-method
title: "An override keeps the kind of the method it overrides"
languages: [python]
fix: manual
fix_reason: "whether the base or the override is the one to change is the author's"
fix_exception: restructure
options: { follow_imports: { type: "boolean", default: false, description: "also read the classes the file imports from the project (`from m import Base`), from each file's graph facts; `py/project` sets it" } }
stability: preview
ported_from: [pylint/invalid-overridden-method]
since: 0.5.0
---

A method overrides one from an ancestor in this file and differs in kind: a `property` overridden by a method or the other way round, or an `async def` overridden by a plain `def` or the other way round. Dunder methods are not read. Read from the classes of this file; without the option, a base the file imports makes the ancestry open, and the rule then says nothing. With `follow_imports` on (`py/project` sets it), a class the file imports with `from m import Name` from a file of the project is read too, from that file's graph facts (its bases, decorators, metaclass, methods with their parameters and decorators, the names its body assigns and the attributes each method sets on `self`), followed through a package's re-exports and through the imported class's own imported bases, up to 16 files. A base that is not followed (a star import, `import m` then `m.Base`, a module outside the project, a call) leaves the ancestry open, and the rule then says nothing.

**Why:** Callers written against the base `await` the result or read it without a call; the override breaks both.

```snipe
native: py/invalid-overridden-method
message:
  why: "Callers written against the base `await` the result or read it without a call; the override breaks both"
  after_fix: "The override is the same kind of method as the base, so callers of the base can use it the same way"
```

## How to fix

1. Make the override the same kind as the base, or
2. change the base if the override is the intended shape.

## Examples

### Python

#### Don't

```python
class Base:
    async def fetch(self): ...


class Child(Base):
    def fetch(self): ...
```

#### Do

```python
class Base:
    async def fetch(self): ...


class Child(Base):
    async def fetch(self): ...
```
