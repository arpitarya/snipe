---
id: html/prefer-native-element
title: "Native elements instead of ARIA roles"
languages: [html]
fix: suggest
fix_reason: "the element becomes the native one its role names, the role and an implied `tabindex=\"0\"` dropped (a button gets `type=\"button\"`); its styles and scripts may target the old tag, which the reviewer checks"
fix_exception: restructure
stability: preview
ported_from: [html-validate/prefer-native-element]
tags: [a11y]
since: 0.1.0
---

An element doesn't take a role a native element provides, such as `role="button"` on a `<div>` or `role="navigation"` on a `<div>`.

**Why:** Native elements bring keyboard handling, focus and semantics for free; a role brings only the announcement.

```snipe
native: html/prefer-native-element
message:
  why: "Native elements bring keyboard handling, focus and semantics for free; a role brings only the announcement"
  after_fix: "The native element replaces the ARIA role, so keyboard behaviour and announcements come from the browser"
```

## How to fix

1. Replace the element with the native one the message names.
2. Remove the `role` and any keyboard handling the native element now provides.

## Examples

### HTML

#### Don't

```html
<div role="button" tabindex="0">Save</div>
```

#### Do

```html
<button type="button">Save</button>
```
