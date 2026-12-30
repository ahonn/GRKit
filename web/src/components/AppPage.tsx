import { useState } from 'react';
import { loadFonts } from '../fonts';
import { APP_FEATURES, applyLanguage, appScreenLanguage, STRINGS, type Language } from '../i18n';
import { installPath, pagePath } from '../languagePage';
import { APK_PATH } from '../links';
import { Footer, Masthead } from './SiteChrome';
import { StoreBadge } from './StoreBadge';

/**
 * The page of the GRKit phone app (`/app/` under each language page): where to get it, what it
 * does with a screenshot in the page language, and what the camera needs.
 */
export function AppPage({ initialLanguage }: { initialLanguage: Language }) {
  const [language, setLanguage] = useState(initialLanguage);
  const t = STRINGS[language];
  const page = t.appPage;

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
              <h1 id="app-label">{page.name}</h1>
              <p className="app-tagline">{t.grkitAppNote}</p>
            </div>
            <div className="app-downloads">
              <div className="app-download">
                <p className="app-platform">iPhone</p>
                <StoreBadge store="appStore" strings={t} language={language} />
                <p className="note">{page.iosNote}</p>
              </div>
              <div className="app-download">
                <p className="app-platform">Android</p>
                <StoreBadge store="googlePlay" strings={t} language={language} />
                <p className="note">
                  {page.androidNote}
                  <br />
                  {page.noGooglePlay}
                  <a href={APK_PATH}>{page.apk}</a>
                </p>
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
