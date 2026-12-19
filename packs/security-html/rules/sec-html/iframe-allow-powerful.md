---
id: sec-html/iframe-allow-powerful
title: "A cross-origin iframe is not given a powerful feature"
languages: [html]
fix: suggest
fix_reason: "the powerful features are removed from `allow` (the attribute with them when nothing else is left); the framed page then can't use them, which the reviewer confirms"
stability: preview
security: { cwe: [250], owasp: ["A02:2025"], severity: low }
since: 0.2.0
---

An `<iframe>` whose `src` is on another origin does not list `camera`, `microphone`, `geolocation`, `payment` or another powerful feature in `allow`.

**Why:** The framed site gets the permission prompt, with the page's name on it, and whatever that site serves later inherits the grant.

```snipe
native: sec-html/iframe-allow-powerful
message:
  why: "The framed site gets the permission prompt, with the page's name on it, and whatever that site serves later inherits the grant"
  after_fix: "The cross-origin frame no longer gets the powerful feature, so embedded content cannot use the camera, microphone or location"
```

## How to fix

1. Drop the feature from `allow`.
2. Or limit it to the origin that needs it: `allow="camera https://meet.example.com"`, and keep `'none'` for the rest.

## Examples

### HTML

#### Don't

```html
<iframe src="https://meet.example.com/room" allow="camera; microphone"></iframe>
```

#### Fixed

```html
<iframe src="https://meet.example.com/room"></iframe>
```

#### Do

```html
<iframe src="https://meet.example.com/room" allow="fullscreen"></iframe>
```
