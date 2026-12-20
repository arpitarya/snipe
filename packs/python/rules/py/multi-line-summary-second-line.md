---
id: py/multi-line-summary-second-line
title: "A multi-line docstring's summary starts on the second line"
languages: [python]
fix: auto
stability: preview
ported_from: [ruff/D213]
since: 0.5.0
---

A docstring of more than one line, whose closing quotes are on their own line, starts its summary on the line after the opening quotes. It is the opposite convention to `py/multi-line-summary-first-line`; a project turns on one of the two.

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
  regex: '^[rRuU]?(?:"""|'''''')[ \t]*\S[^\n]*\n[\s\S]*\n[ \t]*(?:"""|'''''')$'
  all:
    - has: {nthChild: 1, pattern: $AT_SPAN}
at: "$AT_SPAN"
message:
  what: "A multi-line docstring's summary starts on the opening-quote line (line $$LINE)"
  why: "A project keeps its docstring summaries in one place, and this one starts on the first line while the convention in use starts on the second"
  after_fix: "A line break and indent are added after the opening quotes; the docstring's text shifts by that, `inspect.getdoc` reads it the same, and behaviour is unchanged"
fix:
  - edit-text: {pattern: '^([rRuU]?(?:"""|''''''))[ \t]*(\S[\s\S]*\n([ \t]*)(?:"""|''''''))$', replace: "$1\n$3$2"}
```

## Examples

### Python

#### Don't

```python
def get(user_id):
    """Return the user with this id.

    Raises KeyError when there is none.
    """
```

#### Do

```python
def get(user_id):
    """
    Return the user with this id.

    Raises KeyError when there is none.
    """
```
