---
id: py/not-async-context-manager
title: "`async with` takes an async context manager"
languages: [python]
fix: manual
fix_reason: "which object to enter, or whether to use `with`, is the author's"
fix_exception: restructure
options: { follow_imports: { type: "boolean", default: false, description: "also read the classes the file imports from the project (`from m import Base`), from each file's graph facts; `py/project` sets it" } }
stability: preview
ported_from: [pylint/not-async-context-manager]
since: 0.5.0
---

`async with x:` where `x` is a literal, a call of a builtin such as `slice(None)`, a call of a function of this file decorated with `contextlib.contextmanager` (a synchronous generator manager), or an instance of a class of this file whose chain (every base in the file) does not define both `__aenter__` and `__aexit__`. Without the option, a class with a base the file imports is not read; With `follow_imports` on (`py/project` sets it), a class the file imports with `from m import Name` from a file of the project is read too, from that file's graph facts (its bases, decorators, metaclass, methods with their parameters and decorators, the names its body assigns and the attributes each method sets on `self`), followed through a package's re-exports and through the imported class's own imported bases, up to 16 files. A base that is not followed (a star import, `import m` then `m.Base`, a module outside the project, a call) leaves the ancestry open, and the rule then says nothing. A class with a metaclass, a class whose name ends in `Mixin`, and any value the file does not state are not read.

**Why:** Python raises `TypeError: 'X' object does not support the asynchronous context manager protocol` when the block is entered.

```snipe
native: py/not-async-context-manager
message:
  why: "Python raises `TypeError: 'X' object does not support the asynchronous context manager protocol` when the block is entered"
  after_fix: "The `with` matches the kind of context manager, so entering it no longer raises `TypeError`"
```

## How to fix

1. Use `with` for a synchronous manager, or
2. use `contextlib.asynccontextmanager`, or give the class `__aenter__` and `__aexit__`.

## Examples

### Python

#### Don't

```python
import contextlib


@contextlib.contextmanager
def opened():
    yield


async def main():
    async with opened():
        pass
```

#### Do

```python
import contextlib


@contextlib.asynccontextmanager
async def opened():
    yield


async def main():
    async with opened():
        pass
```
