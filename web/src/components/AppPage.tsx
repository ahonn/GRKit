import { useState } from 'react';
import { loadFonts } from '../fonts';
import { APP_FEATURES, applyLanguage, appScreenLanguage, STRINGS, type Language } from '../i18n';
import { installPath, pagePath } from '../languagePage';
import { APK_URL, APP_STORE_URL } from '../links';
import { Footer, Masthead } from './SiteChrome';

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
};

/** The head of the Android robot, for the APK download. */
const ANDROID_HEAD =
  'M17.6 9.48l1.84-3.18a.39.39 0 0 0-.68-.39l-1.86 3.22A11.4 11.4 0 0 0 12 8.15c-1.77 0-3.43.4-4.9 1.08L5.24 6.01a.39.39 0 0 0-.68.39L6.4 9.58C3.44 11.2 1.39 14.2 1.1 17.7h21.8c-.29-3.5-2.34-6.5-5.3-8.22zM7 15.25a1.05 1.05 0 1 1 0-2.1 1.05 1.05 0 0 1 0 2.1zm10 0a1.05 1.05 0 1 1 0-2.1 1.05 1.05 0 0 1 0 2.1z';

/**
 * The page of the GRKit phone app (`/app/` under each language page): where to get it, what it
 * does with a screenshot in the page language, and what the camera needs.
 */
export function AppPage({ initialLanguage }: { initialLanguage: Language }) {
  const [language, setLanguage] = useState(initialLanguage);
  const t = STRINGS[language];
  const page = t.appPage;
  // The store badges in public/badges/ are named by the lowercase language.
  const badge = language.toLowerCase();

  function chooseLanguage(next: Language) {
    loadFonts(next);
    applyLanguage(next, 'app');
    setLanguage(next);
  }

  return (
    <div className="page">
      <Masthead strings={t} language={language} page="app" onLanguage={chooseLanguage} />
      <main>
        <section className="app-hero" aria-labelledby="app-label">
          <img className="app-icon" src="/app-icon.svg" alt="" width="112" height="112" />
          <div className="app-copy">
            <div className="app-title">
              <h1 id="app-label">GRKit</h1>
              <p className="app-tagline">{page.tagline}</p>
            </div>
            <div className="app-downloads">
              <div className="app-download">
                <p className="app-platform">iPhone</p>
                <a className="app-store-badge" href={APP_STORE_URL} aria-label={page.ios}>
                  <img
                    src={`/badges/app-store-${badge}.svg`}
                    alt=""
                    width={APP_STORE_BADGE_WIDTH[language]}
                    height="40"
                  />
                </a>
                <p className="note">{page.iosNote}</p>
              </div>
              <div className="app-download">
                <p className="app-platform">Android</p>
                <div className="app-buttons">
                  <a className="app-apk" href={APK_URL} aria-label={`${page.android} ${__GRKIT_APP_VERSION__}`}>
                    <svg className="app-apk-logo" viewBox="0 0 24 24" aria-hidden="true">
                      <path d={ANDROID_HEAD} />
                    </svg>
                    <span className="app-apk-text" aria-hidden="true">
                      <small>{__GRKIT_APP_VERSION__}</small>
                      APK
                    </span>
                  </a>
                  {/* Not a link until the app is on Google Play: the badge is grey, with a note. */}
                  <span className="app-google-play" role="img" aria-label={`Google Play: ${page.googlePlaySoon}`}>
                    <img
                      src={`/badges/google-play-${badge}.png`}
                      alt=""
                      width={language === 'en' ? 134 : 135}
                      height="40"
                    />
                    <span className="app-soon">{page.googlePlaySoon}</span>
                  </span>
                </div>
                <p className="note">{page.androidNote}</p>
              </div>
            </div>
          </div>
        </section>
        <section className="section" aria-labelledby="app-features">
          <h2 id="app-features">{page.featuresTitle}</h2>
          <div className="section-body">
            <ul className="app-features">
              {APP_FEATURES.map((feature) => {
                const [name, text] = page.features[feature];
                return (
                  <li key={feature} className="app-feature">
                    <img
                      src={`/app-screens/${feature}.${appScreenLanguage(language)}.jpg`}
                      alt=""
                      width="540"
                      height="1173"
                      loading="lazy"
                    />
                    <h3>{name}</h3>
                    <p>{text}</p>
                  </li>
                );
              })}
            </ul>
          </div>
        </section>
        <section className="section" aria-labelledby="app-needs">
          <h2 id="app-needs">{page.needsTitle}</h2>
          <div className="section-body">
            <p className="landing-text">{page.needs}</p>
            <ul className="app-links">
              <li>
                <a href={installPath(language)}>{page.installLink}</a>
              </li>
              <li>
                <a href={pagePath(language, 'docs/app')}>{page.connectLink}</a>
              </li>
              <li>
                <a href={pagePath(language, 'app/privacy')}>{t.privacy}</a>
              </li>
            </ul>
          </div>
        </section>
      </main>
      <Footer strings={t} language={language} />
    </div>
  );
}
