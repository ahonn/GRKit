// The Cloudflare Pages worker (`_worker.js`). `_routes.json` sends it only the root page and the
// APK path, so it costs nothing for the other requests. scripts/prerender.mjs bundles it into the build.
import { LANGUAGE_PATHS, visitorLanguage } from './languagePage';
import { APK_PATH, REPOSITORY } from './links';

/** The releases of the repository, newest first. App Build publishes each app version as `app-v<version>`. */
const RELEASES_API = 'https://api.github.com/repos/ahonn/grkit/releases?per_page=100';
/** How long Cloudflare keeps the release list, and a browser the redirect to the APK, in seconds. */
const APK_CACHE_SECONDS = 300;

interface Release {
  tag_name: string;
  draft: boolean;
  assets: readonly { name: string; browser_download_url: string }[];
}

/**
 * The download URL of the APK of the newest app release that has its APK, or null. App Build
 * creates the release before it uploads the APK, so a release without it is skipped.
 */
export function newestApk(releases: readonly Release[]): string | null {
  let newest: { version: number[]; url: string } | null = null;
  for (const release of releases) {
    const version = /^app-v(\d+)\.(\d+)\.(\d+)$/.exec(release.tag_name)?.slice(1);
    if (release.draft || !version) continue;
    const asset = release.assets.find((file) => file.name === `GRKit-${version.join('.')}.apk`);
    const numbers = version.map(Number);
    if (asset && (!newest || compareVersions(numbers, newest.version) > 0)) {
      newest = { version: numbers, url: asset.browser_download_url };
    }
  }
  return newest?.url ?? null;
}

function compareVersions(a: readonly number[], b: readonly number[]): number {
  for (let i = 0; i < a.length; ++i) if (a[i] !== b[i]) return a[i]! - b[i]!;
  return 0;
}

/**
 * A redirect to the newest APK. Cloudflare keeps a good answer of the GitHub API for
 * APK_CACHE_SECONDS, so the worker stays far below its rate limit. Without an answer, the
 * visitor gets the releases page.
 */
async function apkRedirect(): Promise<Response> {
  let url: string | null = null;
  try {
    const response = await fetch(RELEASES_API, {
      headers: { Accept: 'application/vnd.github+json', 'User-Agent': 'grkit.app' },
      cf: { cacheTtlByStatus: { '200-299': APK_CACHE_SECONDS, '300-599': 0 } },
    } as RequestInit);
    if (response.ok) url = newestApk((await response.json()) as Release[]);
  } catch {
    url = null;
  }
  return new Response(null, {
    status: 302,
    headers: {
      Location: url ?? `${REPOSITORY}/releases`,
      'Cache-Control': url ? `public, max-age=${APK_CACHE_SECONDS}` : 'no-store',
    },
  });
}

/** The headers of `_headers` for every path. Pages does not add them to worker responses. */
declare const __SITE_HEADERS__: Readonly<Record<string, string>>;

interface Env {
  ASSETS: { fetch(request: Request): Promise<Response> };
}

/** The request properties that Cloudflare adds. */
type EdgeRequest = Request & { cf?: { country?: string } };

export default {
  async fetch(request: EdgeRequest, env: Env): Promise<Response> {
    const url = new URL(request.url);
    if (url.pathname === APK_PATH && (request.method === 'GET' || request.method === 'HEAD')) return apkRedirect();
    if (url.pathname === '/' && (request.method === 'GET' || request.method === 'HEAD')) {
      const language = visitorLanguage({
        cookie: request.headers.get('Cookie'),
        acceptLanguage: request.headers.get('Accept-Language'),
        country: request.cf?.country ?? null,
      });
      if (language !== 'en') {
        url.pathname = LANGUAGE_PATHS[language];
        return new Response(null, {
          status: 302,
          headers: { Location: url.href, 'Cache-Control': 'private, no-store', Vary: 'Accept-Language, Cookie' },
        });
      }
    }
    const asset = await env.ASSETS.fetch(request);
    const response = new Response(asset.body, asset);
    for (const [name, value] of Object.entries(__SITE_HEADERS__)) {
      if (!response.headers.has(name)) response.headers.set(name, value);
    }
    response.headers.append('Vary', 'Accept-Language, Cookie');
    return response;
  },
};
