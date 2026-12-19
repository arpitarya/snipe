---
id: html/autocomplete-password
title: "Password fields say which password they want"
languages: [html]
fix: suggest
fix_reason: "the choices are `new-password` and `current-password`, the default `new-password` in a form with two password fields and `current-password` otherwise"
stability: preview
options:
  preferred: { type: "string", default: "", description: "one value every password field must use, such as `current-password`" }
ported_from: [html-validate/autocomplete-password]
since: 0.1.0
---

An `<input type="password">` has `autocomplete`, set to `new-password` or `current-password`, not `off`.

**Why:** Password managers autofill password fields anyway; saying which kind stops them filling a saved password into a "new password" field.

```snipe
native: html/autocomplete-password
message:
  why: "Password managers autofill password fields anyway; saying which kind stops them filling a saved password into a \"new password\" field"
  after_fix: "The password field names which password it wants, so password managers fill or generate the right one"
```

## How to fix

1. Use `autocomplete="current-password"` on a sign-in form.
2. Use `autocomplete="new-password"` on a sign-up or change-password form.

## Examples

### HTML

#### Don't

```html
<input type="password" name="pw">
```

#### Fixed

```html
<input autocomplete="current-password" type="password" name="pw">
```

#### Do

```html
<input type="password" name="pw" autocomplete="current-password">
```
