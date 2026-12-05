export interface SnipeOptions {
  /** Profile for `vite` (dev). Default `local`. */
  profile?: string;
  /** Profile for `vite build`. Default `ci`; `profile`, when set, wins. */
  buildProfile?: string;
  /** Fail the build on a snipe error. Default true. */
  failOnError?: boolean;
  /** Paths to check, relative to the Vite root. Default `["."]`. */
  paths?: string[];
  /** The snipe binary. Default: `SNIPE_BINARY`, the project's `snipe`, then PATH. */
  binary?: string;
}
export interface VitePlugin {
  name: string;
  [hook: string]: unknown;
}
export default function snipe(options?: SnipeOptions): VitePlugin;
export { snipe };
