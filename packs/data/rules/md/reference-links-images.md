---
id: md/reference-links-images
title: "Reference links use a label that is defined"
languages: [markdown]
fix: suggest
fix_reason: "the defined labels within two edits of the missing one are choices, nearest first; a label with none near needs its definition written, and is manual"
fix_exception: value
stability: preview
options:
  ignored_labels: { type: "string[]", default: ["x"], description: "labels never reported (`x` is a task-list checkbox)" }
  shortcut_syntax: { type: "boolean", default: false, description: "also check `[label]` shortcuts, which plain bracketed text looks like" }
ported_from: [markdownlint/MD052]
since: 0.1.0
---

A reference link or image — `[text][label]`, `[label][]`, `![alt][label]` — uses a label that a `[label]: url` definition in the document defines. Labels match ignoring case and spacing.

**Why:** A reference to an undefined label isn't a link at all: it renders as the literal brackets.

```snipe
native: md/reference-links-images
message:
  why: "A reference to an undefined label isn't a link at all: it renders as the literal brackets"
  after_fix: "The reference names a defined label, so it renders as a link instead of literal brackets"
```

## How to fix

1. Check the label for a typo against the definitions.
2. Fix the label, or add the missing `[label]: url` definition.

## Examples

### Markdown

#### Don't

````md
Read [the spec][spek].

[spec]: https://spec.commonmark.org/
````

#### Fixed

````md
Read [the spec][spec].

[spec]: https://spec.commonmark.org/
````

#### Do

````md
Read [the spec][spec].

[spec]: https://spec.commonmark.org/
````

