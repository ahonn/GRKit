import { afterEach, describe, expect, it, vi } from 'vitest';
import edge from './edge';
import {
  acceptedLanguages,
  cookieValue,
  fastbootPath,
  installPath,
  isFastbootPath,
  isInstallAnchor,
  pathLanguage,
  pathPage,
  resourcesPath,
  visitorLanguage,
  type Visitor,
} from './languagePage';

const visitor = (fields: Partial<Visitor>): Visitor => ({ cookie: null, acceptLanguage: null, country: null, ...fields });

describe('pathLanguage', () => {
  it('reads the language page of an address', () => {
    expect(pathLanguage('/')).toBe('en');
    expect(pathLanguage('/zh-hant/')).toBe('zh-Hant');
    expect(pathLanguage('/zh-Hans')).toBe('zh-Hans');
    expect(pathLanguage('/ja/')).toBe('ja');
    expect(pathLanguage('/ko')).toBe('ko');
    expect(pathLanguage('/es/')).toBe('es');
    expect(pathLanguage('/th/')).toBe('th');
    expect(pathLanguage('/faq')).toBe('en');
  });

  it('reads the language of a fast-boot firmware page', () => {
    expect(pathLanguage('/fastboot/')).toBe('en');
    expect(pathLanguage('/zh-hans/fastboot')).toBe('zh-Hans');
    expect(pathLanguage('/ko/fastboot/')).toBe('ko');
    expect(isFastbootPath('/ja/fastboot')).toBe(true);
    expect(isFastbootPath('/ja/')).toBe(false);
    expect(isFastbootPath('/faq/fastboot/')).toBe(false);
    expect(fastbootPath('zh-Hant')).toBe('/zh-hant/fastboot/');
    expect(fastbootPath('en')).toBe('/fastboot/');
  });

  it('reads the language of an installer page', () => {
    expect(pathPage('/install/')).toEqual({ language: 'en', page: 'install' });
    expect(pathPage('/zh-Hant/install')).toEqual({ language: 'zh-Hant', page: 'install' });
    expect(pathPage('/ko/fastboot/')).toEqual({ language: 'ko', page: 'fastboot' });
    expect(pathPage('/es/install')).toEqual({ language: 'es', page: 'install' });
    expect(pathPage('/th/install')).toEqual({ language: 'th', page: 'install' });
    expect(pathPage('/ja/')).toEqual({ language: 'ja', page: 'home' });
    expect(pathPage('/faq/install/')).toEqual({ language: 'en', page: 'home' });
    expect(installPath('en')).toBe('/install/');
    expect(installPath('zh-Hans')).toBe('/zh-hans/install/');
  });

  it('reads the language of the app page and its privacy policy', () => {
    expect(pathPage('/app/')).toEqual({ language: 'en', page: 'app' });
    expect(pathPage('/zh-hans/app')).toEqual({ language: 'zh-Hans', page: 'app' });
    expect(pathPage('/ko/app/privacy/')).toEqual({ language: 'ko', page: 'app/privacy' });
  });

  it('reads the language of a resources page', () => {
    expect(pathPage('/resources/')).toEqual({ language: 'en', page: 'resources' });
    expect(pathPage('/zh-hans/resources')).toEqual({ language: 'zh-Hans', page: 'resources' });
    expect(pathPage('/ja/resources/')).toEqual({ language: 'ja', page: 'resources' });
    expect(resourcesPath('en')).toBe('/resources/');
    expect(resourcesPath('ko')).toBe('/ko/resources/');
    expect(resourcesPath('es')).toBe('/es/resources/');
    expect(resourcesPath('th')).toBe('/th/resources/');
  });
});

describe('isInstallAnchor', () => {
  it('knows the sections that moved from the home page to the installer', () => {
    expect(isInstallAnchor('#install')).toBe(true);
    expect(isInstallAnchor('#effects-label')).toBe(true);
    expect(isInstallAnchor('faq-label')).toBe(true);
    expect(isInstallAnchor('#landing-framing')).toBe(false);
    expect(isInstallAnchor('')).toBe(false);
  });
});

describe('acceptedLanguages', () => {
  it('orders the tags by quality and drops the wildcard and q=0', () => {
    expect(acceptedLanguages('en-US,en;q=0.9,ja;q=0.95,*;q=0.5,ko;q=0')).toEqual(['en-US', 'ja', 'en']);
    expect(acceptedLanguages('')).toEqual([]);
    expect(acceptedLanguages('*')).toEqual([]);
  });
});

describe('cookieValue', () => {
  it('finds one cookie among others', () => {
    expect(cookieValue('a=1; grkit_language=ja; b=2', 'grkit_language')).toBe('ja');
    expect(cookieValue('a=1', 'grkit_language')).toBeNull();
  });
});

