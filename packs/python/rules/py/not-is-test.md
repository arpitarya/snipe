---
id: py/not-is-test
title: "Write `x is not y`"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/E714]
since: 0.1.0
---

An identity test is negated as `x is not y`, not `not x is y`.

**Why:** `not x is y` reads as `(not x) is y`; `is not` says what is meant.

```snipe
native: py/not-is-test
message:
  why: "`not x is y` reads as `(not x) is y`; `is not` says what is meant"
  after_fix: "`is not` replaces `not … is`, so the test reads as one operator; the result does not change"
```

## Examples

### Python

#### Don't

```py
if not value is None:
    use(value)
```

#### Do

```py
if value is not None:
    use(value)
```
