/**
 * The share endpoint (`POST /api/share`): it checks a share payload
 * (`grkit_core::share`), makes its short link in Sink, and answers the link.
 * Sink stays unmodified: this Worker alone holds the Sink token, and it only
 * makes links to the share pages of grkit.app, so Sink cannot become an open
 * redirect. The order of the checks is the abuse control of the design
 * (share-plan, section 7b).
 */

/** The most bytes of a payload that the endpoint takes: `grkit_core::share::PAYLOAD_MAX`, the
 * limit of the format, so each payload that the app makes can be sent. Its link is about
 * 5.5 K characters, under the URL limit of Sink. */
export const BODY_MAX = 4096;
export const CODE_LENGTH = 10;

/** What `decodeShare` of the wasm build says about a payload. */
export interface Summary {
  kind: 'recipe' | 'filmlook';
  recipe?: { name: string; family: 'gr3' | 'gr4' | 'gr4Monochrome' };
  look?: { name: string } | null;
}

export interface Limiter {
  limit(options: { key: string }): Promise<{ success: boolean }>;
}

/** The count of new links of the UTC day, for the daily cap. */
export interface DailyCount {
  full(): Promise<boolean>;
  add(): Promise<void>;
}

export interface Env {
  SHARE_ENABLED: string;
  SINK_ORIGIN: string;
  SINK_TOKEN: string;
  SINK: { fetch(request: Request): Promise<Response> };
  IP_10S: Limiter;
  IP_60S: Limiter;
  ALL_60S: Limiter;
}

export interface Deps {
  /** The summary of the payload text, or a throw when it cannot be trusted. */
  decode(text: string): Summary;
  daily: DailyCount;
}

/** A problem answer (RFC 9457), as the Wi-Fi service answers. */
function problem(status: number, code: string, detail: string): Response {
  return new Response(JSON.stringify({ status, code, detail }), {
    status,
    headers: { 'content-type': 'application/problem+json' },
  });
}

export async function handleShare(request: Request, env: Env, deps: Deps): Promise<Response> {
  if (new URL(request.url).pathname !== '/api/share') return problem(404, 'not_found', 'No such path.');
  if (request.method !== 'POST') return problem(405, 'method_not_allowed', 'Send the payload with POST.');
  if (env.SHARE_ENABLED !== 'true') return problem(503, 'share_disabled', 'Sharing is off for now.');
  if (!request.headers.get('x-grkit-client')) return problem(400, 'missing_client', 'Name the client.');
  if (request.headers.get('content-type') !== 'application/octet-stream') {
    return problem(415, 'unsupported_media_type', 'Send the payload as application/octet-stream.');
  }
  const length = Number(request.headers.get('content-length'));
  if (!Number.isInteger(length) || length <= 0 || length > BODY_MAX) {
    return problem(413, 'payload_too_large', `Send at most ${BODY_MAX} bytes.`);
  }
  const address = request.headers.get('cf-connecting-ip') ?? 'unknown';
  for (const [limiter, key] of [
    [env.IP_10S, address],
    [env.IP_60S, address],
    [env.ALL_60S, 'all'],
  ] as const) {
    if (!(await limiter.limit({ key })).success) {
      return problem(429, 'rate_limited', 'Too many shares. Try again in a minute.');
    }
  }
  const body = new Uint8Array(await request.arrayBuffer());
  if (body.length === 0 || body.length > BODY_MAX) {
    return problem(413, 'payload_too_large', `Send at most ${BODY_MAX} bytes.`);
  }
  const text = base64url(body);
  let summary: Summary;
  try {
    summary = deps.decode(text);
  } catch {
    return problem(422, 'invalid_share', 'The payload is not a share that GRKit can read.');
  }
  const code = await shortCode(body);
  const url = `${env.SINK_ORIGIN}/${code}`;
  const auth = { authorization: `Bearer ${env.SINK_TOKEN}` };
  if (await deps.daily.full()) {
    // Only a link that exists can still be answered today.
    const existing = await env.SINK.fetch(
      new Request(`${env.SINK_ORIGIN}/api/link/query?slug=${code}`, { headers: auth }),
    );
    if (!existing.ok) return problem(503, 'share_unavailable', 'Sharing is full for today. Try again tomorrow.');
    const link = (await existing.json()) as SinkLink;
    return blocked(link) ?? Response.json({ code, url });
  }
  const page = summary.kind === 'recipe' ? 'recipe' : 'filmlook';
  const answer = await env.SINK.fetch(
    new Request(`${env.SINK_ORIGIN}/api/link/upsert`, {
      method: 'POST',
      headers: { ...auth, 'content-type': 'application/json' },
      body: JSON.stringify({
        url: `https://grkit.app/${page}#${text}`,
        slug: code,
        tags: ['grkit', page],
        title: title(summary),
        description: description(summary),
      }),
    }),
  );
  if (!answer.ok) return problem(502, 'sink_failed', 'The short link service did not answer.');
  const { link, status } = (await answer.json()) as { link: SinkLink; status: string };
  const refused = blocked(link);
  if (refused) return refused;
  if (status === 'created') await deps.daily.add();
  return Response.json({ code, url });
}

interface SinkLink {
  tags?: string[];
}

/** 451 for a link that the owner took down (the tag `blocked`). */
function blocked(link: SinkLink): Response | undefined {
  return link.tags?.includes('blocked')
    ? problem(451, 'share_blocked', 'This share was removed.')
    : undefined;
}

const LINES = { gr3: 'GR III / GR IIIx', gr4: 'GR IV', gr4Monochrome: 'GR IV Monochrome' } as const;

/** The Open Graph title of the link: what a chat shows of it. */
export function title(summary: Summary): string {
  if (summary.kind === 'filmlook') return `${summary.look?.name ?? 'Film Look'} · GRKit`;
  return `${summary.recipe?.name || 'Recipe'} · GRKit`;
}

export function description(summary: Summary): string {
  if (summary.kind === 'filmlook') return 'A Film Look for GRKit';
  const line = summary.recipe ? LINES[summary.recipe.family] : '';
  return summary.look ? `${line} · ${summary.look.name}` : line;
}

const BASE64URL = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_';

/** base64url without padding, as `grkit_core::share::to_text` writes it. */
export function base64url(bytes: Uint8Array): string {
  let out = '';
  for (let i = 0; i < bytes.length; i += 3) {
    const chunk = bytes.subarray(i, i + 3);
    const n = (chunk[0] << 16) | ((chunk[1] ?? 0) << 8) | (chunk[2] ?? 0);
    for (let k = 0; k <= chunk.length; k++) out += BASE64URL[(n >> (18 - 6 * k)) & 63];
  }
  return out;
}

const BASE32 = 'abcdefghijklmnopqrstuvwxyz234567';

/** The code of a payload: the first characters of the lowercase base32 of its SHA-256. */
export async function shortCode(bytes: Uint8Array): Promise<string> {
  const hash = new Uint8Array(await crypto.subtle.digest('SHA-256', bytes));
  let out = '';
  let bits = 0;
  let value = 0;
  for (const byte of hash) {
    value = (value << 8) | byte;
    bits += 8;
    while (bits >= 5 && out.length < CODE_LENGTH) {
      out += BASE32[(value >> (bits - 5)) & 31];
      bits -= 5;
    }
    value &= (1 << bits) - 1;
  }
  return out;
}
