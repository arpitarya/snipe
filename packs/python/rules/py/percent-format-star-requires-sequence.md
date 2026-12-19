---
id: py/percent-format-star-requires-sequence
title: "A `*` width in a `%` format takes a tuple"
languages: [python]
fix: suggest
fix_reason: "a dict literal with a value per `*` and per placeholder becomes a tuple of its values in their order, which assumes width comes before value; a named placeholder with `*`, or any other right side, is manual"
fix_exception: value
stability: preview
ported_from: [ruff/F508]
since: 0.1.0
---

A `%` format string using `*` for a width or precision is applied to a tuple.

**Why:** The `*` takes its value from the next positional argument, which a mapping doesn't have.

```snipe
native: py/percent-format-star-requires-sequence
message:
  why: "The `*` takes its value from the next positional argument, which a mapping doesn't have"
  after_fix: "The `*` width gets a tuple with the width first, so `%` formats as meant"
```

## How to fix

1. Pass a tuple with the width before the value.

## Examples

### Python

#### Don't

```py
message = "%*d" % {"width": 5, "value": 1}
```

#### Do

```py
message = "%*d" % (5, 1)
```
