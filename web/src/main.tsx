import { StrictMode, type ReactElement } from 'react';
import { createRoot } from 'react-dom/client';
import { loadFonts } from './fonts';
import { reloadOnce } from './reload';
import { docPageText } from './docs/meta';
import { loadDocsContent } from './docs/load';
import type { DocsSitePage } from './docs/pages';
import { isLookPage } from './lookPages';
import { showLanguage, showPageText, takeLegacyLanguage, type Language } from './i18n';
import {
  installPath,
  isInstallAnchor,
  isSharePage,
  pagePath,
  pathPage,
  visitorLanguage,
  type Page,
} from './languagePage';
// The site serves its fonts itself, so a page view sends no request to a font host.
// loadFonts adds the Chinese, Japanese, Korean, or Thai fonts when a page in that language needs them.
import '@fontsource/ibm-plex-sans/400.css';
import '@fontsource/ibm-plex-sans/500.css';
import '@fontsource/ibm-plex-sans/600.css';
import '@fontsource/ibm-plex-sans-condensed/500.css';
import '@fontsource/ibm-plex-sans-condensed/700.css';
import '@fontsource/ibm-plex-mono/400.css';
import '@fontsource/ibm-plex-mono/500.css';
import './styles.css';

const { language, page } = pathPage(location.pathname);
// A visitor who chose a language before each language had its own page goes to that page once.
const legacy = takeLegacyLanguage();
// A share link opens the English page (`grkit.app/recipe#…`), so the page sends a visitor to the
// language that they chose or that their browser asks for, as the edge worker does for the root.
const shareLanguage = () =>
  visitorLanguage({ cookie: document.cookie, acceptLanguage: navigator.languages.join(','), country: null });
const chosen =
  legacy !== null && location.pathname === '/'
    ? legacy
    : isSharePage(page) && location.pathname === pagePath('en', page)
      ? shareLanguage()
      : language;
// The installer was part of the home page before it had its own page, so a saved or shared link
// to one of its sections goes to that section of the installer.
const target =
  page === 'home' && isInstallAnchor(location.hash)
    ? installPath(chosen)
    : chosen !== language
      ? pagePath(chosen, page)
      : null;

const isDocs = (page: Page): page is DocsSitePage => page === 'docs' || page.startsWith('docs/');

/**
 * The element of `page`. Each page is its own chunk, so the home page does not load the code of
 * the installer or the docs. scripts/prerender.mjs preloads the chunk of each page.
 */
async function pageElement(language: Language, page: Page): Promise<ReactElement> {
  if (isDocs(page)) {
    const [{ DocsPage }, content] = await Promise.all([import('./components/DocsPage'), loadDocsContent(language)]);
    showPageText(language, docPageText(language, page, content));
    return <DocsPage language={language} page={page} content={content} />;
  }
  if (isLookPage(page)) {
    const [{ LookPages }, { lookPageText }] = await Promise.all([import('./components/LookPages'), import('./lookStrings')]);
    showPageText(language, lookPageText(language, page));
    return <LookPages initialLanguage={language} page={page} />;
  }
  switch (page) {
    case 'home': {
      const { HomePage } = await import('./components/HomePage');
      return <HomePage initialLanguage={language} />;
    }
    case 'install':
      return (await import('./installPage')).installPage(language);
    case 'fastboot': {
      // The fast-boot firmware page needs no imports and no card.
      const { FastbootPage } = await import('./components/FastbootPage');
      return <FastbootPage initialLanguage={language} />;
    }
    case 'resources': {
      const { ResourcesPage } = await import('./components/ResourcesPage');
      return <ResourcesPage initialLanguage={language} />;
    }
    case 'app': {
      const { AppPage } = await import('./components/AppPage');
      return <AppPage initialLanguage={language} />;
    }
    case 'app/privacy': {
      const { PrivacyPage } = await import('./components/PrivacyPage');
      return <PrivacyPage initialLanguage={language} />;
    }
    case 'recipe':
    case 'filmlook': {
      const [{ SharePage }, { trackSharePageView }] = await Promise.all([
        import('./components/SharePage'),
        import('./analytics'),
      ]);
      // The share pages load Plausible without automatic views: their fragment is the payload.
      trackSharePageView();
      return <SharePage initialLanguage={language} page={page} />;
    }
  }
}

// A release replaces the chunks, so a page that the browser opened before it cannot load the old
// chunk of a page. The page then loads once more, with the new chunks; a reload that fails again
// leaves the page as it is.
addEventListener('vite:preloadError', (event) => {
  if (reloadOnce()) event.preventDefault();
});

if (target !== null) {
  location.replace(`${target}${location.search}${location.hash}`);
} else {
  // The text of a doc, a film look, or a recipe loads with its page.
  if (!isDocs(page) && !isLookPage(page)) showLanguage(language, page);
  loadFonts(language);
  // The build fills the root with the page of this language for search engines, and the page
  // shows it while its chunk loads. The first render replaces it.
  const element = await pageElement(language, page);
  createRoot(document.getElementById('root')!).render(<StrictMode>{element}</StrictMode>);
}
