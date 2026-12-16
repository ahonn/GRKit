// Finds the APK of the newest app release, for the site's APK link (edge.ts).
import { REPOSITORY } from './links';

/**
 * The APK on the prerelease `app-latest`, which App Build fills with each build. The link uses it
 * only when the newest app release cannot be found, because a deleted `app-latest` breaks it.
 */
export const FALLBACK_APK = `${REPOSITORY}/releases/download/app-latest/GRKit.apk`;

/**
 * The feed of the newest releases. The worker reads it, not the GitHub API: without a token, the
 * API limits each address, and every worker on a Cloudflare address shares that limit.
 */
const RELEASE_FEED = `${REPOSITORY}/releases.atom`;

/** The newest app releases that the worker tries, newest first, before it uses the fallback. */
const TRIED_VERSIONS = 3;

/** The versions of the app releases (`app-v<version>`) in a release feed, newest first. */
export function appVersions(feed: string): string[] {
  const versions = new Set<string>();
  for (const match of feed.matchAll(/\/releases\/tag\/app-v(\d+\.\d+\.\d+)"/g)) versions.add(match[1]!);
  const parts = (version: string) => version.split('.').map(Number);
  return [...versions].sort((a, b) => {
    const [x, y] = [parts(a), parts(b)];
    return y[0]! - x[0]! || y[1]! - x[1]! || y[2]! - x[2]!;
  });
}

/** The APK that App Build puts on the release of an app version. */
export function versionApk(version: string): string {
  return `${REPOSITORY}/releases/download/app-v${version}/GRKit-${version}.apk`;
}

/**
 * The APK of the newest app release that has one. A release has no APK for a short time while App
 * Build makes it, so each candidate is checked. Any failure gives the fallback.
 */
export async function newestApk(): Promise<string> {
  try {
    const feed = await fetch(RELEASE_FEED);
    if (!feed.ok) return FALLBACK_APK;
    for (const version of appVersions(await feed.text()).slice(0, TRIED_VERSIONS)) {
      const apk = versionApk(version);
      // GitHub answers a release file with a redirect to its storage, and a missing one with 404.
      const check = await fetch(apk, { method: 'HEAD', redirect: 'manual' });
      if (check.status === 302 || check.ok) return apk;
    }
  } catch {
    // The fallback below.
  }
  return FALLBACK_APK;
}
