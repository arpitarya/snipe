# js/no-multiple-promise-resolver-calls — cases

### case: reject then resolve, no return

```js
new Promise((resolve, reject) => {
  if (error) { reject(error); }
  resolve(value);
});
```

```expect
3:3 js/no-multiple-promise-resolver-calls
```

### case: exclusive branches

```js
new Promise((resolve, reject) => {
  if (error) { reject(error); } else { resolve(value); }
});
```

```expect
(none)
```

### case: return after the first call

```js
new Promise((resolve, reject) => {
  if (error) { reject(error); return; }
  resolve(value);
});
```

```expect
(none)
```

### case: a throw before resolve reaches the catch

```js
new Promise((resolve, reject) => {
  try { resolve(mayThrow()); } catch (error) { reject(error); }
});
```

```expect
(none)
```

### case: a throw after resolve reaches the catch

```js
new Promise((resolve, reject) => {
  try { resolve(value); mayThrow(); } catch (error) { reject(error); }
});
```

```expect
2:55 js/no-multiple-promise-resolver-calls
```

### case: a call in a loop

```js
new Promise((resolve) => {
  for (const item of items) { resolve(item); }
});
```

```expect
2:31 js/no-multiple-promise-resolver-calls
```

### case: a loop that returns after the call

```js
new Promise((resolve) => {
  for (const item of items) { if (item.ok) { resolve(item); return; } }
  resolve(null);
});
```

```expect
(none)
```

### case: process.exit ends the path

```js
new Promise((resolve, reject) => {
  if (error) { reject(error); process.exit(1); }
  resolve(value);
});
```

```expect
(none)
```

### case: a callback is its own function

```js
new Promise((resolve, reject) => {
  stream.on("end", () => resolve(data));
  stream.on("error", (e) => reject(e));
});
```

```expect
(none)
```

### case: a shadowed Promise is not checked

```js
const Promise = MyPromise;
new Promise((resolve, reject) => { reject(e); resolve(v); });
```

```expect
(none)
```

### case: switch fallthrough

```js
new Promise((resolve, reject) => {
  switch (kind) {
    case "a": resolve(1);
    case "b": resolve(2); break;
    default: reject(new Error(kind));
  }
});
```

```expect
4:15 js/no-multiple-promise-resolver-calls
```

### case: a function executor, both calls in sequence

```js
new Promise(function (ok, fail) { fail(err); ok(v); });
```

```expect
1:46 js/no-multiple-promise-resolver-calls
```
