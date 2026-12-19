---
id: py/function-uses-loop-variable
title: "Closures don't capture a loop variable by name"
languages: [python]
fix: suggest
fix_reason: "the loop variables the function reads become keyword-only defaults (`*, name=name`), bound when the function is made: the late binding becomes early, which is the fix and a change. A function that already takes `*`, `**` or `/` is manual"
fix_exception: restructure
stability: preview
ported_from: [ruff/B023, pylint/cell-var-from-loop]
since: 0.1.0
---

A function or lambda defined in a loop doesn't read a variable the loop rebinds, unless it is called or consumed straight away.

**Why:** Python closures look names up when they run, so every closure sees the loop's last value.

```snipe
native: py/function-uses-loop-variable
message:
  why: "Python closures look names up when they run, so every closure sees the loop's last value"
  after_fix: "Each closure binds the value meant for it, instead of every closure seeing the loop's last value"
```

## How to fix

1. Bind the current value with a default argument (`lambda name=name: …`) or `functools.partial`.

## Examples

### Python

#### Don't

```py
callbacks = []
for name in ["a", "b"]:
    callbacks.append(lambda: print(name))
```

#### Fixed

```py
callbacks = []
for name in ["a", "b"]:
    callbacks.append(lambda *, name=name: print(name))
```

#### Do

```py
callbacks = []
for name in ["a", "b"]:
    callbacks.append(lambda name=name: print(name))
```
