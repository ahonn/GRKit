import type { Language } from './i18n';

// The Noto styles declare 100 to 125 Unicode-range faces per weight. Each Chinese, Japanese,
// Korean, or Thai page loads only its own styles, so the English page does not download or parse
// about 1,000 faces. IBM Plex Sans Thai draws the Thai letters next to IBM Plex Sans.
const STYLES: Record<Exclude<Language, 'en' | 'es'>, () => Promise<unknown>> = {
  'zh-Hans': () =>
    Promise.all([
      import('@fontsource/noto-sans-sc/400.css'),
      import('@fontsource/noto-sans-sc/500.css'),
      import('@fontsource/noto-sans-sc/700.css'),
    ]),
  'zh-Hant': () =>
    Promise.all([
      import('@fontsource/noto-sans-tc/400.css'),
      import('@fontsource/noto-sans-tc/500.css'),
      import('@fontsource/noto-sans-tc/700.css'),
    ]),
  ja: () =>
    Promise.all([
      import('@fontsource/noto-sans-jp/400.css'),
      import('@fontsource/noto-sans-jp/500.css'),
      import('@fontsource/noto-sans-jp/700.css'),
    ]),
  ko: () =>
    Promise.all([
      import('@fontsource/noto-sans-kr/400.css'),
      import('@fontsource/noto-sans-kr/500.css'),
      import('@fontsource/noto-sans-kr/700.css'),
    ]),
  th: () =>
    Promise.all([
      import('@fontsource/ibm-plex-sans-thai/400.css'),
      import('@fontsource/ibm-plex-sans-thai/500.css'),
      import('@fontsource/ibm-plex-sans-thai/600.css'),
      import('@fontsource/ibm-plex-sans-thai/700.css'),
    ]),
};

const loaded = new Set<Language>();

/**
 * Loads the font styles that `language` needs. Until they apply, and if they fail to load,
 * the text uses a system font.
 */
export function loadFonts(language: Language): void {
  if (language === 'en' || language === 'es' || loaded.has(language)) return;
  loaded.add(language);
  STYLES[language]().catch(() => loaded.delete(language));
}
