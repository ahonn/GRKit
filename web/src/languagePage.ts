// The language pages of the site. The edge worker (edge.ts) and the page share this module, so
// it must not touch the DOM at import time.
import { DOCS_SITE_PAGES, type DocsSitePage } from './docs/pages';
import type { Language } from './i18n';
import { LOOK_SITE_PAGES, type LookSitePage } from './lookPages';

/** The address of each language page. English is the root page, which other visitors also get. */
export const LANGUAGE_PATHS: Readonly<Record<Language, string>> = {
  en: '/',
  'zh-Hans': '/zh-hans/',
  'zh-Hant': '/zh-hant/',
  ja: '/ja/',
  ko: '/ko/',
  es: '/es/',
  th: '/th/',
};

/** The cookie that keeps the language that the visitor chose. The edge worker reads it. */
export const LANGUAGE_COOKIE = 'grkit_language';

const CODES = Object.keys(LANGUAGE_PATHS) as Language[];

export function isLanguage(value: unknown): value is Language {
  return CODES.some((code) => code === value);
}

/**
 * The pages that open a share link of the app: a recipe, or a Film Look. The payload is the
 * fragment of the address, so the server never sees it.
 */
export type SharePage = 'recipe' | 'filmlook';

export const SHARE_PAGES: readonly SharePage[] = ['recipe', 'filmlook'];

export const isSharePage = (page: Page): page is SharePage => page === 'recipe' || page === 'filmlook';

/**
 * The pages of each language: the home page with what GRKit does, the installer, the
 * fast-boot firmware page, the resources page, the page of the phone app and its privacy policy,
 * the pages of share links, the film look and recipe pages, and the docs. The other pages sit under
 * the language page, at their own name.
 */
export type Page =
  | 'home'
  | 'install'
  | 'fastboot'
  | 'resources'
  | 'app'
  | 'app/privacy'
  | SharePage
  | LookSitePage
  | DocsSitePage;

/** The address of `page` in `language`. */
export function pagePath(language: Language, page: Page): string {
  return page === 'home' ? LANGUAGE_PATHS[language] : `${LANGUAGE_PATHS[language]}${page}/`;
}

/** The address of the installer in `language`. */
export function installPath(language: Language): string {
  return pagePath(language, 'install');
}

/** The address of the fast-boot firmware page in `language`. */
export function fastbootPath(language: Language): string {
  return pagePath(language, 'fastboot');
}

/** The address of the docs home in `language`. */
export function docsPath(language: Language): string {
  return pagePath(language, 'docs');
}

/** The address of the resources page in `language`. */
export function resourcesPath(language: Language): string {
  return pagePath(language, 'resources');
}

/** The path of `pathname` with one trailing slash, in lower case. */
const normalized = (pathname: string) => pathname.toLowerCase().replace(/\/?$/, '/');

const PAGES: readonly Page[] = [
  'home',
  'install',
  'fastboot',
  'resources',
  'app',
  'app/privacy',
  ...SHARE_PAGES,
  ...LOOK_SITE_PAGES,
  ...DOCS_SITE_PAGES,
];

/** The language and the page at `pathname`. Any other path is the English home page. */
export function pathPage(pathname: string): { language: Language; page: Page } {
  const path = normalized(pathname);
  for (const language of CODES) {
    const page = PAGES.find((item) => pagePath(language, item) === path);
    if (page) return { language, page };
  }
  return { language: 'en', page: 'home' };
}

/** The language of the page at `pathname`. Any other path is English. */
export function pathLanguage(pathname: string): Language {
  return pathPage(pathname).language;
}

/** Whether `pathname` is the fast-boot firmware page of a language. */
export function isFastbootPath(pathname: string): boolean {
  return pathPage(pathname).page === 'fastboot';
}

/**
 * The sections of the installer that links of the one-page site pointed to. The home page
 * sends such an address to the installer, so a shared or saved link still opens its section.
 */
