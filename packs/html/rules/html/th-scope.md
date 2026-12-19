---
id: html/th-scope
title: "Header cells in complex tables have scope"
languages: [html]
fix: suggest
fix_reason: "the choices are `scope=\"col\"` and `scope=\"row\"`, the default by where the header stands (the first row heads columns, a row's first cell heads the row); the reviewer confirms it"
stability: preview
options:
  strict: { type: "boolean", default: false, description: "check simple tables too" }
ported_from: [html-validate/wcag/h63]
tags: [a11y]
since: 0.1.0
---

In a table whose headers are not just the first row or just the first column, every `<th>` has `scope` (`row`, `col`, `rowgroup` or `colgroup`).

**Why:** Screen readers announce each cell with its headers; `scope` tells them which headers belong to which cells.

```snipe
native: html/th-scope
message:
  why: "Screen readers announce each cell with its headers; `scope` tells them which headers belong to which cells"
  after_fix: "Each header cell says whether it heads a row or a column, so screen readers read complex tables correctly"
```

## How to fix

1. Add `scope="col"` to column headers and `scope="row"` to row headers.

## Examples

### HTML

#### Don't

```html
<table>
  <tr><th>Name</th><th>Age</th></tr>
  <tr><th>Ada</th><td>36</td></tr>
</table>
```

#### Do

```html
<table>
  <tr><th scope="col">Name</th><th scope="col">Age</th></tr>
  <tr><th scope="row">Ada</th><td>36</td></tr>
</table>
```
