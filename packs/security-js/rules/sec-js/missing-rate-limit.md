---
id: sec-js/missing-rate-limit
title: "A login or reset route has a rate limit"
languages: [javascript, jsx, typescript, tsx]
fix: manual
fix_reason: "the limits that fit the route are a decision for the author"
fix_exception: value
stability: preview
security: { cwe: [770, 307], owasp: ["A07:2025"], severity: medium }
since: 0.3.0
---

A route that signs in, resets a password or checks a one-time code is registered with middleware, and the file mentions a rate limiter.

**Why:** Without a limit an attacker tries passwords, codes and reset tokens as fast as the server answers (CWE-307, CWE-770).

```snipe
match:
  all:
    - pattern: $A.post($P, $H)
    - not:
        inside:
          kind: program
          stopBy: end
          has:
            stopBy: end
            regex: '(?i)rate-?limit|limiter|throttle|slow-?down'
constraints:
  P:
    kind: string
    regex: '(?i)login|signin|sign-in|reset|forgot|otp|verify|2fa|mfa|password|token'
  H:
    any:
      - kind: arrow_function
      - kind: function_expression
at: "$A"
message:
  what: "The sign-in route `$P` has no rate limit in this file"
  why: "Without a limit an attacker can try passwords, one-time codes and reset tokens as fast as the server answers (brute force and credential stuffing)"
  after_fix: "You add a limiter to the route and a lock-out or growing delay after repeated failures; the limits are yours to choose, and legitimate users who mistype are slowed at that point"
```

## How to fix

1. Add `express-rate-limit` (or the framework's equivalent) to the route: a few attempts per minute per address and per account.
2. Add a lock-out or a growing delay after repeated failures, and log them.

## Examples

### JavaScript

#### Don't

```js
app.post("/login", (req, res) => {
  signIn(req, res);
});
```

#### Do

```js
const loginLimiter = rateLimit({ windowMs: 60000, max: 10 });
app.post("/login", loginLimiter, (req, res) => {
  signIn(req, res);
});
```

### JSX

#### Don't

```jsx
app.post("/login", (req, res) => {
  signIn(req, res);
});
```

#### Do

```jsx
const loginLimiter = rateLimit({ windowMs: 60000, max: 10 });
app.post("/login", loginLimiter, (req, res) => {
  signIn(req, res);
});
```

### TypeScript

#### Don't

```ts
app.post("/login", (req, res) => {
  signIn(req, res);
});
```

#### Do

```ts
const loginLimiter = rateLimit({ windowMs: 60000, max: 10 });
app.post("/login", loginLimiter, (req, res) => {
  signIn(req, res);
});
```

### TSX

#### Don't

```tsx
app.post("/login", (req, res) => {
  signIn(req, res);
});
```

#### Do

```tsx
const loginLimiter = rateLimit({ windowMs: 60000, max: 10 });
app.post("/login", loginLimiter, (req, res) => {
  signIn(req, res);
});
```
