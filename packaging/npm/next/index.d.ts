export interface SnipeNextOptions {
  /** Profile for `next dev`. Default `local`. */
  profile?: string;
  /** Profile for `next build`. Default `ci`; `profile`, when set, wins. */
  buildProfile?: string;
  /** Fail `next build` on a snipe error. Default true. */
  failOnError?: boolean;
  /** Paths to check, relative to the project. Default `["."]`. */
  paths?: string[];
  /** The snipe binary. Default: `SNIPE_BINARY`, the project's `snipe`, then PATH. */
  binary?: string;
}
type NextConfig = Record<string, unknown>;
export function withSnipe(
  nextConfig?: NextConfig | ((phase: string, ctx: { defaultConfig: NextConfig; dir?: string }) => NextConfig | Promise<NextConfig>),
  options?: SnipeNextOptions,
): (phase: string, ctx: { defaultConfig: NextConfig; dir?: string }) => Promise<NextConfig>;
export default withSnipe;
