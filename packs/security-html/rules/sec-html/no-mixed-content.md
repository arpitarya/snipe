---
id: sec-html/no-mixed-content
title: "Subresources and forms load over HTTPS"
languages: [html]
fix: suggest
fix_reason: "the host may not serve HTTPS; check that it does before switching"
stability: preview
security: { cwe: [319], owasp: ["A04:2025"], severity: medium }
since: 0.2.0
---

A `src`, a form `action`, a stylesheet or script `href` and a download link never use `http://`.

**Why:** A resource fetched over plain HTTP can be read and changed by anyone on the network, and a browser blocks or warns about it on an HTTPS page.

```snipe
native: sec-html/no-mixed-content
message:
  why: "A resource fetched over plain HTTP can be read and changed by anyone on the network, and a browser blocks or warns about it on an HTTPS page"
  after_fix: "The subresource or form uses HTTPS, so the browser loads or sends it instead of blocking it or exposing it"
```

## Examples

### HTML

#### Don't

```html
<script src="http://cdn.example.com/lib.js"></script>
```

#### Do

```html
<script src="https://cdn.example.com/lib.js"></script>
```
