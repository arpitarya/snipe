---
id: py/inconsistent-mro
title: "A class's bases have a consistent method resolution order"
languages: [python]
fix: manual
fix_reason: "which base order the author meant is theirs"
fix_exception: restructure
options: { follow_imports: { type: "boolean", default: false, description: "also read the classes the file imports from the project (`from m import Base`), from each file's graph facts; `py/project` sets it" } }
stability: preview
ported_from: [pylint/inconsistent-mro]
since: 0.5.0
---

A class lists bases whose C3 linearization has no answer — typically a base before a subclass of it (`class C(A, B)` where `B` derives from `A`). Read from the classes of this file; without the option, a base the file imports makes the ancestry open, and the rule then says nothing. With `follow_imports` on (`py/project` sets it), a class the file imports with `from m import Name` from a file of the project is read too, from that file's graph facts (its bases, decorators, metaclass, methods with their parameters and decorators, the names its body assigns and the attributes each method sets on `self`), followed through a package's re-exports and through the imported class's own imported bases, up to 16 files. A base that is not followed (a star import, `import m` then `m.Base`, a module outside the project, a call) leaves the ancestry open, and the rule then says nothing.

**Why:** Python raises `TypeError: Cannot create a consistent method resolution order (MRO)` when the class statement runs.

```snipe
native: py/inconsistent-mro
message:
  why: "Python raises `TypeError: Cannot create a consistent method resolution order (MRO)` when the class statement runs"
  after_fix: "The bases are ordered so a method resolution order exists, so the class can be defined; Python refuses it otherwise"
```

## How to fix

1. List the more derived base first (`class C(B, A)`), or
2. drop the base the other one already brings.

## Examples

### Python

#### Don't

```python
class A: ...


class B(A): ...


class C(A, B): ...
```

#### Do

```python
class A: ...


class B(A): ...


class C(B, A): ...
```