describe('visitorLanguage', () => {
  it('keeps the language that the visitor chose', () => {
    const chosen = visitor({ cookie: 'grkit_language=en', acceptLanguage: 'zh-TW', country: 'TW' });
    expect(visitorLanguage(chosen)).toBe('en');
    expect(visitorLanguage(visitor({ cookie: 'grkit_language=ko', acceptLanguage: 'ja' }))).toBe('ko');
  });

  it('ignores a cookie with an unknown language', () => {
    expect(visitorLanguage(visitor({ cookie: 'grkit_language=fr', acceptLanguage: 'ja' }))).toBe('ja');
  });

  it('follows the browser language before the country', () => {
    expect(visitorLanguage(visitor({ acceptLanguage: 'en-US,en;q=0.9', country: 'TW' }))).toBe('en');
    expect(visitorLanguage(visitor({ acceptLanguage: 'ja-JP', country: 'US' }))).toBe('ja');
    expect(visitorLanguage(visitor({ acceptLanguage: 'de-DE,de;q=0.9', country: 'JP' }))).toBe('en');
  });

  it('takes the script of a bare zh from the country', () => {
    expect(visitorLanguage(visitor({ acceptLanguage: 'zh', country: 'HK' }))).toBe('zh-Hant');
    expect(visitorLanguage(visitor({ acceptLanguage: 'zh', country: 'CN' }))).toBe('zh-Hans');
    expect(visitorLanguage(visitor({ acceptLanguage: 'zh-CN', country: 'TW' }))).toBe('zh-Hans');
  });

  it('uses the country when the browser sends no language', () => {
    expect(visitorLanguage(visitor({ country: 'KR' }))).toBe('ko');
    expect(visitorLanguage(visitor({ country: 'TW' }))).toBe('zh-Hant');
    expect(visitorLanguage(visitor({ country: 'US' }))).toBe('en');
    expect(visitorLanguage(visitor({}))).toBe('en');
  });
});

describe('edge worker', () => {
  const page = '<!doctype html><title>GRKit</title>';
  const assets = { fetch: vi.fn(async () => new Response(page, { headers: { 'Content-Type': 'text/html' } })) };
  const request = (path: string, headers: Record<string, string>, country?: string) =>
    Object.assign(new Request(`https://grkit.app${path}`, { headers }), { cf: country ? { country } : undefined });

  afterEach(() => {
    vi.unstubAllGlobals();
    assets.fetch.mockClear();
  });

  it('sends a visitor of the root page to the page of their language', async () => {
    const response = await edge.fetch(request('/?ref=x', { 'Accept-Language': 'zh-TW' }), { ASSETS: assets });
    expect(response.status).toBe(302);
    expect(response.headers.get('Location')).toBe('https://grkit.app/zh-hant/?ref=x');
    expect(assets.fetch).not.toHaveBeenCalled();
  });

  it('serves the English page with the site headers', async () => {
    vi.stubGlobal('__SITE_HEADERS__', { 'Content-Security-Policy': "default-src 'self'" });
    const response = await edge.fetch(request('/', {}, 'US'), { ASSETS: assets });
    expect(response.status).toBe(200);
    expect(await response.text()).toBe(page);
    expect(response.headers.get('Content-Security-Policy')).toBe("default-src 'self'");
    expect(response.headers.get('Vary')).toBe('Accept-Language, Cookie');
  });

  describe('APK path', () => {
    const release = 'https://github.com/ahonn/grkit/releases/download';
    const feed = ['v1.7.5', 'app-v1.3.0', 'v1.7.4', 'app-v1.4.0', 'app-v1.2.1']
      .map((tag) => `<link rel="alternate" type="text/html" href="https://github.com/ahonn/GRKit/releases/tag/${tag}"/>`)
      .join('\n');
    /** GitHub with the given release files. */
    const github = (files: string[]) =>
      vi.fn(async (url: string) => {
        if (url.endsWith('/releases.atom')) return new Response(feed);
        return new Response(null, { status: files.includes(url) ? 302 : 404 });
      });
    const location = async () =>
      (await edge.fetch(request('/app/GRKit.apk', {}), { ASSETS: assets })).headers.get('Location');

    it('sends it to the APK of the newest app release that has one', async () => {
      vi.stubGlobal('fetch', github([`${release}/app-v1.3.0/GRKit-1.3.0.apk`]));
      expect(await location()).toBe(`${release}/app-v1.3.0/GRKit-1.3.0.apk`);
      expect(assets.fetch).not.toHaveBeenCalled();
    });

    it('sends it to app-latest when GitHub does not answer', async () => {
      vi.stubGlobal('fetch', vi.fn(async () => Promise.reject(new TypeError('network'))));
      expect(await location()).toBe(`${release}/app-latest/GRKit.apk`);
    });

    it('asks GitHub again only after the cache of the data center expires', async () => {
      const stored = new Map<string, Response>();
      vi.stubGlobal('caches', {
        default: {
          match: async (key: string) => stored.get(key)?.clone(),
          put: async (key: string, response: Response) => void stored.set(key, response),
        },
      });
      const fetch = github([`${release}/app-v1.4.0/GRKit-1.4.0.apk`]);
      vi.stubGlobal('fetch', fetch);
      expect(await location()).toBe(`${release}/app-v1.4.0/GRKit-1.4.0.apk`);
      expect(await location()).toBe(`${release}/app-v1.4.0/GRKit-1.4.0.apk`);
      expect(fetch).toHaveBeenCalledTimes(2);
    });
  });

  it('leaves a language page as it is', async () => {
    vi.stubGlobal('__SITE_HEADERS__', {});
    const response = await edge.fetch(request('/ja/', { 'Accept-Language': 'ko' }), { ASSETS: assets });
    expect(response.status).toBe(200);
    expect(assets.fetch).toHaveBeenCalledOnce();
  });
});
