# @snipelint/webpack-plugin

snipe's findings as webpack errors and warnings, for `webpack`, `webpack serve`
and **Rspack** (the same plugin, unchanged). It runs the `snipe` binary and
never lints itself, so a finding is the one `snipe check` prints.

```js
// webpack.config.js  (rspack.config.js is the same)
import SnipePlugin from "@snipelint/webpack-plugin";
export default { plugins: [new SnipePlugin()] };
```

- Watching (`webpack serve`, `--watch`): `snipe check --watch` on the `local` profile; a save that changes the findings recompiles once with them. Set `devServer.client.overlay.warnings: false` to keep warnings out of the overlay.
- A build: one `snipe check --profile ci`; an error is a compilation error (`failOnError: false` makes it a warning).
- Closing the watcher stops snipe.

Options: `profile`, `buildProfile`, `failOnError`, `paths`, `binary`.
