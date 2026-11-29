import { describe, expect, it } from 'vitest';
import { base64url, handleShare, shortCode, type Deps, type Env, type Summary } from '../src/share';

const RECIPE: Summary = { kind: 'recipe', recipe: { name: 'Odd Film', family: 'gr3' }, look: null };

/** Sink with its links by code, the requests it got, and a tag to add to new links. */
function fakeSink() {
  const links = new Map<string, { url: string; tags: string[] }>();
  const requests: { path: string; body?: unknown; auth: string | null }[] = [];
  return {
    links,
    requests,
    async fetch(request: Request): Promise<Response> {
      const url = new URL(request.url);
      const auth = request.headers.get('authorization');
      if (url.pathname === '/api/link/query') {
        requests.push({ path: url.pathname, auth });
        const link = links.get(url.searchParams.get('slug') ?? '');
        return link ? Response.json(link) : new Response('', { status: 404 });
      }
      const body = (await request.json()) as { slug: string; url: string; tags: string[] };
      requests.push({ path: url.pathname, body, auth });
      const existing = links.get(body.slug);
      if (existing) return Response.json({ link: existing, status: 'existing' });
      links.set(body.slug, { url: body.url, tags: body.tags });
      return Response.json({ link: links.get(body.slug), status: 'created' }, { status: 201 });
    },
  };
}

function setup(options: { limited?: boolean; full?: boolean; enabled?: boolean } = {}) {
  const sink = fakeSink();
  let added = 0;
  const limiter = { limit: async () => ({ success: !options.limited }) };
  const env: Env = {
    SHARE_ENABLED: options.enabled === false ? 'false' : 'true',
    SINK_ORIGIN: 'https://s.grkit.app',
    SINK_TOKEN: 'token-1234',
    SINK: sink,
    IP_10S: limiter,
    IP_60S: limiter,
    ALL_60S: limiter,
  };
  const deps: Deps = {
    decode: (text) => {
      if (text.startsWith('_')) throw new Error('bad payload');
      return RECIPE;
    },
    daily: { full: async () => Boolean(options.full), add: async () => void added++ },
  };
  return { sink, env, deps, added: () => added };
}

function share(body: Uint8Array, headers: Record<string, string> = {}, method = 'POST') {
  return new Request('https://grkit.app/api/share', {
    method,
    body: method === 'POST' ? body : undefined,
    headers: {
      'content-type': 'application/octet-stream',
      'content-length': String(body.length),
      'x-grkit-client': 'app/1.0',
      'cf-connecting-ip': '192.0.2.1',
      ...headers,
    },
  });
}

const PAYLOAD = new Uint8Array([1, 1, 1, 5, 0, 0, 40, 151]);

describe('handleShare', () => {
  it('makes one link to the share page of a payload, and answers it again', async () => {
    const { sink, env, deps, added } = setup();
    const first = await handleShare(share(PAYLOAD), env, deps);
    expect(first.status).toBe(200);
    const { code, url } = (await first.json()) as { code: string; url: string };
    expect(code).toBe(await shortCode(PAYLOAD));
    expect(url).toBe(`https://s.grkit.app/${code}`);
    const sent = sink.requests[0];
    expect(sent.auth).toBe('Bearer token-1234');
    expect(sent.body).toMatchObject({
      url: `https://grkit.app/recipe#${base64url(PAYLOAD)}`,
      slug: code,
      tags: ['grkit', 'recipe'],
      title: 'Odd Film · GRKit',
      description: 'GR III / GR IIIx',
    });
    // The same payload gets the same link, and counts once.
    const again = await handleShare(share(PAYLOAD), env, deps);
    expect(await again.json()).toEqual({ code, url });
    expect(added()).toBe(1);
  });

  it('refuses a request that is not a share it can trust', async () => {
    const { env, deps, sink } = setup();
    const status = async (request: Request) => (await handleShare(request, env, deps)).status;
    expect(await status(share(PAYLOAD, {}, 'GET'))).toBe(405);
    expect(await status(share(PAYLOAD, { 'x-grkit-client': '' }))).toBe(400);
    expect(await status(share(PAYLOAD, { 'content-type': 'application/json' }))).toBe(415);
    expect(await status(share(new Uint8Array(4097)))).toBe(413);
    // A payload that the decoder refuses (base64url text that starts with "_").
    expect(await status(share(new Uint8Array([0xff, 0xff])))).toBe(422);
    expect(await status(new Request('https://grkit.app/api/other', { method: 'POST' }))).toBe(404);
    expect(sink.requests).toHaveLength(0);
  });

  it('stops at the switch, the rate limits, and the daily cap', async () => {
    expect((await handleShare(share(PAYLOAD), setup({ enabled: false }).env, setup().deps)).status).toBe(503);
    const limited = setup({ limited: true });
    expect((await handleShare(share(PAYLOAD), limited.env, limited.deps)).status).toBe(429);
    // A full day still answers a link that exists, and no new one.
    const open = setup();
    await handleShare(share(PAYLOAD), open.env, open.deps);
    const full = setup({ full: true });
    full.env.SINK = open.sink;
    expect((await handleShare(share(PAYLOAD), full.env, full.deps)).status).toBe(200);
    const other = new Uint8Array([1, 1, 1, 7]);
    const refused = await handleShare(share(other), full.env, full.deps);
    expect(refused.status).toBe(503);
    expect(((await refused.json()) as { code: string }).code).toBe('share_unavailable');
  });

  it('answers 451 for a link that the owner blocked', async () => {
    const { sink, env, deps } = setup();
    sink.links.set(await shortCode(PAYLOAD), { url: 'https://grkit.app/recipe', tags: ['grkit', 'blocked'] });
    expect((await handleShare(share(PAYLOAD), env, deps)).status).toBe(451);
  });
});

describe('codes', () => {
  it('writes base64url as the core does', () => {
    expect(base64url(new Uint8Array([0xfb, 0xff]))).toBe('-_8');
    expect(base64url(new Uint8Array([1, 1, 1]))).toBe('AQEB');
  });

  it('gives a short code of 10 base32 letters, the same for the same bytes', async () => {
    const code = await shortCode(PAYLOAD);
    expect(code).toMatch(/^[a-z2-7]{10}$/);
    expect(await shortCode(PAYLOAD)).toBe(code);
    expect(await shortCode(new Uint8Array([2]))).not.toBe(code);
  });
});
