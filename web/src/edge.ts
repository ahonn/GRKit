// The Cloudflare Pages worker (`_worker.js`). `_routes.json` sends it only the root page and the
// APK path, so it costs nothing for the other requests. scripts/prerender.mjs bundles it into the build.
import { LANGUAGE_PATHS, visitorLanguage } from './languagePage';
import { APK_PATH } from './links';
import { FALLBACK_APK, newestApk } from './newestApk';

/** How long each data center keeps the address of the newest APK, and the fallback after a failure. */
const NEWEST_APK_SECONDS = 3600;
const FALLBACK_APK_SECONDS = 300;

/** The cache of the data center. Workers add `default` to the standard `caches`; tests have none. */
declare const caches: (CacheStorage & { default?: Cache }) | undefined;

/** Sends the APK path to the APK of the newest app release, which a cache keeps for an hour. */
async function apkRedirect(request: Request, context?: Context): Promise<Response> {
  const cache = typeof caches === 'undefined' ? undefined : caches.default;
  const key = new URL('/app/newest-apk', request.url).href;
  let location = await (await cache?.match(key))?.text();
  if (!location) {
    location = await newestApk();
    const seconds = location === FALLBACK_APK ? FALLBACK_APK_SECONDS : NEWEST_APK_SECONDS;
    const stored = cache?.put(key, new Response(location, { headers: { 'Cache-Control': `max-age=${seconds}` } }));
    if (stored) context?.waitUntil(stored);
  }
  return new Response(null, {
    status: 302,
    headers: { Location: location, 'Cache-Control': 'public, max-age=600' },
  });
}

/** The headers of `_headers` for every path. Pages does not add them to worker responses. */
declare const __SITE_HEADERS__: Readonly<Record<string, string>>;

interface Env {
  ASSETS: { fetch(request: Request): Promise<Response> };
}

interface Context {
  waitUntil(promise: Promise<unknown>): void;
}

/** The request properties that Cloudflare adds. */
type EdgeRequest = Request & { cf?: { country?: string } };

export default {
  async fetch(request: EdgeRequest, env: Env, context?: Context): Promise<Response> {
    const url = new URL(request.url);
    if (url.pathname === APK_PATH && (request.method === 'GET' || request.method === 'HEAD')) {
      return apkRedirect(request, context);
    }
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
