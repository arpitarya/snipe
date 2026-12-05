export interface SnipePluginOptions {
  /** Profile when watching (`webpack serve`, `--watch`). Default `local`. */
  profile?: string;
  /** Profile for a one-off build. Default `ci`; `profile`, when set, wins. */
  buildProfile?: string;
  /** Report snipe errors as compilation errors, which fail the build. Default true; false makes them warnings. */
  failOnError?: boolean;
  /** Paths to check, relative to the compiler context. Default `["."]`. */
  paths?: string[];
  /** The snipe binary. Default: `SNIPE_BINARY`, the project's `snipe`, then PATH. */
  binary?: string;
}
export class SnipePlugin {
  constructor(options?: SnipePluginOptions);
  apply(compiler: unknown): void;
}
export default SnipePlugin;