const INSTALL_ANCHORS = new Set([
  'install',
  'start-label',
  'camera-label',
  'modules-label',
  'effects-label',
  'package-label',
  'install-label',
  'update-label',
  'remove-label',
  'uninstall-label',
  'faq-label',
]);

/** Whether `hash`, such as `#effects-label`, names a section of the installer. */
export function isInstallAnchor(hash: string): boolean {
  return INSTALL_ANCHORS.has(hash.replace(/^#/, ''));
}

/** Countries where Traditional Chinese is the usual script. */
const TRADITIONAL = new Set(['TW', 'HK', 'MO']);

/**
 * Maps language tags, most preferred first, to a supported language. Traditional script wins
 * for TW, HK, and MO. A bare `zh` takes the script of `country` when the caller knows it.
 */
export function matchLanguage(tags: readonly string[], country?: string | null): Language {
  for (const tag of tags) {
    const lower = tag.toLowerCase();
    if (lower === 'zh' || lower.startsWith('zh-')) {
      if (/hant|-(tw|hk|mo)\b/.test(lower)) return 'zh-Hant';
      if (/hans|-(cn|sg|my)\b/.test(lower)) return 'zh-Hans';
      return country && TRADITIONAL.has(country) ? 'zh-Hant' : 'zh-Hans';
    }
    if (lower === 'ja' || lower.startsWith('ja-')) return 'ja';
    if (lower === 'ko' || lower.startsWith('ko-')) return 'ko';
    if (lower === 'es' || lower.startsWith('es-')) return 'es';
    if (lower === 'th' || lower.startsWith('th-')) return 'th';
    if (lower === 'en' || lower.startsWith('en-')) return 'en';
  }
  return 'en';
}

/** The tags of an Accept-Language header, most preferred first, without `*` and q=0 entries. */
export function acceptedLanguages(header: string): string[] {
  return header
    .split(',')
    .map((part, index) => {
      const [tag = '', ...params] = part.split(';').map((item) => item.trim());
      const q = params.find((param) => param.startsWith('q='));
      const quality = q === undefined ? 1 : Number(q.slice(2));
      return { tag, quality: Number.isFinite(quality) ? quality : 0, index };
    })
    .filter((item) => item.tag !== '' && item.tag !== '*' && item.quality > 0)
    .sort((a, b) => b.quality - a.quality || a.index - b.index)
    .map((item) => item.tag);
}

/** The value of the cookie `name` in a Cookie header or `document.cookie`. */
export function cookieValue(cookies: string, name: string): string | null {
  for (const part of cookies.split(';')) {
    const [key, ...value] = part.trim().split('=');
    if (key === name) return value.join('=');
  }
  return null;
}

/** The language of the countries where most visitors read it. */
const COUNTRY_LANGUAGES: Readonly<Record<string, Language>> = {
  CN: 'zh-Hans',
  TW: 'zh-Hant',
  HK: 'zh-Hant',
  MO: 'zh-Hant',
  JP: 'ja',
  KR: 'ko',
};

export interface Visitor {
  /** The Cookie header. */
  cookie: string | null;
  /** The Accept-Language header. */
  acceptLanguage: string | null;
  /** The country of the visitor's IP address, as an ISO 3166-1 alpha-2 code. */
  country: string | null;
}

/**
 * The language page for a visitor of the root page. A language that the visitor chose comes
 * first, then the browser languages. The country of the IP address decides only when the
 * browser sends no language, and it picks the script of a bare `zh`.
 */
export function visitorLanguage({ cookie, acceptLanguage, country }: Visitor): Language {
  const chosen = cookie === null ? null : cookieValue(cookie, LANGUAGE_COOKIE);
  if (isLanguage(chosen)) return chosen;
  const tags = acceptedLanguages(acceptLanguage ?? '');
  if (tags.length > 0) return matchLanguage(tags, country);
  return (country && COUNTRY_LANGUAGES[country]) || 'en';
}
