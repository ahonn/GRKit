import type { Language } from './i18n';
import { LANGUAGE_PATHS } from './languagePage';

export const REPOSITORY = 'https://github.com/ahonn/grkit';

/** The GRKit phone app on the App Store. The store picks the storefront of the visitor. */
export const APP_STORE_URL = 'https://apps.apple.com/app/id6839017720';

/** The GRKit phone app on Google Play. */
export const GOOGLE_PLAY_URL = 'https://play.google.com/store/apps/details?id=studio.techflow.grkit.android';

/**
 * The Android APK of the phone app, for phones without Google Play. The edge worker (`src/edge.ts`) sends this path to the APK of the
 * newest app release that App Build published, so the site names no app version.
 */
export const APK_PATH = '/app/GRKit.apk';

/** A guide in `resources/` in the page language, or in English. */
export function guideUrl(name: 'RECOVERY' | 'DUMP' | 'TERMS', language: Language): string {
  return `${REPOSITORY}/blob/main/resources/${name}${language === 'en' ? '' : `.${language}`}.md`;
}

/** Where a GR Snap link sits on the site, which the link reports to the GR Snap site. */
export type GrSnapPlacement = 'footer' | 'card-done' | 'home-transfer' | 'docs-transfer';

/**
 * GR Snap, the RICOH GR app by the author of GRKit, on its site in the page language. Its site has
 * the language paths of this site, except Thai, which gets the English page. The QR codes
 * `public/qr/gr-snap-*.svg` hold these addresses with the placement `card-done-qr`.
 */
export function grSnapUrl(language: Language, placement: GrSnapPlacement): string {
  const path = LANGUAGE_PATHS[language === 'th' ? 'en' : language];
  return `https://grsnap.app${path}?utm_source=grkit&utm_medium=${placement}`;
}
