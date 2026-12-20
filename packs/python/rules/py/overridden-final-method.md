---
id: py/overridden-final-method
title: "A method decorated `@final` is not overridden"
languages: [python]
fix: manual
fix_reason: "whether to drop `@final` or the override is the author's"
fix_exception: restructure
options: { follow_imports: { type: "boolean", default: false, description: "also read the classes the file imports from the project (`from m import Base`), from each file's graph facts; `py/project` sets it" } }
stability: preview
ported_from: [pylint/overridden-final-method]
since: 0.5.0
---

A class overrides a method that an ancestor in this file declares `@final`. Read from the classes of this file; without the option, a base the file imports makes the ancestry open, and the rule then says nothing. With `follow_imports` on (`py/project` sets it), a class the file imports with `from m import Name` from a file of the project is read too, from that file's graph facts (its bases, decorators, metaclass, methods with their parameters and decorators, the names its body assigns and the attributes each method sets on `self`), followed through a package's re-exports and through the imported class's own imported bases, up to 16 files. A base that is not followed (a star import, `import m` then `m.Base`, a module outside the project, a call) leaves the ancestry open, and the rule then says nothing.

**Why:** `final` says no override is allowed; the base class relies on its own method running as written.

```snipe
native: py/overridden-final-method
message:
  why: "`final` says no override is allowed; the base class relies on its own method running as written"
  after_fix: "The `@final` method is no longer overridden, so the guarantee `@final` gives holds"
```

## How to fix

1. Rename the method, or
2. remove `@final` from the base if overriding is meant to be allowed.

## Examples

### Python

#### Don't

```python
from typing import final


class Base:
    @final
    def run(self): ...


class Child(Base):
    def run(self): ...
```

#### Do

```python
from typing import final


class Base:
    @final
    def run(self): ...


class Child(Base):
    def start(self): ...
```
