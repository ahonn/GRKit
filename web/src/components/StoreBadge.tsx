import type { Language, Strings } from '../i18n';
import { APP_STORE_URL, GOOGLE_PLAY_URL } from '../links';

export type Store = 'appStore' | 'googlePlay';

/**
 * The width of Apple's "Download on the App Store" badge of each language at its height of 40,
 * from the official artwork in `public/badges/`.
 */
const APP_STORE_BADGE_WIDTH: Record<Language, number> = {
  en: 120,
  es: 120,
  ja: 109,
  ko: 130,
  'zh-Hans': 109,
  'zh-Hant': 109,
  th: 120,
};

/** The badge of a store in the page language, as the link to the GRKit phone app there. */
export function StoreBadge({ store, strings, language }: { store: Store; strings: Strings; language: Language }) {
  // The store badges in public/badges/ are named by the lowercase language.
  const name = language.toLowerCase();
  const badge =
    store === 'appStore'
      ? {
          href: APP_STORE_URL,
          label: strings.appPage.ios,
          image: `/badges/app-store-${name}.svg`,
          width: APP_STORE_BADGE_WIDTH[language],
        }
      : {
          href: GOOGLE_PLAY_URL,
          label: strings.appPage.googlePlay,
          image: `/badges/google-play-${name}.png`,
          width: language === 'en' ? 134 : 135,
        };
  return (
    <a className="app-store-badge" href={badge.href} aria-label={badge.label}>
      <img src={badge.image} alt="" width={badge.width} height="40" />
    </a>
  );
}
