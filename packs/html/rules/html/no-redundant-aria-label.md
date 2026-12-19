---
id: html/no-redundant-aria-label
title: "aria-label doesn't repeat the label"
languages: [html]
fix: auto
stability: preview
ported_from: [html-validate/no-redundant-aria-label]
tags: [a11y]
since: 0.1.0
---

A form control doesn't have an `aria-label` equal to the text of its `<label for>`.

**Why:** The label already names the control; the copy drifts out of date when only the visible label is edited.

```snipe
native: html/no-redundant-aria-label
message:
  why: "The label already names the control; the copy drifts out of date when only the visible label is edited"
  after_fix: "The `aria-label` that repeated the label is gone, so the name is announced once"
```

## Examples

### HTML

#### Don't

```html
<label for="q">Search</label>
<input type="text" id="q" aria-label="Search">
```

#### Do

```html
<label for="q">Search</label>
<input type="text" id="q">
```
