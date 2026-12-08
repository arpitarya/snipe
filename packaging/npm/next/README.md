# @snipelint/next

snipe's findings in `next dev` and `next build`. It runs the `snipe` binary
and never lints itself.

```js
// next.config.js
import { withSnipe } from "@snipelint/next";
export default withSnipe({ /* your config */ });
```

- Under **webpack**: the client compile carries `@snipelint/webpack-plugin`'s behaviour (errors and warnings in the dev overlay and terminal; `next build` fails on an error).
- Under **Turbopack**, which has no webpack-plugin API: `next dev` runs the watcher beside the server and prints findings to the terminal; `next build` runs one `snipe check --profile ci` first and fails on an error.

Options: `profile`, `buildProfile`, `failOnError`, `paths`, `binary`.
