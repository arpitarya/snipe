---
id: py/subclassed-final-class
title: "A class decorated `@final` is not subclassed"
languages: [python]
fix: manual
fix_reason: "whether to drop `@final` or the subclass is the author's"
fix_exception: restructure
options: { follow_imports: { type: "boolean", default: false, description: "also read the classes the file imports from the project (`from m import Base`), from each file's graph facts; `py/project` sets it" } }
stability: preview
ported_from: [pylint/subclassed-final-class]
since: 0.5.0
---

A class of this file derives from another class of this file that is decorated `@final` (`typing.final`, `typing_extensions.final`). Read from the classes of this file; without the option, a base the file imports makes the ancestry open, and the rule then says nothing. With `follow_imports` on (`py/project` sets it), a class the file imports with `from m import Name` from a file of the project is read too, from that file's graph facts (its bases, decorators, metaclass, methods with their parameters and decorators, the names its body assigns and the attributes each method sets on `self`), followed through a package's re-exports and through the imported class's own imported bases, up to 16 files. A base that is not followed (a star import, `import m` then `m.Base`, a module outside the project, a call) leaves the ancestry open, and the rule then says nothing.

**Why:** `final` says no subclass is allowed; type checkers reject it and the class's own design assumed it.

```snipe
native: py/subclassed-final-class
message:
  why: "`final` says no subclass is allowed; type checkers reject it and the class's own design assumed it"
  after_fix: "The `@final` class is used by composition, so the guarantee `@final` gives holds"
```

## How to fix

1. Compose the final class instead of subclassing it, or
2. remove `@final` if it was wrong.

## Examples

### Python

#### Don't

```python
from typing import final


@final
class Base: ...


class Child(Base): ...
```

#### Do

```python
from typing import final


@final
class Base: ...


class Child:
    def __init__(self):
        self.base = Base()
```
