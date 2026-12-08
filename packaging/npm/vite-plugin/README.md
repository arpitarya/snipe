# @snipelint/vite-plugin

snipe's findings while `vite` runs. It never lints itself: it runs the
`snipe` binary (`snipe check --watch --format json`), so a finding is the
same one `snipe check` prints.

```js
// vite.config.js
import snipe from "@snipelint/vite-plugin";
export default { plugins: [snipe()] };
```

- `vite` (dev): the `local` profile; errors go to Vite's overlay and the terminal, warnings to the terminal only.
- `vite build`: one `snipe check --profile ci`; an error fails the build (`failOnError: false` makes it a warning).
- Stopping the dev server stops the watcher.

Options: `profile`, `buildProfile`, `failOnError`, `paths`, `binary`. The binary is
`SNIPE_BINARY`, else the project's own `snipelint` package, else `snipe` on PATH.
