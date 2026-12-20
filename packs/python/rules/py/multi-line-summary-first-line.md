---
id: py/multi-line-summary-first-line
title: "A multi-line docstring's summary starts on the first line"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/D212, pylint/docstring-first-line-empty]
since: 0.5.0
---

A docstring of more than one line starts its summary right after the opening quotes, not on the next line. It is the opposite convention to `py/multi-line-summary-second-line`; a project turns on one of the two.

**Why:** One place for the summary keeps docstrings consistent; `inspect.getdoc` reads both the same.

```snipe
utils:
  docstring:
    kind: string
    inside:
      kind: expression_statement
      nthChild: 1
      any:
        - inside: {kind: block, inside: {kind: function_definition}}
        - inside: {kind: block, inside: {kind: class_definition}}
        - inside: {kind: module}
match:
  matches: docstring
  regex: '^[rRuU]?(?:"""|'''''')[ \t]*\n[ \t]*\S[^\n]*\n'
  all:
    - has: {nthChild: 1, pattern: $AT_SPAN}
at: "$AT_SPAN"
message:
  what: "A multi-line docstring's summary starts on the line after the opening quotes (line $$LINE)"
  why: "A project keeps its docstring summaries in one place, and this one starts on the second line while the convention in use starts on the first"
  after_fix: "The line break and indent after the opening quotes are removed; the docstring's text shifts by that, `inspect.getdoc` reads it the same, and behaviour is unchanged"
fix:
  - edit-text: {pattern: '^([rRuU]?(?:"""|''''''))[ \t]*\n[ \t]*', replace: '$1'}
```

## Examples

### Python

#### Don't

```python
def get(user_id):
    """
    Return the user with this id.

    Raises KeyError when there is none.
    """
```

#### Do

```python
def get(user_id):
    """Return the user with this id.

    Raises KeyError when there is none.
    """
```
