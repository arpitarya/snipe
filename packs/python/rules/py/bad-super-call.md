---
id: py/bad-super-call
title: "`super()` names the class it is called in"
languages: [python]
fix: suggest
fix_reason: "naming the enclosing class changes which method runs (it stops skipping a level), so it is offered, not applied"
options: { follow_imports: { type: "boolean", default: false, description: "also read the classes the file imports from the project (`from m import Base`), from each file's graph facts; `py/project` sets it" } }
stability: preview
ported_from: [pylint/bad-super-call]
since: 0.5.0
---

`super(X, self)` in a method of class `C`, where `X` is another class of this file (or, with `follow_imports` on, a class the file imports from the project; `py/project` sets it). The first argument names the class the lookup starts after, which is the class the method is in; naming another class skips or repeats a level. `super(type(self), self)` and `super(self.__class__, self)` are not read.

**Why:** `super(Parent, self).run()` inside `Child` runs the grandparent's `run`.

```snipe
native: py/bad-super-call
message:
  why: "`super(Parent, self).run()` inside `Child` runs the grandparent's `run`"
  after_fix: "`super()` names the enclosing class, so the method resolution order is followed as written"
```

## How to fix

1. Name the enclosing class, or call `super()` with no arguments.

## Examples

### Python

#### Don't

```python
class Base:
    def run(self):
        pass


class Child(Base):
    def run(self):
        super(Base, self).run()
```

#### Fixed

```python
class Base:
    def run(self):
        pass


class Child(Base):
    def run(self):
        super(Child, self).run()
```

#### Do

```python
class Base:
    def run(self):
        pass


class Child(Base):
    def run(self):
        super().run()
```
